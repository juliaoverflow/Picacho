//! Calendars and contacts are kept apart from mail: each has its own
//! server, set up in Settings → Calendar and Settings → Contacts, and
//! removing or changing a mail account doesn't change them. As an option,
//! either can use one of your mail accounts as its provider, signed in as
//! that account already is:
//!
//! - a JMAP account: its server's calendars and contacts (JMAP for
//!   Calendars and Contacts; see `connect_jmap_calendar`);
//! - an Outlook account on Microsoft Graph, or an Exchange Server account
//!   (EWS): Exchange's calendars and contacts, and its directory;
//! - a Google account: the Google Calendar and People APIs, with the
//!   account's OAuth token. Google asks once for calendar or contacts
//!   access on top of mail (incremental authorization);
//! - a Proton account signed in without Bridge: Proton Calendar and Proton
//!   Contacts, end-to-end encrypted with the account's own keys;
//! - a zero-access Pinal Mail account: its calendars and contacts, sealed
//!   to the account's own keys at Pinal Mail (`sync::za`), opened here;
//!   Pinal is asked once, in the browser, for calendar and contacts access;
//! - any other mail account with a password: its domain's CalDAV and
//!   CardDAV, found as for any server (SRV and `.well-known`, RFC 6764),
//!   with the account's password. iCloud, Fastmail, mailbox.org,
//!   Nextcloud and others serve both.
//!
//! Each can be the first source or one more beside it (`pim_sources`).
use super::*;
use crate::sync::{caldav, carddav};

/// What a mail account can be for calendars and contacts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailProvider {
    /// JMAP for Calendars and Contacts.
    Jmap,
    /// Exchange's calendars and contacts through Microsoft Graph.
    Graph,
    /// Exchange Server's, through Exchange Web Services.
    Ews,
    /// Google's Calendar and People APIs, with the OAuth token.
    Google,
    /// Proton Calendar and Proton Contacts, with the account's session.
    Proton,
    /// A zero-access Pinal account's sealed calendars and contacts.
    Pinal,
    /// A Tuta account's calendars and contacts, through its session.
    Tuta,
    /// The domain's CalDAV and CardDAV, with the account's password.
    Dav,
}

impl MailProvider {
    /// What `a` can provide, if anything (see the module comment).
    pub fn of(a: &Account) -> Option<Self> {
        if a.zero_access() {
            return Some(Self::Pinal);
        }
        match a.provider {
            Provider::Jmap => Some(Self::Jmap),
            Provider::Outlook if a.graph() => Some(Self::Graph),
            // ActiveSync's calendars and contacts aren't read here yet.
            Provider::Ews if a.activesync() => None,
            Provider::Ews => Some(Self::Ews),
            Provider::Gmail if a.sso.is_none() => Some(Self::Google),
            Provider::Proton => Some(Self::Proton),
            Provider::Tuta => Some(Self::Tuta),
            Provider::Outlook => None,
            Provider::Imap | Provider::Pop3 if !a.oauth && !a.kerberos => Some(Self::Dav),
            _ => None,
        }
    }
}

impl Backend {
    /// The secret a DAV server shared with a mail account signs in with:
    /// the account's fresh OAuth token, or its password.
    pub(super) fn mail_account_secret(&self, id: &str) -> Result<String> {
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == id)
            .with_context(|| t!("manage-dav-accounts-the-mail-account-your-calendars-or"))?;
        let s = self.credentials(&a)?;
        Ok(if a.oauth { s.access_token } else { s.password })
    }

    /// The access token a DAV server signed in to in the browser (OAuth,
    /// `sync::oauth::dav`) takes, from its tokens in the keychain entry
    /// `entry`: renewed first where it expires soon, and kept again. One
    /// renewal at a time, so a refresh token the server replaces with each
    /// renewal isn't spent twice.
    pub(super) fn dav_access_token(&self, entry: &str) -> Result<String> {
        static RENEWING: Mutex<()> = Mutex::new(());
        let read = || {
            store::read_secret_text(entry)?
                .as_deref()
                .and_then(crate::sync::oauth::dav::DavTokens::parse)
                .ok_or_else(|| {
                    anyhow::anyhow!(t!("sync-oauth-dav-sign-in-to-the-server-again"))
                        .context(crate::manage::status::AccessFailure::Authentication)
                })
        };
        // The certificate a token is bound to stays with the account's.
        let bind = |tokens: &crate::sync::oauth::dav::DavTokens| {
            let client_secret = if tokens.certificate_bound {
                self.exchange_subject(&tokens.exchanged_from)?.client_secret
            } else {
                String::new()
            };
            tokens.bind_as(&client_secret)
        };
        // A token still good is used without waiting for another renewal.
        let tokens = read()?;
        if !tokens.expiring(chrono::Utc::now().timestamp()) {
            bind(&tokens)?;
            return Ok(tokens.access_token);
        }
        let _one = RENEWING.lock().unwrap_or_else(|e| e.into_inner());
        // Read again: another renewal may have just kept new ones.
        let mut tokens = read()?;
        let renewed = if tokens.refresh_token.is_empty() && !tokens.exchanged_from.is_empty() {
            let subject = self.exchange_subject(&tokens.exchanged_from)?;
            crate::sync::oauth::dav::renew_exchanged(&mut tokens, &subject)?
        } else {
            crate::sync::oauth::dav::renew(&mut tokens)?
        };
        if renewed {
            store::write_secret_text(entry, &tokens.to_text()?)?;
        }
        bind(&tokens)?;
        Ok(tokens.access_token)
    }

    /// Signs in to a DAV server (`oauth::dav::sign_in`), with the
    /// organization accounts' tokens offered for exchange first.
    pub(super) fn dav_sign_in(
        &self,
        url: &str,
        service: &str,
        tls: crate::sync::trust::Tls,
        client_id: &str,
        user: &str,
        cancel: Arc<AtomicBool>,
    ) -> Result<crate::sync::oauth::dav::DavTokens> {
        crate::sync::oauth::dav::sign_in(
            url,
            service,
            tls,
            client_id,
            user,
            &|issuer| self.exchange_subjects(issuer),
            cancel,
        )
    }

    /// The organization accounts signed in with `issuer`, as subjects for a
    /// DAV server's tokens (RFC 8693, `oauth::token_exchange`). Those whose
    /// sign-in can't be read now, or whose tokens are DPoP-bound (a proof
    /// of their key can't go with an exchange), are left out.
    fn exchange_subjects(&self, issuer: &str) -> Vec<crate::sync::oauth::token_exchange::Subject> {
        let Ok(accounts) = self.store.accounts() else {
            return Vec::new();
        };
        accounts
            .iter()
            .filter(|a| {
                a.oauth
                    && !a.client_id.is_empty()
                    && a.sso.as_ref().is_some_and(|s| {
                        crate::sync::oauth::token_exchange::same_issuer(&s.issuer, issuer)
                    })
            })
            .filter_map(|a| self.exchange_subject(&a.id).ok())
            .collect()
    }

    /// The account `id`'s access token, renewed where it's about to expire,
    /// with the client it was issued to.
    fn exchange_subject(&self, id: &str) -> Result<crate::sync::oauth::token_exchange::Subject> {
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == id && a.oauth)
            .ok_or_else(|| {
                anyhow::anyhow!(t!("sync-oauth-dav-sign-in-to-the-server-again"))
                    .context(crate::manage::status::AccessFailure::Authentication)
            })?;
        let secret = self.credentials(&a)?;
        ensure!(
            !secret.dpop && !secret.access_token.is_empty(),
            t!("sync-oauth-dav-sign-in-to-the-server-again")
        );
        Ok(crate::sync::oauth::token_exchange::Subject {
            account: a.id,
            access_token: secret.access_token,
            client_id: a.client_id,
            client_secret: secret.client_secret,
            issuer: a.sso.map(|s| s.issuer).unwrap_or_default(),
        })
    }

    /// Gives up the tokens of a DAV server signed in to in the browser,
    /// kept in `entry`, as it's disconnected. Best effort: they expire at
    /// the server anyway.
    #[cfg_attr(test, allow(dead_code))]
    pub(super) fn give_up_dav_tokens(&self, entry: &str) {
        if let Ok(Some(text)) = store::read_secret_text(entry)
            && let Some(tokens) = crate::sync::oauth::dav::DavTokens::parse(&text)
        {
            let _ = crate::sync::oauth::dav::give_up(&tokens);
        }
    }

    /// The server calendars would use with `a` as their provider: where it
    /// is and how to sign in.
    fn mail_caldav(&self, a: &Account) -> Result<caldav::Server> {
        let kind = MailProvider::of(a).with_context(|| {
            t!("manage-dav-accounts-this-accounts-provider-doesnt-offer-calendars")
        })?;
        Ok(match kind {
            MailProvider::Jmap => bail!("JMAP calendars are set up with connect_jmap_calendar."),
            MailProvider::Graph => {
                bail!("Exchange calendars are set up with connect_graph_calendar.")
            }
            MailProvider::Ews => bail!("Exchange calendars are set up with connect_ews_calendar."),
            MailProvider::Google => {
                bail!("Google calendars are set up with connect_google_calendar.")
            }
            MailProvider::Proton => {
                bail!("Proton calendars are set up with connect_proton_calendar.")
            }
            MailProvider::Pinal => {
                bail!("Pinal calendars are set up with connect_pinal_calendar.")
            }
            MailProvider::Tuta => bail!("Tuta calendars are set up with connect_tuta_calendar."),
            MailProvider::Dav => caldav::Server {
                url: mail_domain(a)?,
                user: a.login().to_owned(),
                mail_account: a.id.clone(),
                ..Default::default()
            },
        })
    }

    /// As `mail_caldav`, for contacts.
    fn mail_carddav(&self, a: &Account) -> Result<carddav::Server> {
        let kind = MailProvider::of(a).with_context(|| {
            t!("manage-dav-accounts-this-accounts-provider-doesnt-offer-contacts")
        })?;
        Ok(match kind {
            MailProvider::Jmap => bail!("JMAP contacts are set up with connect_jmap_contacts."),
            MailProvider::Graph => {
                bail!("Exchange contacts are set up with connect_graph_contacts.")
            }
            MailProvider::Ews => bail!("Exchange contacts are set up with connect_ews_contacts."),
            MailProvider::Google => {
                bail!("Google contacts are set up with connect_google_contacts.")
            }
            MailProvider::Proton => {
                bail!("Proton contacts are set up with connect_proton_contacts.")
            }
            MailProvider::Pinal => {
                bail!("Pinal contacts are set up with connect_pinal_contacts.")
            }
            MailProvider::Tuta => bail!("Tuta contacts are set up with connect_tuta_contacts."),
            MailProvider::Dav => carddav::Server {
                url: mail_domain(a)?,
                user: a.login().to_owned(),
                mail_account: a.id.clone(),
                ..Default::default()
            },
        })
    }

    /// Google: asks, in the browser, for calendar or contacts access on top
    /// of mail, and keeps the token that covers both. Where it was already
    /// given, nothing is asked.
    pub(super) fn grant_google(
        &self,
        a: &Account,
        scope: &str,
        cancel: Arc<AtomicBool>,
    ) -> Result<()> {
        self.grant_google_all(a, &[scope], cancel)
    }
    /// `grant_google` for several scopes, asked for in one go.
    pub(super) fn grant_google_all(
        &self,
        a: &Account,
        scopes: &[&str],
        cancel: Arc<AtomicBool>,
    ) -> Result<()> {
        let mut granted = self.granted_scopes(a);
        let before = granted.len();
        for scope in scopes {
            if !granted.iter().any(|g| g == scope) {
                granted.push((*scope).to_owned());
            }
        }
        if granted.len() == before {
            return Ok(());
        }
        let asked: Vec<&str> = granted.iter().map(String::as_str).collect();
        let grant = crate::sync::oauth::authorize_with(a, &asked, cancel)?;
        let (secret, _) = crate::sync::oauth::redeem(a, &grant)?;
        self.save_credentials(&a.id, &secret)?;
        self.store
            .set_preference(&granted_key(&a.id), &serde_json::to_string(&granted)?)?;
        Ok(())
    }
    fn granted_scopes(&self, a: &Account) -> Vec<String> {
        self.store
            .preference(&granted_key(&a.id))
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    pub(super) fn granted(&self, a: &Account, scope: &str) -> bool {
        self.granted_scopes(a).iter().any(|s| s == scope)
    }

    /// Uses mail account `a` as the calendar provider (see the module
    /// comment), signed in as it is. `cancel` stops Google's browser step.
    /// Within a calendar source (`add_calendar_source`), it is that one's.
    pub fn use_mail_account_for_calendar(
        &self,
        a: &Account,
        cancel: Arc<AtomicBool>,
    ) -> Result<usize> {
        match MailProvider::of(a) {
            Some(MailProvider::Jmap) => self.connect_jmap_calendar(a),
            Some(MailProvider::Graph) => self.connect_graph_calendar(a),
            Some(MailProvider::Ews) => self.connect_ews_calendar(a),
            Some(MailProvider::Google) => {
                self.grant_google(a, crate::sync::oauth::GOOGLE_CALENDAR, cancel)?;
                self.connect_google_calendar(a)
            }
            Some(MailProvider::Proton) => self.connect_proton_calendar(a),
            Some(MailProvider::Tuta) => self.connect_tuta_calendar(a),
            Some(MailProvider::Pinal) => {
                self.grant_pinal_pim(a, cancel)?;
                self.connect_pinal_calendar(a)
            }
            _ => {
                let server = self.mail_caldav(a)?;
                let secret = self.mail_account_secret(&a.id)?;
                self.connect_calendar(server, &secret)
            }
        }
    }

    /// As `use_mail_account_for_calendar`, for contacts.
    pub fn use_mail_account_for_contacts(
        &self,
        a: &Account,
        cancel: Arc<AtomicBool>,
    ) -> Result<usize> {
        match MailProvider::of(a) {
            Some(MailProvider::Jmap) => self.connect_jmap_contacts(a),
            Some(MailProvider::Graph) => self.connect_graph_contacts(a),
            Some(MailProvider::Ews) => self.connect_ews_contacts(a),
            Some(MailProvider::Google) => {
                self.grant_google(a, crate::sync::oauth::GOOGLE_PEOPLE, cancel)?;
                self.connect_google_contacts(a)
            }
            Some(MailProvider::Proton) => self.connect_proton_contacts(a),
            Some(MailProvider::Tuta) => self.connect_tuta_contacts(a),
            Some(MailProvider::Pinal) => {
                self.grant_pinal_pim(a, cancel)?;
                self.connect_pinal_contacts(a)
            }
            _ => {
                let server = self.mail_carddav(a)?;
                let secret = self.mail_account_secret(&a.id)?;
                self.connect_contacts(server, &secret)
            }
        }
    }

    /// The mail account the first calendar source signs in with, if it
    /// shares one's.
    pub fn calendar_mail_account(&self) -> Option<String> {
        self.primary_calendar_server()
            .and_then(|s| s.account().map(str::to_owned))
    }
    /// The mail account the first contacts source signs in with, if it
    /// shares one's.
    pub fn contacts_mail_account(&self) -> Option<String> {
        self.primary_contacts_server()
            .and_then(|s| s.account().map(str::to_owned))
    }
}

/// Where Google's extra grants for an account are kept.
fn granted_key(account: &str) -> String {
    format!("google_granted:{account}")
}

/// The domain of `a`'s address, as discovery starts from it (RFC 6764).
fn mail_domain(a: &Account) -> Result<String> {
    let domain = a
        .email
        .rsplit_once('@')
        .map(|(_, d)| d.trim())
        .filter(|d| !d.is_empty())
        .with_context(|| t!("manage-dav-accounts-this-accounts-address-has-no-domain"))?;
    Ok(domain.to_owned())
}

#[cfg(test)]
#[path = "dav_oauth_tests.rs"]
mod dav_oauth_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn account(provider: Provider) -> Account {
        Account {
            email: "ana@example.org".into(),
            ..Account::new(provider)
        }
    }

    /// What each kind of mail account can provide.
    #[test]
    fn mail_accounts_offer_what_their_provider_serves() {
        assert_eq!(
            MailProvider::of(&account(Provider::Jmap)),
            Some(MailProvider::Jmap)
        );
        let gmail = Account {
            oauth: true,
            ..account(Provider::Gmail)
        };
        assert_eq!(MailProvider::of(&gmail), Some(MailProvider::Google));
        assert_eq!(
            MailProvider::of(&account(Provider::Imap)),
            Some(MailProvider::Dav)
        );
        // Proton without Bridge: Proton Calendar and Contacts. Outlook over
        // IMAP has neither (Microsoft Graph has both).
        assert_eq!(MailProvider::of(&account(Provider::Outlook)), None);
        assert_eq!(
            MailProvider::of(&account(Provider::Proton)),
            Some(MailProvider::Proton)
        );
        // An organization's sign-in or a Kerberos ticket has no password
        // a DAV server would take.
        let kerberos = Account {
            kerberos: true,
            ..account(Provider::Imap)
        };
        assert_eq!(MailProvider::of(&kerberos), None);
    }

    /// A DAV server: the address's domain, discovered as any server is,
    /// with its password, naming the mail account. Google's and Proton's
    /// have APIs of their own (`connect_google_calendar`…), not DAV.
    #[test]
    fn servers_from_mail_accounts_name_them_and_how_to_sign_in() -> Result<()> {
        let path =
            crate::sys::temp_dir().join(format!("picacho-dav-accounts-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let gmail = Account {
            oauth: true,
            id: "g".into(),
            ..account(Provider::Gmail)
        };
        assert!(b.mail_caldav(&gmail).is_err() && b.mail_carddav(&gmail).is_err());
        assert!(b.mail_caldav(&account(Provider::Proton)).is_err());
        let imap = Account {
            id: "i".into(),
            username: "ana".into(),
            ..account(Provider::Imap)
        };
        let cal = b.mail_caldav(&imap)?;
        assert_eq!(
            (cal.url.as_str(), cal.user.as_str(), cal.bearer),
            ("example.org", "ana", false)
        );
        assert!(b.mail_caldav(&account(Provider::Outlook)).is_err());
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// Calendars sharing a mail account's sign-in read it from that
    /// account each time (a token renewed there is the one used); removed,
    /// they say to choose another rather than signing in as no one. Their
    /// own server setting stays apart from the account's mail.
    #[test]
    fn shared_sign_ins_follow_the_mail_account() -> Result<()> {
        let path =
            crate::sys::temp_dir().join(format!("picacho-dav-accounts-{}", uuid::Uuid::new_v4()));
        let mut b = Backend::new(Arc::new(Store::open(&path)?));
        let imap = Account {
            id: "i".into(),
            ..account(Provider::Imap)
        };
        b.store.save_account(&imap)?;
        b.test_secret = Some(Secret {
            password: "mail-password".into(),
            ..Default::default()
        });
        assert_eq!(b.mail_account_secret("i")?, "mail-password");
        let server = caldav::Server {
            mail_account: "i".into(),
            ..b.mail_caldav(&imap)?
        };
        b.store
            .set_preference("calendar_server", &serde_json::to_string(&server)?)?;
        assert_eq!(b.calendar_mail_account().as_deref(), Some("i"));
        // A token is what an OAuth account's calendars sign in with.
        let gmail = Account {
            id: "g".into(),
            oauth: true,
            ..account(Provider::Gmail)
        };
        b.store.save_account(&gmail)?;
        b.test_secret = Some(Secret {
            access_token: "token".into(),
            password: "x".into(),
            ..Default::default()
        });
        assert_eq!(b.mail_account_secret("g")?, "token");
        let err = b.mail_account_secret("gone").unwrap_err();
        assert!(format!("{err:#}").contains("Choose another"), "{err:#}");
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }
}
