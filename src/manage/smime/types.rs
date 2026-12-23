//! S/MIME's plain data: the certificates kept, as PEM, and what reading a
//! message found. No OpenSSL here, so the browser build (which has no
//! S/MIME) shares these with the rest of Picacho.
use serde::{Deserialize, Serialize};

/// What a certificate's holder last announced they can decrypt.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Capabilities {
    /// The signer's certificate, by its SHA-256 fingerprint.
    pub fingerprint: String,
    /// The message's signingTime (RFC 5652 §11.3), in Unix seconds:
    /// RFC 8551 §2.7.1 keeps it so only newer mail replaces the list.
    pub signing_time: i64,
    /// The capabilities' OIDs, dotted, in the signer's order of
    /// preference (RFC 8551 §2.5.2).
    pub algorithms: Vec<String>,
}

/// An identity whose key is on a token.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenIdentity {
    /// The PKCS#11 module that reaches the token (a library's path).
    pub module: String,
    /// The token's serial number and label, as it gives them.
    pub serial: String,
    pub label: String,
    /// The private key's CKA_ID, hex.
    pub key_id: String,
    /// The certificate (first) and any others of its chain, PEM.
    pub chain: String,
}

impl TokenIdentity {
    /// The PIN's id (`manage/hardware.rs`): one per token.
    pub fn pin_id(&self) -> String {
        format!("pkcs11:{}#{}", self.module, self.serial)
    }
}

/// Your identities and others' certificates, as PEM.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Certificates {
    /// Your own: (certificate chain, private key), each PEM.
    #[serde(default)]
    pub own: Vec<(String, String)>,
    /// Other people's certificates, from signed mail they sent or imported.
    #[serde(default)]
    pub others: Vec<String>,
    /// What the holders of `others` last announced they can decrypt (RFC
    /// 8551 §2.7.1), from their signed mail.
    #[serde(default)]
    pub capabilities: Vec<Capabilities>,
    /// Your identities whose private keys are on PKCS#11 tokens: their
    /// certificates and where the keys are (`token.rs`). Nothing secret.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tokens: Vec<TokenIdentity>,
    /// The certificates that issued `others` (PEM), from the signed mail
    /// they came in: where their revocation lists are found and checked
    /// (`Backend::smime_revocation`). Never trusted to vouch for anyone: an
    /// issuer is only taken for a certificate its key signed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub issuers: Vec<String>,
}

/// One certificate, as Settings lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertInfo {
    pub fingerprint: String,
    pub emails: Vec<String>,
    pub subject: String,
    pub issuer: String,
    /// Unix seconds.
    pub expires: i64,
    pub own: bool,
    /// Its key is on this token (its label), not here.
    pub token: Option<String>,
    /// Its key's algorithm ("RSA 2048", "ML-KEM-768"); empty if unknown.
    pub key: String,
    pub post_quantum: bool,
}

/// What S/MIME found when a message was read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub decrypted: bool,
    /// The message as a whole: see `overall` for how its signers add up.
    pub signature: Signature,
    /// Each signature's own result: outer layers first, and within one in
    /// the order the message lists them.
    pub signers: Vec<Signer>,
    /// A certs-only message's certificates (RFC 8551 §3.6), as PEM, for
    /// importing when asked. They vouch for nothing by being sent.
    pub certificates: Vec<String>,
    /// RFC 9788 §4.4.2: the protected From is for another address than the
    /// outer one, and no valid signer's certificate is for it. As for
    /// OpenPGP (see `openpgp::from_mismatch`); the outer From stays the one
    /// shown.
    pub from_mismatch: Option<crate::manage::openpgp::FromMismatch>,
    /// The SMIMECapabilities (RFC 8551 §2.5.2) each signer whose signature
    /// matches announced, for `learn_capabilities`.
    pub capabilities: Vec<Capabilities>,
    /// Each signer whose signature matches, by its certificate (DER), with
    /// the certificates the message carried: what revocation is checked
    /// for, and where (RFC 5280 §4.2.1.13), when the user asks.
    pub checked: Vec<Vec<u8>>,
    pub carried: Vec<Vec<u8>>,
    /// The CRLs the message carried (DER), kept for later checks where
    /// they are their issuer's and current (RFC 8550 §2.1).
    pub crls: Vec<Vec<u8>>,
    /// For a signer whose signature matched, by its certificate (DER), the
    /// certificate they want mail encrypted to where it isn't theirs (RFC
    /// 8551 §2.5.3), for `learn_from_message`.
    pub encryption: Vec<(Vec<u8>, Vec<u8>)>,
}

impl Verdict {
    /// The message details' signature line and whether it is all good:
    /// the signature's own label, with RFC 9788 §4.4.2's From warning
    /// when there is one (as `openpgp::Verdict::signature_line`).
    pub fn signature_line(&self) -> Option<(String, bool)> {
        let signed = (self.signature != Signature::None).then(|| self.signature.label());
        let good = self.signature.good() && self.from_mismatch.is_none();
        match (signed, &self.from_mismatch) {
            (Some(s), Some(w)) => Some((format!("{s}. {}", w.label()), good)),
            (Some(s), None) => Some((s, good)),
            (None, Some(w)) => Some((w.label(), good)),
            (None, None) => None,
        }
    }
}

/// One SignerInfo's result (RFC 5652 §5.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signer {
    /// The address in the signer's certificate (its subject's name where
    /// it has none, `holder`), or "an unknown signer" when the message
    /// doesn't carry it.
    pub address: String,
    pub result: SignerResult,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignerResult {
    /// The signature matches, by a certificate a trusted authority issued.
    Good,
    /// The signature matches; no trusted authority vouches for it.
    Untrusted,
    /// The signature matches, but its certificate's key, or the key of an
    /// authority above it, is RSA or DSA under 2048 bits (RFC 8550 §6).
    Weak,
    /// The message doesn't carry the signer's certificate, so the
    /// signature couldn't be checked.
    Unverified,
    /// The signature matches, but a supplied revocation list (RFC 5280
    /// §5.3.1) lists the certificate.
    Revoked,
    /// The signature doesn't match the content, or its certificate isn't
    /// one for signing mail.
    Bad,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Signature {
    #[default]
    None,
    /// Signed by this address, with a certificate a trusted authority issued.
    Good(String),
    /// The signature matches, but no trusted authority vouches for the certificate.
    Untrusted(String),
    /// The signature matches, but a key in its certificate's chain is too
    /// short to trust (RFC 8550 §6: the user is warned).
    Weak(String),
    /// The signature matches, but the certificate isn't for the address the
    /// message says it is from: someone else signed it.
    OtherSender(String),
    /// The signature matches with a certificate for the Sender, not the
    /// From: `who` sent it for the person shown (RFC 8550 §3). `vouched`
    /// where a trusted authority vouches for the certificate.
    OnBehalf { who: String, vouched: bool },
    /// Signed, but the message doesn't carry the certificate of anyone who
    /// signed it, so no signature could be checked.
    Unverified,
    /// The signature matches, but a revocation list its authority issued
    /// (RFC 5280 §5) says the certificate was withdrawn.
    Revoked(String),
    /// The signature doesn't match: the message was changed, or forged.
    Bad,
}

impl Signature {
    pub fn label(&self) -> String {
        match self {
            Self::None => t!("manage-smime-not-signed").into(),
            Self::Good(who) => t!("manage-smime-signed-by-s-mime", who = who),
            Self::Untrusted(who) => {
                t!("manage-smime-signed-by-s-mime-with-a", who = who)
            }
            Self::Weak(who) => t!("manage-smime-signed-by-s-mime-weak-key", who = who),
            Self::OnBehalf { who, vouched: true } => {
                t!("manage-smime-signed-by-s-mime-on-behalf", who = who)
            }
            Self::OnBehalf {
                who,
                vouched: false,
            } => {
                t!(
                    "manage-smime-signed-by-s-mime-on-behalf-untrusted",
                    who = who
                )
            }
            Self::OtherSender(who) => {
                t!("manage-smime-signed-by-s-mime-who-isnt", who = who)
            }
            Self::Revoked(who) => {
                t!("manage-smime-signed-by-s-mime-whose-certificate", who = who)
            }
            Self::Unverified => t!("manage-smime-signed-with-s-mime-by-a").into(),
            Self::Bad => t!("manage-smime-the-s-mime-signature-doesnt-match").into(),
        }
    }
    pub fn good(&self) -> bool {
        matches!(self, Self::Good(_))
    }
}
