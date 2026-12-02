//! TLS client certificates of calendar and contacts sources' own
//! (`sync::client_tls`): a CalDAV server or calendar feed, a CardDAV
//! server or an LDAP directory that asks for one, set up with its own
//! sign-in rather than a mail account's. A source signing in as a mail
//! account presents that account's certificate instead (chosen in
//! Settings → Accounts), and sources reached through an account's API
//! (JMAP, Exchange, Google, Proton, Pinal) present the account's where it
//! has one.
//!
//! The certificate is kept in the keychain under the source's own name
//! (`calendar:caldav@<source>:client-certificate`, as its password is),
//! and a preference of the source's own names it (its subject), so it's
//! looked for without asking the keychain. That preference is apart from
//! the source's server, which syncing writes again as it learns things,
//! and is emptied when the source is disconnected. The server is signed in
//! to with it once before anything is kept.
use super::calendar::calendar_certificate_owner;
use super::contacts::contacts_certificate_owner;
use super::pim_sources::Pim;
use super::*;
use crate::sync::{caldav, carddav, client_tls};

/// Whether a calendar source's server can present a certificate of its own:
/// a CalDAV server or a feed, not signing in as a mail account.
pub fn calendar_takes_client_certificate(server: &caldav::Server) -> bool {
    (server.dav() || server.feed) && server.mail_account.is_empty()
}

/// Whether a contacts source's server can present a certificate of its own:
/// a CardDAV server or a directory, not signing in as a mail account nor
/// reached through one's API.
pub fn contacts_takes_client_certificate(server: &carddav::Server) -> bool {
    server.account().is_none()
}

impl Backend {
    /// Presents a TLS client certificate, from a PKCS#12 file and its
    /// password, to calendar source `id`'s server from now on (signing in
    /// with it once first; nothing is kept if that fails). Returns who it
    /// names.
    pub fn set_calendar_client_certificate(
        &self,
        id: &str,
        der: &[u8],
        password: &str,
    ) -> Result<String> {
        self.in_calendar_source(id, || {
            let server = self
                .calendar_server()
                .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
            ensure!(
                calendar_takes_client_certificate(&server),
                t!("source-certificates-this-source-signs-in-as-an-account")
            );
            let imported = client_tls::import(der, password)?;
            let owner = calendar_certificate_owner();
            // Presented by what the check does: as if kept, without being.
            client_tls::try_out(&owner, &imported)?;
            let tried = crate::sync::trust::Tls::new(self.tls_connector()?)
                .with_client(client_tls::of(&owner, true)?);
            let kept = self
                .try_calendar_server(&server, tried)
                .and_then(|()| client_tls::keep(&owner, &imported))
                .and_then(|()| self.note_calendar_client_certificate(&imported.label));
            if let Err(e) = kept {
                // The certificate it had before (if any) is read again.
                client_tls::let_go(&owner);
                return Err(e);
            }
            Ok(imported.label)
        })
    }

    /// Signs in to (or reads) calendar server `server` with `tls`.
    fn try_calendar_server(
        &self,
        server: &caldav::Server,
        tls: crate::sync::trust::Tls,
    ) -> Result<()> {
        if server.feed {
            crate::sync::feed::fetch(&server.url, "", tls)?;
        } else {
            caldav::calendars(server, &self.calendar_password()?, tls)?;
        }
        Ok(())
    }

    /// Stops presenting calendar source `id`'s own client certificate, and
    /// removes it from the keychain.
    pub fn remove_calendar_client_certificate(&self, id: &str) -> Result<()> {
        self.in_calendar_source(id, || {
            self.note_calendar_client_certificate("")?;
            client_tls::forget(&calendar_certificate_owner())
        })
    }

    /// Presents a TLS client certificate, from a PKCS#12 file and its
    /// password, to contacts source `id`'s server (CardDAV or a directory)
    /// from now on, signing in with it once first; nothing is kept if that
    /// fails. A directory signed in to without a user then signs in with
    /// the certificate where it takes that (SASL EXTERNAL). Returns who it
    /// names.
    pub fn set_contacts_client_certificate(
        &self,
        id: &str,
        der: &[u8],
        password: &str,
    ) -> Result<String> {
        self.in_contacts_source(id, || {
            let server = self
                .contacts_server()
                .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
            ensure!(
                contacts_takes_client_certificate(&server),
                t!("source-certificates-this-source-signs-in-as-an-account")
            );
            let imported = client_tls::import(der, password)?;
            let owner = contacts_certificate_owner();
            client_tls::try_out(&owner, &imported)?;
            let tried = crate::sync::trust::Tls::new(self.tls_connector()?)
                .with_client(client_tls::of(&owner, true)?);
            let kept = self
                .try_contacts_server(&server, tried)
                .and_then(|()| client_tls::keep(&owner, &imported))
                .and_then(|()| self.note_contacts_client_certificate(&imported.label));
            if let Err(e) = kept {
                client_tls::let_go(&owner);
                return Err(e);
            }
            Ok(imported.label)
        })
    }

    /// Signs in to contacts server `server` with `tls`.
    fn try_contacts_server(
        &self,
        server: &carddav::Server,
        tls: crate::sync::trust::Tls,
    ) -> Result<()> {
        if let Some(dir) = &server.ldap {
            self.with_ldap_login_as(server, dir, tls, |login, tls| {
                crate::sync::ldap::connect(&server.url, login, tls)
            })?;
        } else {
            carddav::books(server, &self.contacts_password()?, tls)?;
        }
        Ok(())
    }

    /// Stops presenting contacts source `id`'s own client certificate, and
    /// removes it from the keychain.
    pub fn remove_contacts_client_certificate(&self, id: &str) -> Result<()> {
        self.in_contacts_source(id, || {
            self.note_contacts_client_certificate("")?;
            client_tls::forget(&contacts_certificate_owner())
        })
    }

    /// Every source of `kind` that can present a certificate of its own:
    /// (id, its name as Settings shows it, who its certificate names; empty
    /// where it has none).
    pub fn sources_taking_client_certificates(&self, kind: Pim) -> Vec<(String, String, String)> {
        match kind {
            Pim::Calendar => self
                .calendar_source_ids()
                .into_iter()
                .filter_map(|id| {
                    let server = self.in_calendar_source(&id, || self.calendar_server())?;
                    calendar_takes_client_certificate(&server).then(|| {
                        let label = self.calendar_source_label(&id);
                        let certificate =
                            self.in_calendar_source(&id, || self.calendar_client_certificate());
                        (id, label, certificate)
                    })
                })
                .collect(),
            Pim::Contacts => self
                .contacts_source_ids()
                .into_iter()
                .filter_map(|id| {
                    let server = self.in_contacts_source(&id, || self.contacts_server())?;
                    contacts_takes_client_certificate(&server).then(|| {
                        let label = self.contacts_source_label(&id);
                        let certificate =
                            self.in_contacts_source(&id, || self.contacts_client_certificate());
                        (id, label, certificate)
                    })
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::client_tls::tests::{made, pkcs12};
    use openssl::ssl::{SslAcceptor, SslMethod, SslVerifyMode};
    use std::io::{Read as _, Write as _};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    /// The feed: one event tomorrow.
    fn feed() -> String {
        let day = (chrono::Utc::now() + chrono::Duration::days(1)).format("%Y%m%d");
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//EN\r\nX-WR-CALNAME:Rota\r\nBEGIN:VEVENT\r\nUID:rota-1\r\nDTSTAMP:{day}T000000Z\r\nDTSTART:{day}T090000Z\r\nDTEND:{day}T100000Z\r\nSUMMARY:On call\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    }

    /// A server's certificate for 127.0.0.1 (self-signed) and its key.
    fn server_identity() -> (
        openssl::x509::X509,
        openssl::pkey::PKey<openssl::pkey::Private>,
    ) {
        let group =
            openssl::ec::EcGroup::from_curve_name(openssl::nid::Nid::X9_62_PRIME256V1).unwrap();
        let key = openssl::pkey::PKey::from_ec_key(openssl::ec::EcKey::generate(&group).unwrap())
            .unwrap();
        let mut name = openssl::x509::X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "calendar").unwrap();
        let name = name.build();
        let mut b = openssl::x509::X509::builder().unwrap();
        b.set_version(2).unwrap();
        b.set_subject_name(&name).unwrap();
        b.set_issuer_name(&name).unwrap();
        b.set_pubkey(&key).unwrap();
        b.set_not_before(&openssl::asn1::Asn1Time::days_from_now(0).unwrap())
            .unwrap();
        b.set_not_after(&openssl::asn1::Asn1Time::days_from_now(30).unwrap())
            .unwrap();
        let san = openssl::x509::extension::SubjectAlternativeName::new()
            .ip("127.0.0.1")
            .build(&b.x509v3_context(None, None))
            .unwrap();
        b.append_extension(san).unwrap();
        b.sign(&key, openssl::hash::MessageDigest::sha256())
            .unwrap();
        (b.build(), key)
    }

    /// A calendar feed over HTTPS that asks for a client certificate issued
    /// as `client` and refuses the handshake without one. Its port, the
    /// requests answered, and its switch off.
    fn feed_server(
        cert: &openssl::x509::X509,
        key: &openssl::pkey::PKey<openssl::pkey::Private>,
        client: &openssl::x509::X509,
    ) -> (u16, Arc<AtomicUsize>, Arc<AtomicBool>) {
        let mut b = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls()).unwrap();
        b.set_private_key(key).unwrap();
        b.set_certificate(cert).unwrap();
        let mut roots = openssl::x509::store::X509StoreBuilder::new().unwrap();
        roots.add_cert(client.clone()).unwrap();
        b.set_verify_cert_store(roots.build()).unwrap();
        b.set_verify(SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT);
        let acceptor = Arc::new(b.build());
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (answered, stop) = (
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicBool::new(false)),
        );
        let (counting, stopping) = (answered.clone(), stop.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if stopping.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(stream) = stream else { continue };
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let (acceptor, counting) = (acceptor.clone(), counting.clone());
                std::thread::spawn(move || {
                    let Ok(mut tls) = acceptor.accept(stream) else {
                        return;
                    };
                    let mut head = Vec::new();
                    let mut byte = [0u8; 1];
                    while !head.ends_with(b"\r\n\r\n") && head.len() < 16_384 {
                        match tls.read(&mut byte) {
                            Ok(1) => head.push(byte[0]),
                            _ => return,
                        }
                    }
                    let feed = feed();
                    let reply = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/calendar\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{feed}",
                        feed.len()
                    );
                    if tls.write_all(reply.as_bytes()).is_ok() {
                        counting.fetch_add(1, Ordering::SeqCst);
                    }
                    let _ = tls.flush();
                });
            }
        });
        (port, answered, stop)
    }

    fn backend() -> Result<(Backend, std::path::PathBuf)> {
        let path =
            std::env::temp_dir().join(format!("picacho-source-cert-{}", uuid::Uuid::new_v4()));
        let mut b = Backend::new(Arc::new(Store::open(&path)?));
        b.test_secret = Some(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        Ok((b, path))
    }

    /// A feed asking for a client certificate: refused without one; the
    /// one chosen (with its password) is tried before it's kept, then
    /// presented at every read; removed, it's gone from the keychain.
    #[test]
    fn a_calendar_source_presents_its_own_certificate() -> Result<()> {
        let (server_cert, server_key) = server_identity();
        let (client_cert, client_key) = made("Ana Lima", 30);
        let (port, answered, stop) = feed_server(&server_cert, &server_key, &client_cert);
        // The feed's own certificate is trusted for this test alone.
        crate::sync::client_tls::trust_in_tests(&server_cert.to_pem()?);
        let (mut b, path) = backend()?;
        b.test_certificate = Some(server_cert.to_pem()?);
        let url = format!("https://127.0.0.1:{port}/rota.ics");
        // Set up as a feed already is (reading it now would be refused).
        b.in_calendar_source("", || {
            b.keep_calendar_server(&caldav::Server {
                url: url.clone(),
                feed: true,
                ..Default::default()
            })
        })?;
        assert_eq!(
            b.sources_taking_client_certificates(Pim::Calendar),
            [(String::new(), b.calendar_source_label(""), String::new())]
        );
        let server = b.in_calendar_source("", || b.calendar_server()).unwrap();
        let plain = b.in_calendar_source("", || b.calendar_tls(&server))?;
        assert!(!plain.presents());
        assert!(
            b.in_calendar_source("", || b.try_calendar_server(&server, plain))
                .is_err(),
            "refused without a certificate"
        );

        let p12 = pkcs12(&client_cert, &client_key, "pw");
        // A wrong password: nothing kept.
        assert!(b.set_calendar_client_certificate("", &p12, "nope").is_err());
        let owner = b.in_calendar_source("", calendar_certificate_owner);
        assert_eq!(owner, "calendar:caldav");
        assert!(client_tls::of(&owner, true).is_err());

        assert_eq!(
            b.set_calendar_client_certificate("", &p12, "pw")?,
            "Ana Lima"
        );
        assert_eq!(answered.load(Ordering::SeqCst), 1, "tried before kept");
        assert_eq!(
            b.in_calendar_source("", || b.calendar_client_certificate()),
            "Ana Lima"
        );
        assert!(
            b.in_calendar_source("", || b.calendar_tls(&server))?
                .presents()
        );
        // Syncing writes the server again: the certificate stays.
        b.in_calendar_source("", || b.keep_calendar_server(&server))?;
        // Read again, presenting it.
        b.sync_calendar()?;
        assert!(answered.load(Ordering::SeqCst) >= 2);
        assert!(
            b.calendar_events()
                .iter()
                .any(|e| e.event.summary == "On call")
        );
        assert_eq!(
            b.sources_taking_client_certificates(Pim::Calendar)[0].2,
            "Ana Lima"
        );

        b.remove_calendar_client_certificate("")?;
        assert!(
            b.in_calendar_source("", || b.calendar_client_certificate())
                .is_empty()
        );
        assert!(client_tls::of(&owner, true).is_err(), "forgotten");
        let tls = b.in_calendar_source("", || b.calendar_tls(&server))?;
        assert!(!tls.presents());
        assert!(
            b.in_calendar_source("", || b.try_calendar_server(&server, tls))
                .is_err()
        );
        // Chosen again, then the source disconnected: it goes with it.
        b.set_calendar_client_certificate("", &p12, "pw")?;
        b.disconnect_calendar()?;
        assert!(
            b.in_calendar_source("", || b.calendar_client_certificate())
                .is_empty()
        );
        assert!(client_tls::of(&owner, true).is_err(), "forgotten with it");
        stop.store(true, Ordering::SeqCst);
        let _ = std::net::TcpStream::connect(("127.0.0.1", port));
        drop(b);
        std::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// Sources signing in as a mail account present the account's
    /// certificate, and take none of their own; API sources neither.
    #[test]
    fn sources_signing_in_as_an_account_present_its_certificate() -> Result<()> {
        let (b, path) = backend()?;
        let mut a = Account::new(Provider::Imap);
        a.email = "ana@corp.example".into();
        a.incoming_host = "imap.corp.example".into();
        a.smtp_host = "smtp.corp.example".into();
        b.store.save_account(&a)?;
        let linked = carddav::Server {
            url: "https://dav.corp.example/".into(),
            mail_account: a.id.clone(),
            ..Default::default()
        };
        assert!(!contacts_takes_client_certificate(&linked));
        assert!(!contacts_takes_client_certificate(&carddav::Server {
            jmap_account: a.id.clone(),
            ..Default::default()
        }));
        assert!(contacts_takes_client_certificate(&carddav::Server {
            url: "ldaps://ldap.corp.example".into(),
            ..Default::default()
        }));
        assert!(!calendar_takes_client_certificate(&caldav::Server {
            url: "https://dav.corp.example/".into(),
            mail_account: a.id.clone(),
            ..Default::default()
        }));
        assert!(!calendar_takes_client_certificate(&caldav::Server {
            ews_account: a.id.clone(),
            ..Default::default()
        }));
        b.in_contacts_source("", || b.keep_contacts_server(&linked))?;
        let p12 = {
            let (cert, key) = made("Ana Lima", 30);
            pkcs12(&cert, &key, "pw")
        };
        assert!(b.set_contacts_client_certificate("", &p12, "pw").is_err());
        assert!(
            b.sources_taking_client_certificates(Pim::Contacts)
                .is_empty()
        );

        // Without a certificate of its own, the account presents none.
        assert!(
            !b.in_contacts_source("", || b.contacts_tls(&linked))?
                .presents()
        );
        // The account's, once it has one.
        let imported = client_tls::import(&p12, "pw")?;
        client_tls::keep(&a.id, &imported)?;
        a.client_certificate = imported.label.clone();
        b.store.save_account(&a)?;
        assert!(
            b.in_contacts_source("", || b.contacts_tls(&linked))?
                .presents()
        );
        assert!(b.account_tls(&a)?.presents());
        // Accounts of a provider's own API take none.
        assert!(a.takes_client_certificate());
        assert!(Account::new(Provider::Jmap).takes_client_certificate());
        assert!(Account::new(Provider::Ews).takes_client_certificate());
        assert!(!Account::new(Provider::Gmail).takes_client_certificate());
        assert!(!Account::new(Provider::Proton).takes_client_certificate());
        client_tls::forget(&a.id)?;
        drop(b);
        std::fs::remove_dir_all(path)?;
        Ok(())
    }
}
