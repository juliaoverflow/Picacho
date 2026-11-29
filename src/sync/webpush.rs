//! Web Push messages as a JMAP server sends them to a push subscription
//! (RFC 8620 §7.2): encrypted to this device's keys (RFC 8291, with the
//! `aes128gcm` content coding of RFC 8188), so the push service carrying
//! them reads nothing.
//!
//! The device's keys are a P-256 key pair and a 16-byte authentication
//! secret, made once and kept in the keychain; the public half and the
//! secret go to the server with the subscription (`keys`).
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use openssl::{
    bn::BigNumContext,
    ec::{EcGroup, EcKey, EcPoint, PointConversionForm},
    nid::Nid,
    pkey::{PKey, Private},
};
use sha2::Sha256;
use zeroize::Zeroizing;

/// This device's Web Push keys.
pub struct Keys {
    key: EcKey<Private>,
    auth: Zeroizing<[u8; 16]>,
}

fn group() -> Result<EcGroup> {
    Ok(EcGroup::from_curve_name(Nid::X9_62_PRIME256V1)?)
}

impl Keys {
    /// New keys.
    pub fn generate() -> Result<Self> {
        let group = group()?;
        let key = EcKey::generate(&group)?;
        let mut auth = Zeroizing::new([0u8; 16]);
        openssl::rand::rand_bytes(auth.as_mut())?;
        Ok(Self { key, auth })
    }
    /// Keys as `to_secret` wrote them.
    pub fn from_secret(text: &str) -> Result<Self> {
        let (private, auth) = text.trim().split_once('.').context("malformed push keys")?;
        let d = Zeroizing::new(B64.decode(private)?);
        let auth_bytes = Zeroizing::new(B64.decode(auth)?);
        ensure!(auth_bytes.len() == 16, "malformed push keys");
        Self::from_parts(&d, &auth_bytes)
    }
    fn from_parts(private: &[u8], auth_bytes: &[u8]) -> Result<Self> {
        let group = group()?;
        let d = openssl::bn::BigNum::from_slice(private)?;
        let mut ctx = BigNumContext::new()?;
        let mut public = EcPoint::new(&group)?;
        public.mul_generator2(&group, &d, &mut ctx)?;
        let key = EcKey::from_private_components(&group, &d, &public)?;
        key.check_key()?;
        let mut auth = Zeroizing::new([0u8; 16]);
        auth.copy_from_slice(auth_bytes);
        Ok(Self { key, auth })
    }
    /// The keys as text for the keychain: the private key and the secret.
    pub fn to_secret(&self) -> Result<Zeroizing<String>> {
        let d = Zeroizing::new(self.key.private_key().to_vec_padded(32)?);
        Ok(Zeroizing::new(format!(
            "{}.{}",
            B64.encode(&*d),
            B64.encode(&self.auth[..])
        )))
    }
    fn public_bytes(&self) -> Result<Vec<u8>> {
        let mut ctx = BigNumContext::new()?;
        Ok(self.key.public_key().to_bytes(
            group()?.as_ref(),
            PointConversionForm::UNCOMPRESSED,
            &mut ctx,
        )?)
    }
    /// The public key (`p256dh`, base64url, uncompressed point).
    pub fn p256dh(&self) -> Result<String> {
        Ok(B64.encode(self.public_bytes()?))
    }
    /// The authentication secret (`auth`, base64url).
    pub fn auth(&self) -> String {
        B64.encode(&self.auth[..])
    }

    /// A push message's plaintext (RFC 8291 §3.4, RFC 8188 §2).
    pub fn decrypt(&self, body: &[u8]) -> Result<Vec<u8>> {
        // Header: salt (16), record size (4), key id length (1), key id
        // (the application server's public key, 65 octets).
        ensure!(
            body.len() > 21,
            t!("sync-webpush-the-push-message-is-malformed")
        );
        let salt = &body[..16];
        let rs = u32::from_be_bytes([body[16], body[17], body[18], body[19]]) as usize;
        let idlen = body[20] as usize;
        ensure!(
            rs >= 18 && body.len() >= 21 + idlen && idlen == 65,
            t!("sync-webpush-the-push-message-is-malformed")
        );
        let as_public = &body[21..21 + idlen];
        let ciphertext = &body[21 + idlen..];
        let ua_public = self.public_bytes()?;
        // §3.3: the shared secret, then the IKM bound to both keys and the
        // authentication secret.
        let group = group()?;
        let mut ctx = BigNumContext::new()?;
        let peer = EcPoint::from_bytes(&group, as_public, &mut ctx)
            .context(t!("sync-webpush-the-push-message-is-malformed"))?;
        let peer = PKey::from_ec_key(EcKey::from_public_key(&group, &peer)?)?;
        let own = PKey::from_ec_key(self.key.clone())?;
        let mut deriver = openssl::derive::Deriver::new(&own)?;
        deriver.set_peer(&peer)?;
        let ecdh = Zeroizing::new(deriver.derive_to_vec()?);
        let mut key_info = b"WebPush: info\0".to_vec();
        key_info.extend_from_slice(&ua_public);
        key_info.extend_from_slice(as_public);
        let mut ikm = Zeroizing::new([0u8; 32]);
        hkdf::Hkdf::<Sha256>::new(Some(&self.auth[..]), &ecdh)
            .expand(&key_info, ikm.as_mut())
            .map_err(|_| anyhow::anyhow!("HKDF"))?;
        // RFC 8188 §2.2–§2.3: the content key and nonce from the salt.
        let prk = hkdf::Hkdf::<Sha256>::new(Some(salt), ikm.as_ref());
        let mut cek = Zeroizing::new([0u8; 16]);
        prk.expand(b"Content-Encoding: aes128gcm\0", cek.as_mut())
            .map_err(|_| anyhow::anyhow!("HKDF"))?;
        let mut nonce = [0u8; 12];
        prk.expand(b"Content-Encoding: nonce\0", &mut nonce)
            .map_err(|_| anyhow::anyhow!("HKDF"))?;
        let mut out = Vec::with_capacity(ciphertext.len());
        let records: Vec<&[u8]> = ciphertext.chunks(rs).collect();
        ensure!(
            !records.is_empty(),
            t!("sync-webpush-the-push-message-is-malformed")
        );
        for (i, record) in records.iter().enumerate() {
            ensure!(
                record.len() > 16,
                t!("sync-webpush-the-push-message-is-malformed")
            );
            // §2.3: the nonce XOR the record's sequence number.
            let mut iv = nonce;
            for (k, b) in (i as u64).to_be_bytes().iter().enumerate() {
                iv[4 + k] ^= b;
            }
            let (data, tag) = record.split_at(record.len() - 16);
            let mut plain = openssl::symm::decrypt_aead(
                openssl::symm::Cipher::aes_128_gcm(),
                cek.as_ref(),
                Some(&iv),
                &[],
                data,
                tag,
            )
            .map_err(|_| {
                anyhow::anyhow!(t!("sync-webpush-the-push-message-couldnt-be-decrypted"))
            })?;
            // §2: padding is zeros after a delimiter, 2 in the last record
            // and 1 in the others.
            let last = i + 1 == records.len();
            while plain.last() == Some(&0) {
                plain.pop();
            }
            match plain.pop() {
                Some(2) if last => {}
                Some(1) if !last => {}
                _ => bail!(t!("sync-webpush-the-push-message-is-malformed")),
            }
            out.extend_from_slice(&plain);
        }
        Ok(out)
    }
}

/// A VAPID application server key (RFC 8292 §3.2, RFC 9749 §3) as
/// base64url of the uncompressed P-256 point: checked, and returned
/// normalized (without padding).
pub fn application_server_key(text: &str) -> Option<String> {
    let bytes = B64
        .decode(text.trim().trim_end_matches('='))
        .ok()
        .or_else(|| {
            base64::engine::general_purpose::STANDARD
                .decode(text.trim())
                .ok()
        })?;
    let group = group().ok()?;
    let mut ctx = BigNumContext::new().ok()?;
    (bytes.len() == 65 && bytes[0] == 4 && EcPoint::from_bytes(&group, &bytes, &mut ctx).is_ok())
        .then(|| B64.encode(&bytes))
}

/// A push message as a server encrypts one (RFC 8291 §3.4) to `p256dh`
/// and `auth`, for tests of what reads them.
#[cfg(test)]
pub(crate) fn encrypt_for_test(p256dh: &str, auth: &str, plain: &[u8]) -> Result<Vec<u8>> {
    let group = group()?;
    let mut ctx = BigNumContext::new()?;
    let ua_public = B64.decode(p256dh)?;
    let auth = B64.decode(auth)?;
    let server = EcKey::generate(&group)?;
    let as_public =
        server
            .public_key()
            .to_bytes(&group, PointConversionForm::UNCOMPRESSED, &mut ctx)?;
    let peer = EcPoint::from_bytes(&group, &ua_public, &mut ctx)?;
    let peer = PKey::from_ec_key(EcKey::from_public_key(&group, &peer)?)?;
    let own = PKey::from_ec_key(server)?;
    let mut deriver = openssl::derive::Deriver::new(&own)?;
    deriver.set_peer(&peer)?;
    let ecdh = deriver.derive_to_vec()?;
    let mut key_info = b"WebPush: info\0".to_vec();
    key_info.extend_from_slice(&ua_public);
    key_info.extend_from_slice(&as_public);
    let mut ikm = [0u8; 32];
    hkdf::Hkdf::<Sha256>::new(Some(&auth), &ecdh)
        .expand(&key_info, &mut ikm)
        .map_err(|_| anyhow::anyhow!("HKDF"))?;
    let mut salt = [0u8; 16];
    openssl::rand::rand_bytes(&mut salt)?;
    let prk = hkdf::Hkdf::<Sha256>::new(Some(&salt), &ikm);
    let mut cek = [0u8; 16];
    prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek)
        .map_err(|_| anyhow::anyhow!("HKDF"))?;
    let mut nonce = [0u8; 12];
    prk.expand(b"Content-Encoding: nonce\0", &mut nonce)
        .map_err(|_| anyhow::anyhow!("HKDF"))?;
    let mut padded = plain.to_vec();
    padded.push(2);
    let mut tag = [0u8; 16];
    let sealed = openssl::symm::encrypt_aead(
        openssl::symm::Cipher::aes_128_gcm(),
        &cek,
        Some(&nonce),
        &[],
        &padded,
        &mut tag,
    )?;
    let mut out = salt.to_vec();
    out.extend_from_slice(&4096u32.to_be_bytes());
    out.push(as_public.len() as u8);
    out.extend_from_slice(&as_public);
    out.extend_from_slice(&sealed);
    out.extend_from_slice(&tag);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 8291 §5 and Appendix A.
    #[test]
    fn rfc_8291_example_decrypts() -> Result<()> {
        let keys = Keys::from_parts(
            &B64.decode("q1dXpw3UpT5VOmu_cf_v6ih07Aems3njxI-JWgLcM94")?,
            &B64.decode("BTBZMqHH6r4Tts7J_aSIgg")?,
        )?;
        assert_eq!(
            keys.p256dh()?,
            "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4"
        );
        let message = B64.decode(
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN",
        )?;
        let plain = keys.decrypt(&message)?;
        assert_eq!(
            String::from_utf8(plain)?,
            "When I grow up, I want to be a watermelon"
        );
        // Tampered: refused.
        let mut bad = message.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(keys.decrypt(&bad).is_err());
        Ok(())
    }

    #[test]
    fn keys_are_kept_and_server_keys_checked() -> Result<()> {
        let keys = Keys::generate()?;
        let back = Keys::from_secret(&keys.to_secret()?)?;
        assert_eq!(back.p256dh()?, keys.p256dh()?);
        assert_eq!(back.auth(), keys.auth());
        let k = "BP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A8";
        assert_eq!(application_server_key(k).as_deref(), Some(k));
        assert_eq!(application_server_key("AAAA"), None);
        Ok(())
    }
}
