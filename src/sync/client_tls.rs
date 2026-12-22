//! Signing in with a TLS client certificate: an account's own certificate
//! and key, presented to its IMAP, POP3, SMTP and ManageSieve servers when
//! they ask for one during the TLS handshake. A server that then offers
//! SASL EXTERNAL is signed in to with it (the certificate is who signs
//! in, `sync::sasl`); one that doesn't takes the account's password as
//! usual, the certificate having only let the connection through.
//!
//! JMAP and Exchange accounts present theirs to their web servers, and
//! calendars and contacts signing in as an account to theirs, through
//! `trust::Tls`, which carries the certificate beside the connector to
//! web clients (`trust::http_client`) and plain connections (LDAP,
//! WebSockets). A calendar or contacts source with its own sign-in (a
//! CalDAV server, feed, CardDAV server or LDAP directory) can have a
//! certificate of its own (`manage::backend::source_certificates`), kept
//! here under the source's own name rather than an account's id; an LDAP
//! directory read without a user signs in with it (SASL EXTERNAL).
//!
//! The certificate comes from a PKCS#12 file (`.p12`, `.pfx`), as an
//! organization's IT hands them out, chosen in Settings → Accounts. It is
//! kept in the system keychain as the account's own entry
//! (`<account id>:client-certificate`), never in the database: the
//! certificate chain and its key, in PEM, so the password isn't kept and
//! files protected the old way (RC2, triple DES) work on every system.
//! `Account::client_certificate` names it (its subject), so the account
//! knows to look for it without asking the keychain.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::trust::ClientCert;

/// The keychain entry holding the client certificate of `account` (an
/// account's id, or a calendar or contacts source's name).
pub(crate) fn secret_id(account: &str) -> String {
    format!("{account}:client-certificate")
}

/// A certificate with its chain and key, as kept.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Saved {
    /// The certificate, then the authorities the file carried, in PEM.
    chain: String,
    /// The key, in PKCS#8 PEM.
    key: String,
}

impl Saved {
    #[cfg(not(target_os = "ios"))]
    fn identity(&self) -> Result<native_tls::Identity> {
        native_tls::Identity::from_pkcs8(self.chain.as_bytes(), self.key.as_bytes())
            .with_context(|| t!("client-tls-the-certificate-couldnt-be-used"))
    }

    /// iOS's Security framework takes an identity only as PKCS#12: the
    /// chain and key are packed into one in memory, with a throwaway
    /// password and the algorithms every iOS version imports (triple DES,
    /// SHA-1 MAC).
    #[cfg(target_os = "ios")]
    fn identity(&self) -> Result<native_tls::Identity> {
        use openssl::nid::Nid;
        let built = (|| -> Result<Vec<u8>> {
            let mut certs = openssl::x509::X509::stack_from_pem(self.chain.as_bytes())?.into_iter();
            let cert = certs.next().context("no certificate")?;
            let key = openssl::pkey::PKey::private_key_from_pem(self.key.as_bytes())?;
            let mut authorities = openssl::stack::Stack::new()?;
            for authority in certs {
                authorities.push(authority)?;
            }
            let mut builder = openssl::pkcs12::Pkcs12::builder();
            builder
                .name("picacho")
                .pkey(&key)
                .cert(&cert)
                .ca(authorities)
                .key_algorithm(Nid::PBE_WITHSHA1AND3_KEY_TRIPLEDES_CBC)
                .cert_algorithm(Nid::PBE_WITHSHA1AND3_KEY_TRIPLEDES_CBC)
                .mac_md(openssl::hash::MessageDigest::sha1());
            Ok(builder.build2(PKCS12_PASSWORD)?.to_der()?)
        })();
        built
            .and_then(|der| Ok(native_tls::Identity::from_pkcs12(&der, PKCS12_PASSWORD)?))
            .with_context(|| t!("client-tls-the-certificate-couldnt-be-used"))
    }
}

/// The password of the PKCS#12 made in memory for iOS (`Saved::identity`):
/// it never leaves the process.
#[cfg(target_os = "ios")]
const PKCS12_PASSWORD: &str = "picacho";

/// A certificate read from a PKCS#12 file, before it's kept.
pub(crate) struct Imported {
    pub(crate) saved: Saved,
    /// Who it names: its subject's common name, or its first address.
    pub(crate) label: String,
}

/// Reads a PKCS#12 file with its password: a certificate, the key that
/// belongs to it, and any authorities with them.
pub(crate) fn import(der: &[u8], password: &str) -> Result<Imported> {
    let pkcs12 = openssl::pkcs12::Pkcs12::from_der(der)
        .with_context(|| t!("client-tls-that-isnt-a-pkcs-12-file"))?;
    let parsed = match pkcs12.parse2(password) {
        Ok(parsed) => parsed,
        // Older files use RC2 or triple DES, kept in OpenSSL 3's legacy
        // provider: loaded, and tried again.
        Err(_) if crate::manage::smime::legacy_provider() => pkcs12
            .parse2(password)
            .map_err(|_| anyhow::anyhow!(t!("client-tls-the-password-is-wrong")))?,
        Err(_) => bail!(t!("client-tls-the-password-is-wrong")),
    };
    let cert = parsed
        .cert
        .with_context(|| t!("client-tls-the-file-has-no-certificate"))?;
    let key = parsed
        .pkey
        .with_context(|| t!("client-tls-the-file-has-no-private-key"))?;
    ensure!(
        cert.public_key()?.public_eq(&key),
        t!("client-tls-the-files-key-doesnt-belong-to")
    );
    let expires = crate::manage::smime::expires(&cert);
    ensure!(
        expires > chrono::Utc::now().timestamp(),
        t!("client-tls-the-certificate-has-expired")
    );
    let mut chain = String::from_utf8(cert.to_pem()?)?;
    for extra in parsed.ca.into_iter().flatten() {
        chain.push_str(&String::from_utf8(extra.to_pem()?)?);
    }
    let label = Some(crate::manage::smime::name(cert.subject_name()))
        .filter(|n| !n.trim().is_empty())
        .or_else(|| crate::manage::smime::emails(&cert).into_iter().next())
        .unwrap_or_else(|| t!("client-tls-a-certificate").to_owned());
    let saved = Saved {
        chain,
        key: String::from_utf8(key.private_key_to_pem_pkcs8()?)?,
    };
    // Checked now, not at the first connection.
    saved.identity()?;
    Ok(Imported { saved, label })
}

/// A certificate, with its chain, and its key (PKCS#8), all in PEM and kept
/// elsewhere: an app's own registration's (`oauth::mtls`).
pub(crate) fn from_pem(chain: &str, key: &str) -> Result<Arc<ClientCert>> {
    let saved = Saved {
        chain: chain.to_owned(),
        key: key.to_owned(),
    };
    Ok(Arc::new(client_cert(saved.identity()?)))
}

/// The certificate presenting `identity`.
fn client_cert(identity: native_tls::Identity) -> ClientCert {
    #[cfg(test)]
    {
        let roots = TEST_ROOTS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter_map(|pem| native_tls::Certificate::from_pem(pem).ok())
            .collect();
        ClientCert::trusting(identity, roots)
    }
    #[cfg(not(test))]
    ClientCert::new(identity)
}

/// Authorities (PEM) the servers of certificates made from now on are also
/// verified with: tests' own, leaving the process's trust settings alone.
#[cfg(test)]
static TEST_ROOTS: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

#[cfg(test)]
pub(crate) fn trust_in_tests(pem: &[u8]) {
    let mut roots = TEST_ROOTS.lock().unwrap_or_else(|e| e.into_inner());
    if !roots.iter().any(|r| r == pem) {
        roots.push(pem.to_vec());
    }
}

/// Certificates in use, by owner (an account, or a calendar or contacts
/// source): read from the keychain once.
static KEPT: Mutex<Option<HashMap<String, Arc<ClientCert>>>> = Mutex::new(None);
/// Counted each time an account's certificate in use is replaced or let
/// go, so sessions signed in with the old one (`smtp::pool`) aren't used
/// again.
static TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many times certificates in use have changed in this process.
pub(crate) fn turn() -> u64 {
    TURN.load(std::sync::atomic::Ordering::Acquire)
}
fn turned() {
    TURN.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
}

/// The certificate the account (by id) presents, if it has one
/// (`chosen`: its `Account::client_certificate` names one).
pub(crate) fn of(account: &str, chosen: bool) -> Result<Option<Arc<ClientCert>>> {
    if !chosen {
        return Ok(None);
    }
    if let Some(cert) = KEPT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|kept| kept.get(account))
    {
        return Ok(Some(cert.clone()));
    }
    let saved: Saved = match keychain::read(&secret_id(account))? {
        Some(json) => serde_json::from_str(&json)
            .with_context(|| t!("client-tls-the-saved-certificate-couldnt-be-read"))?,
        None => bail!(t!("client-tls-the-certificate-isnt-in-the-keychain")),
    };
    let cert = Arc::new(client_cert(saved.identity()?));
    KEPT.lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(HashMap::new)
        .insert(account.to_owned(), cert.clone());
    Ok(Some(cert))
}

/// Uses `imported` for the account's connections from now on, without
/// keeping it yet: for signing in with it once before it's kept (`keep`),
/// or let go (`let_go`).
pub(crate) fn try_out(account: &str, imported: &Imported) -> Result<()> {
    let cert = Arc::new(client_cert(imported.saved.identity()?));
    KEPT.lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(HashMap::new)
        .insert(account.to_owned(), cert);
    turned();
    Ok(())
}

/// Keeps `imported` in the keychain as the account's certificate.
pub(crate) fn keep(account: &str, imported: &Imported) -> Result<()> {
    keychain::write(
        &secret_id(account),
        &serde_json::to_string(&imported.saved)?,
    )?;
    turned();
    Ok(())
}

/// Lets go of the certificate in use for the account: the one kept, if
/// any, is read from the keychain again when next needed.
pub(crate) fn let_go(account: &str) {
    if let Some(kept) = KEPT.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        kept.remove(account);
    }
    turned();
}

/// Removes the account's certificate from the keychain.
pub(crate) fn forget(account: &str) -> Result<()> {
    let_go(account);
    keychain::delete(&secret_id(account))
}

/// The system keychain; in tests, memory.
#[cfg(not(test))]
mod keychain {
    use anyhow::Result;
    pub(super) fn read(id: &str) -> Result<Option<String>> {
        crate::manage::store::read_secret_text(id)
    }
    pub(super) fn write(id: &str, text: &str) -> Result<()> {
        crate::manage::store::write_secret_text(id, text)
    }
    pub(super) fn delete(id: &str) -> Result<()> {
        crate::manage::store::delete_secret(id)
    }
}
#[cfg(test)]
mod keychain {
    use anyhow::Result;
    use std::collections::HashMap;
    use std::sync::Mutex;
    static MEMORY: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    pub(super) fn read(id: &str) -> Result<Option<String>> {
        Ok(MEMORY
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|m| m.get(id).cloned()))
    }
    pub(super) fn write(id: &str, text: &str) -> Result<()> {
        MEMORY
            .lock()
            .unwrap()
            .get_or_insert_with(HashMap::new)
            .insert(id.to_owned(), text.to_owned());
        Ok(())
    }
    pub(super) fn delete(id: &str) -> Result<()> {
        if let Some(m) = MEMORY.lock().unwrap().as_mut() {
            m.remove(id);
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use openssl::asn1::Asn1Time;
    use openssl::ec::{EcGroup, EcKey};
    use openssl::hash::MessageDigest;
    use openssl::nid::Nid;
    use openssl::pkey::{PKey, Private};
    use openssl::x509::{X509, X509NameBuilder};

    /// A self-signed certificate for `cn`, valid from yesterday for
    /// `days`, and its key.
    pub(crate) fn made(cn: &str, days: i64) -> (X509, PKey<Private>) {
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
        let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", cn).unwrap();
        let name = name.build();
        let mut b = X509::builder().unwrap();
        b.set_version(2).unwrap();
        b.set_subject_name(&name).unwrap();
        b.set_issuer_name(&name).unwrap();
        b.set_pubkey(&key).unwrap();
        let now = chrono::Utc::now().timestamp();
        b.set_not_before(&Asn1Time::from_unix(now - 86_400).unwrap())
            .unwrap();
        b.set_not_after(&Asn1Time::from_unix(now + days * 86_400).unwrap())
            .unwrap();
        b.sign(&key, MessageDigest::sha256()).unwrap();
        (b.build(), key)
    }

    pub(crate) fn pkcs12(cert: &X509, key: &PKey<Private>, password: &str) -> Vec<u8> {
        openssl::pkcs12::Pkcs12::builder()
            .name("client")
            .pkey(key)
            .cert(cert)
            .build2(password)
            .unwrap()
            .to_der()
            .unwrap()
    }

    #[test]
    fn pkcs12_files_are_read_checked_and_kept() {
        let (cert, key) = made("Ana Lima", 30);
        let der = pkcs12(&cert, &key, "secret");
        assert!(import(&der, "wrong").is_err());
        assert!(import(b"not a file", "secret").is_err());
        let imported = import(&der, "secret").unwrap();
        assert_eq!(imported.label, "Ana Lima");
        assert!(imported.saved.key.contains("BEGIN PRIVATE KEY"));
        // An expired one is refused.
        let (old, old_key) = made("Old", -1);
        assert!(import(&pkcs12(&old, &old_key, "x"), "x").is_err());

        let account = "client-tls-test";
        assert!(of(account, false).unwrap().is_none());
        assert!(of(account, true).is_err(), "not in the keychain");
        try_out(account, &imported).unwrap();
        assert!(of(account, true).unwrap().is_some(), "in use, not kept");
        let_go(account);
        assert!(of(account, true).is_err());
        keep(account, &imported).unwrap();
        assert!(of(account, true).unwrap().is_some(), "read back");
        forget(account).unwrap();
        assert!(of(account, true).is_err());
    }
}
