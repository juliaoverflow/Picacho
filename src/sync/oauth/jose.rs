//! Signed JSON Web Tokens (RFC 7515, RFC 7519) for OAuth: DPoP proofs
//! (RFC 9449) and JWT assertions (RFC 7523), signed with OpenSSL: ES256
//! (P-256) and RS256 (RSA, 2048 bits or more), what every authorization
//! server that takes these accepts, and Ed25519 and Ed448 for people whose
//! key is one, by the names RFC 9864 gives them.
//!
//! `EdDSA`, the name both went by (RFC 8037), is deprecated: it doesn't say
//! which curve. It's never written, and a server listing only it isn't
//! known to take either key (`takes`).
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use openssl::{
    bn::BigNumContext,
    ec::{EcGroup, EcKey},
    ecdsa::EcdsaSig,
    hash::MessageDigest,
    nid::Nid,
    pkey::{Id, PKey, Private},
    sign::Signer,
    x509::X509,
};

/// The smallest RSA key taken (RFC 7518 §3.3).
const MIN_RSA_BITS: u32 = 2048;
/// The largest key file read: a key and its certificate chain.
pub(crate) const MAX_KEY_FILE: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Alg {
    Es256,
    Rs256,
    Ed25519,
    Ed448,
}

/// Whether a server's listed algorithms (`*_alg_values_supported`) include
/// `alg`. Names are compared exactly (RFC 7515 §4.1.1), so `EdDSA` covers
/// neither Ed25519 nor Ed448.
pub(crate) fn takes(listed: &[String], alg: &str) -> bool {
    listed.iter().any(|a| a == alg)
}

pub(crate) struct SigningKey {
    key: PKey<Private>,
    alg: Alg,
}

impl SigningKey {
    /// A new P-256 key, for DPoP.
    pub(crate) fn generate() -> Result<Self> {
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1)?;
        Self::new(PKey::from_ec_key(EcKey::generate(&group)?)?)
    }

    fn new(key: PKey<Private>) -> Result<Self> {
        let alg = match key.id() {
            Id::EC => {
                let ec = key.ec_key()?;
                ensure!(
                    ec.group().curve_name() == Some(Nid::X9_62_PRIME256V1),
                    t!("sync-oauth-key-kind-unsupported")
                );
                Alg::Es256
            }
            Id::RSA => {
                ensure!(
                    key.rsa()?.size() * 8 >= MIN_RSA_BITS,
                    t!("sync-oauth-key-kind-unsupported")
                );
                Alg::Rs256
            }
            Id::ED25519 => Alg::Ed25519,
            Id::ED448 => Alg::Ed448,
            _ => bail!(t!("sync-oauth-key-kind-unsupported")),
        };
        Ok(Self { key, alg })
    }

    /// A key kept as PKCS #8 (DER).
    pub(crate) fn from_der(der: &[u8]) -> Result<Self> {
        Self::new(PKey::private_key_from_pkcs8(der)?)
    }

    pub(crate) fn to_der(&self) -> Result<zeroize::Zeroizing<Vec<u8>>> {
        Ok(zeroize::Zeroizing::new(self.key.private_key_to_pkcs8()?))
    }

    /// The key as PKCS #8 in PEM.
    pub(super) fn to_pem(&self) -> Result<zeroize::Zeroizing<String>> {
        Ok(zeroize::Zeroizing::new(String::from_utf8(
            self.key.private_key_to_pem_pkcs8()?,
        )?))
    }

    /// The first private key in PEM text (PKCS #8, or PKCS #1 and SEC 1's
    /// own forms); one protected with a passphrase isn't read.
    pub(crate) fn from_pem(pem: &[u8]) -> Result<Self> {
        ensure!(pem.len() <= MAX_KEY_FILE, t!("sync-oauth-key-unreadable"));
        let key = PKey::private_key_from_pem(pem)
            .ok()
            .with_context(|| t!("sync-oauth-key-unreadable"))?;
        Self::new(key)
    }

    pub(crate) fn alg(&self) -> &'static str {
        match self.alg {
            Alg::Es256 => "ES256",
            Alg::Rs256 => "RS256",
            Alg::Ed25519 => "Ed25519",
            Alg::Ed448 => "Ed448",
        }
    }

    /// Whether it's an Edwards-curve key, whose algorithm fewer servers
    /// take.
    pub(crate) fn edwards(&self) -> bool {
        matches!(self.alg, Alg::Ed25519 | Alg::Ed448)
    }

    /// The public key as a JWK (RFC 7517), with only its required members.
    pub(crate) fn jwk(&self) -> Result<serde_json::Value> {
        let b64 = |bytes: &[u8]| URL_SAFE_NO_PAD.encode(bytes);
        Ok(match self.alg {
            Alg::Es256 => {
                let (x, y) = self.ec_point()?;
                serde_json::json!({ "crv": "P-256", "kty": "EC", "x": b64(&x), "y": b64(&y) })
            }
            Alg::Rs256 => {
                let rsa = self.key.rsa()?;
                serde_json::json!({ "e": b64(&rsa.e().to_vec()), "kty": "RSA", "n": b64(&rsa.n().to_vec()) })
            }
            // RFC 8037 §2; the curves are named as the algorithms are.
            Alg::Ed25519 | Alg::Ed448 => {
                let x = self.key.raw_public_key()?;
                serde_json::json!({ "crv": self.alg(), "kty": "OKP", "x": b64(&x) })
            }
        })
    }

    fn ec_point(&self) -> Result<(Vec<u8>, Vec<u8>)> {
        let ec = self.key.ec_key()?;
        let mut ctx = BigNumContext::new()?;
        let (mut x, mut y) = (openssl::bn::BigNum::new()?, openssl::bn::BigNum::new()?);
        ec.public_key()
            .affine_coordinates(ec.group(), &mut x, &mut y, &mut ctx)?;
        Ok((x.to_vec_padded(32)?, y.to_vec_padded(32)?))
    }

    /// The JWK's SHA-256 thumbprint (RFC 7638): its required members in
    /// lexicographic order, without whitespace.
    pub(crate) fn thumbprint(&self) -> Result<String> {
        let jwk = self.jwk()?;
        let text = |k: &str| jwk[k].as_str().unwrap_or_default().to_owned();
        let canonical = match self.alg {
            Alg::Es256 => format!(
                r#"{{"crv":"P-256","kty":"EC","x":"{}","y":"{}"}}"#,
                text("x"),
                text("y")
            ),
            Alg::Rs256 => format!(r#"{{"e":"{}","kty":"RSA","n":"{}"}}"#, text("e"), text("n")),
            Alg::Ed25519 | Alg::Ed448 => format!(
                r#"{{"crv":"{}","kty":"OKP","x":"{}"}}"#,
                self.alg(),
                text("x")
            ),
        };
        Ok(URL_SAFE_NO_PAD.encode(openssl::sha::sha256(canonical.as_bytes())))
    }

    /// Whether `cert` is this key's certificate.
    pub(crate) fn matches(&self, cert: &X509) -> bool {
        cert.public_key()
            .is_ok_and(|public| public.public_eq(&self.key))
    }

    /// A compact JWS of `claims` with `header` (`alg` added).
    pub(crate) fn sign(
        &self,
        mut header: serde_json::Value,
        claims: &serde_json::Value,
    ) -> Result<String> {
        header["alg"] = self.alg().into();
        let input = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header)?),
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims)?)
        );
        let signature = self.signature(input.as_bytes())?;
        Ok(format!("{input}.{}", URL_SAFE_NO_PAD.encode(signature)))
    }

    /// The JWS signature of `input` (RFC 7518 §3, RFC 8037 §3.1).
    pub(super) fn signature(&self, input: &[u8]) -> Result<Vec<u8>> {
        let mut signer = if self.edwards() {
            Signer::new_without_digest(&self.key)?
        } else {
            Signer::new(MessageDigest::sha256(), &self.key)?
        };
        let signature = signer.sign_oneshot_to_vec(input)?;
        if self.alg != Alg::Es256 {
            return Ok(signature);
        }
        // RFC 7518 §3.4: ES256's signature is R and S, 32 bytes each, not
        // the DER OpenSSL writes.
        let sig = EcdsaSig::from_der(&signature)?;
        let mut raw = sig.r().to_vec_padded(32)?;
        raw.extend(sig.s().to_vec_padded(32)?);
        Ok(raw)
    }
}

/// A random `jti` (RFC 7519 §4.1.7).
pub(crate) fn token_id() -> String {
    URL_SAFE_NO_PAD.encode(rand::random::<[u8; 18]>())
}

#[cfg(test)]
pub(crate) fn verifies(jws: &str, jwk: &serde_json::Value) -> bool {
    use openssl::{bn::BigNum, rsa::Rsa, sign::Verifier};
    let decode = |s: &str| URL_SAFE_NO_PAD.decode(s).unwrap();
    let Some((input, sig)) = jws.rsplit_once('.') else {
        return false;
    };
    let sig = decode(sig);
    if jwk["kty"] == "OKP" {
        let id = if jwk["crv"] == "Ed25519" {
            Id::ED25519
        } else {
            Id::ED448
        };
        let x = decode(jwk["x"].as_str().unwrap());
        let key = PKey::public_key_from_raw_bytes(&x, id).unwrap();
        let mut verifier = Verifier::new_without_digest(&key).unwrap();
        return verifier
            .verify_oneshot(&sig, input.as_bytes())
            .unwrap_or(false);
    }
    let n = |k: &str| BigNum::from_slice(&decode(jwk[k].as_str().unwrap())).unwrap();
    let (key, der) = if jwk["kty"] == "EC" {
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
        let ec = EcKey::from_public_key_affine_coordinates(&group, &n("x"), &n("y")).unwrap();
        let der = EcdsaSig::from_private_components(
            BigNum::from_slice(&sig[..32]).unwrap(),
            BigNum::from_slice(&sig[32..]).unwrap(),
        )
        .unwrap()
        .to_der()
        .unwrap();
        (PKey::from_ec_key(ec).unwrap(), der)
    } else {
        let rsa = Rsa::from_public_components(n("n"), n("e")).unwrap();
        (PKey::from_rsa(rsa).unwrap(), sig)
    };
    let mut verifier = Verifier::new(MessageDigest::sha256(), &key).unwrap();
    verifier
        .verify_oneshot(&der, input.as_bytes())
        .unwrap_or(false)
}
