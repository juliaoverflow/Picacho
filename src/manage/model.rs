pub use crate::manage::shared_str::SharedStr;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Provider {
    Gmail,
    Outlook,
    Imap,
    Pop3,
    /// Proton's own API, without Proton Mail Bridge (`sync/proton.rs`).
    Proton,
    /// JMAP (RFC 8620/8621) over HTTPS, for reading and sending alike
    /// (`sync/jmap.rs`).
    Jmap,
    /// Exchange Web Services: Exchange Server in an organization's own
    /// data center, for mail, calendars and contacts (`sync/ews.rs`).
    Ews,
    /// Tuta's own API (`sync/tuta.rs`).
    Tuta,
}
impl Provider {
    pub fn label(self) -> &'static str {
        match self {
            Self::Gmail => "Gmail",
            Self::Outlook => "Outlook",
            Self::Imap => "IMAP",
            Self::Pop3 => "POP3",
            Self::Proton => "Proton API",
            Self::Jmap => "JMAP",
            Self::Ews => "Exchange",
            Self::Tuta => "Tuta API",
        }
    }
    /// Whether its mail comes over IMAP (anything but POP3, Proton's and
    /// Tuta's APIs, JMAP and Exchange).
    pub fn imap(self) -> bool {
        !matches!(
            self,
            Self::Pop3 | Self::Proton | Self::Jmap | Self::Ews | Self::Tuta
        )
    }
    /// Whether it sends through its own API rather than SMTP.
    pub fn api_sending(self) -> bool {
        matches!(self, Self::Proton | Self::Jmap | Self::Ews | Self::Tuta)
    }
}
/// The mail services offered when adding an account. `Provider` is the
/// protocol behaviour; a service picks one along with its servers and the
/// simplest way to sign in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Service {
    Pinal,
    Gmail,
    Outlook,
    ICloud,
    Fastmail,
    Zoho,
    /// Proton Mail through Proton Mail Bridge on this computer (IMAP/SMTP).
    ProtonBridge,
    /// Proton Mail directly through Proton's API, without Bridge.
    Proton,
    /// Tuta Mail through Tuta's API.
    Tuta,
    /// An organization's own Exchange Server, through Exchange Web Services.
    Exchange,
    /// Any other server, found by autoconfiguration or entered by hand.
    #[default]
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignIn {
    /// Pinal Accounts in the browser; Pinal's mail server takes its tokens.
    Pinal,
    /// Proton's own sign-in (SRP), with a two-factor code and mailbox
    /// password where the account has them.
    Proton,
    /// Tuta's own sign-in, with an authenticator code where the account
    /// has one.
    Tuta,
    /// The provider's OAuth consent in the browser.
    Browser,
    /// A password made for mail apps, as named by `password_label`.
    Password,
}
impl SignIn {
    /// Whether the sign-in is typed into the form (a password, and for
    /// Proton maybe a two-factor code), rather than done in the browser.
    pub fn typed(self) -> bool {
        matches!(self, Self::Password | Self::Proton | Self::Tuta)
    }
    /// Whether the sign-in goes in steps after the password (a second
    /// factor), which the backend keeps between them (`display/proton_login.rs`).
    pub fn stepped(self) -> bool {
        matches!(self, Self::Proton | Self::Tuta)
    }
}
impl Service {
    /// The services offered when adding an account, in order.
    pub const PICKER: &'static [Self] = &[
        #[cfg(feature = "pinal")]
        Self::Pinal,
        Self::Gmail,
        Self::Outlook,
        Self::ICloud,
        Self::Fastmail,
        Self::Zoho,
        // Its Bridge sign-in is a tab of its own.
        Self::Proton,
        Self::Tuta,
        Self::Exchange,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Pinal => "Pinal Mail",
            Self::Gmail => "Gmail",
            Self::Outlook => "Outlook",
            Self::ICloud => "iCloud Mail",
            Self::Fastmail => "Fastmail",
            Self::Zoho => "Zoho Mail",
            Self::ProtonBridge => "Proton Mail Bridge",
            Self::Proton => "Proton Mail",
            Self::Tuta => "Tuta Mail",
            Self::Exchange => "Exchange Server",
            Self::Other => t!("manage-model-other"),
        }
    }
    pub fn provider(self) -> Provider {
        match self {
            Self::Gmail => Provider::Gmail,
            Self::Outlook => Provider::Outlook,
            Self::Proton => Provider::Proton,
            Self::Tuta => Provider::Tuta,
            // Fastmail made JMAP, and offers it to mail apps.
            Self::Fastmail => Provider::Jmap,
            Self::Exchange => Provider::Ews,
            _ => Provider::Imap,
        }
    }
    pub fn sign_in(self) -> SignIn {
        match self {
            Self::Pinal => SignIn::Pinal,
            Self::Proton => SignIn::Proton,
            Self::Tuta => SignIn::Tuta,
            Self::Gmail | Self::Outlook if crate::sync::oauth::configured(self.provider()) => {
                SignIn::Browser
            }
            Self::Fastmail if !crate::sync::oauth::fastmail().id.is_empty() => SignIn::Browser,
            _ => SignIn::Password,
        }
    }
    /// What can be typed instead of signing in with the browser, named as
    /// the service names it: Fastmail's API token (JMAP Bearer), Google's
    /// app password (IMAP and SMTP). `None` where the browser is the only
    /// way in: Pinal, and Microsoft, which is retiring app passwords for
    /// most accounts and whose work accounts usually refuse them.
    pub fn token_instead(self) -> Option<&'static str> {
        self.token_offer(self.sign_in() == SignIn::Browser)
    }
    /// `token_instead`, given whether this build signs in to the service
    /// with the browser.
    fn token_offer(self, browser: bool) -> Option<&'static str> {
        if !browser {
            return None;
        }
        match self {
            Self::Fastmail => Some(t!("manage-model-api-token")),
            Self::Gmail => Some(t!("manage-model-app-password")),
            _ => None,
        }
    }
    pub fn password_label(self) -> &'static str {
        match self {
            Self::Gmail | Self::Outlook | Self::Zoho => t!("manage-model-app-password-2"),
            Self::Fastmail => t!("manage-model-api-token"),
            Self::ICloud => t!("manage-model-app-specific-password"),
            Self::ProtonBridge => t!("manage-model-bridge-password"),
            Self::Proton => t!("manage-model-proton-password"),
            Self::Tuta => t!("manage-model-tuta-password"),
            _ => t!("manage-model-password"),
        }
    }
    /// Why this build can't offer browser sign-in for a service that
    /// usually has it: the app was compiled without that provider's OAuth
    /// registration, so an app password is the only way in.
    pub fn browser_unavailable(self) -> Option<&'static str> {
        if crate::sync::oauth::configured(self.provider()) {
            return None;
        }
        match self {
            Self::Gmail => Some(t!("manage-model-this-copy-of-picacho-was-built")),
            Self::Outlook => Some(t!("manage-model-this-copy-of-picacho-was-built-2")),
            _ => None,
        }
    }
    /// Where the password comes from, with a page that makes one.
    pub fn password_help(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Gmail => Some((
                t!("manage-model-turn-on-2-step-verification-in"),
                "https://myaccount.google.com/apppasswords",
            )),
            Self::ICloud => Some((
                t!("manage-model-icloud-needs-an-app-specific-password"),
                "https://account.apple.com/account/manage",
            )),
            Self::Fastmail => Some((
                t!("manage-model-picacho-talks-to-fastmail-over-jmap"),
                "https://app.fastmail.com/settings/security/tokens",
            )),
            Self::Zoho => Some((
                t!("manage-model-turn-on-imap-in-zoho-mail"),
                "https://accounts.zoho.com/home#security/app_password",
            )),
            Self::ProtonBridge => Some((
                t!("manage-model-open-proton-mail-bridge-choose-your"),
                "https://proton.me/support/apple-mail-certificate",
            )),
            Self::Proton => Some((
                t!("manage-model-picacho-signs-in-to-proton-directly"),
                "https://account.proton.me/",
            )),
            Self::Tuta => Some((
                t!("manage-model-picacho-signs-in-to-tuta"),
                "https://app.tuta.com/",
            )),
            Self::Outlook => Some((
                t!("manage-model-turn-on-two-step-verification-in"),
                "https://account.live.com/proofs/AppPassword",
            )),
            Self::Exchange => None,
            _ => None,
        }
    }
    /// Fixed server settings. `None` means look them up from the address.
    pub fn account(self, email: &str) -> Option<Account> {
        let mut a = Account::new(self.provider());
        a.service = self;
        a.email = email.into();
        let (host, port, smtp, smtp_port) = match self {
            Self::Gmail | Self::Outlook => return Some(a),
            Self::Pinal => ("mail.sonoran.exchange", 993, "mail.sonoran.exchange", 465),
            Self::ICloud => ("imap.mail.me.com", 993, "smtp.mail.me.com", 587),
            Self::Fastmail => (
                crate::sync::oauth::FASTMAIL_JMAP,
                443,
                crate::sync::oauth::FASTMAIL_JMAP,
                443,
            ),
            Self::Zoho => {
                // Zoho keeps each region's mail on its own servers.
                let domain = crate::sync::discover::domain(email).unwrap_or_default();
                let region = ["eu", "in", "com.au", "jp", "ca", "sa", "com.cn"]
                    .into_iter()
                    .find(|r| domain == format!("zoho.{r}") || domain == format!("zohomail.{r}"))
                    .unwrap_or("com");
                a.incoming_host = format!("imap.zoho.{region}");
                a.smtp_host = format!("smtp.zoho.{region}");
                a.smtp_port = 465;
                return Some(a);
            }
            Self::ProtonBridge => {
                a.incoming_starttls = true;
                ("127.0.0.1", 1143, "127.0.0.1", 1025)
            }
            // No mail servers: everything goes through Proton's API.
            Self::Proton => ("mail-api.proton.me", 443, "mail-api.proton.me", 443),
            // Nor for Tuta: its API, wherever the build points it.
            Self::Tuta => {
                a.incoming_host = crate::sync::tuta::api_host();
                a.smtp_host = a.incoming_host.clone();
                a.incoming_port = 443;
                a.smtp_port = 443;
                return Some(a);
            }
            // Found by Autodiscover when it signs in; `mail.` the domain
            // until then.
            Self::Exchange => {
                a.incoming_host = crate::sync::discover::domain(email)
                    .map(|domain| format!("mail.{domain}"))
                    .unwrap_or_default();
                a.smtp_host = a.incoming_host.clone();
                a.incoming_port = 443;
                a.smtp_port = 443;
                return Some(a);
            }
            Self::Other => return None,
        };
        a.incoming_host = host.into();
        a.incoming_port = port;
        a.smtp_host = smtp.into();
        a.smtp_port = smtp_port;
        Some(a)
    }
}
/// Per-mailbox sync preferences, edited in Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncSettings {
    /// Only mail received in the last this many days is synced; 0 syncs all.
    pub days: u32,
    /// Minutes between checks for new mail; 0 checks only on request.
    pub refresh_minutes: u32,
    pub notify: bool,
    /// Message contents from the last this many days download in the
    /// background; 0 downloads all of them, `OFFLINE_WHEN_OPENED` none.
    /// Anything else downloads when it is opened.
    #[serde(default = "default_offline_days")]
    pub offline_days: u32,
    /// Attachments download ahead of time too, with the rest of the
    /// messages in the offline range. Off by default: the background
    /// downloads only the text, and a message's attachments download when
    /// it is opened (`Prefetch`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub offline_attachments: bool,
    /// What was downloaded of mail older than the offline range is let go
    /// again, freeing its space (its text kept; see `offline_policy`).
    /// Folders with a policy of their own say for themselves.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub offline_trim: bool,
    /// Proton Direct: seconds between asking Proton for changes (new mail,
    /// moves, notices); 0 doesn't ask, leaving new mail to the regular
    /// check (`refresh_minutes`).
    #[serde(default = "default_proton_events_seconds")]
    pub proton_events_seconds: u32,
    /// Proton Direct: receive Proton's push notifications as its Android
    /// app does (`sync::proton_push`), where this copy has a Firebase
    /// project for them. Needs `notify`; with both on, pushes announce new
    /// mail instead of the regular checks (`Account::pushes_new_mail`). Off
    /// unless turned on.
    #[serde(default)]
    pub proton_push: bool,
    /// Proton Direct: where Proton can't be reached directly, its requests
    /// take Proton's relays (found by DNS-over-HTTPS), as Proton's apps do
    /// (`sync::proton::routing`). Only where the account's connections go
    /// straight to Proton, never around a proxy or Tor. On by default.
    #[serde(default = "default_alt_routing")]
    pub proton_alt_routing: bool,
    /// IMAP and JMAP: only the folders subscribed to on the server are
    /// shown (as other mail apps show them), unless none of them is. IMAP
    /// lists only those; JMAP marks each folder (`RemoteFolder::subscribed`)
    /// and the sidebar and folder pickers leave the others out.
    #[serde(default)]
    pub subscribed_only: bool,
    /// POP3: delete a message from the server this many days after it was
    /// downloaded here (0: at the next check after downloading). None keeps
    /// everything on the server, the default. Only messages whose whole
    /// source is saved on this computer are ever deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop_delete_after_days: Option<u32>,
    /// POP3: deleting a message for good here also deletes it from the
    /// server. Off by default.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pop_delete_with_local: bool,
}
/// `SyncSettings::offline_days`: download message contents only when opened.
pub const OFFLINE_WHEN_OPENED: u32 = u32::MAX;
/// The longest identity an account acts as (`Account::act_as`): SASL
/// names are short, and it goes into each sign-in's first message.
pub const MAX_ACT_AS: usize = 255;
fn default_offline_days() -> u32 {
    30
}
/// About as often as Proton's own apps ask.
fn default_proton_events_seconds() -> u32 {
    30
}
fn default_alt_routing() -> bool {
    true
}
impl SyncSettings {
    /// The oldest date whose contents download in the background, if any do.
    pub fn offline_since(&self, now: i64) -> Option<i64> {
        match self.offline_days {
            OFFLINE_WHEN_OPENED => None,
            0 => Some(i64::MIN),
            days => Some(now - i64::from(days) * 86_400),
        }
    }
}
impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            days: 0,
            refresh_minutes: 5,
            notify: true,
            offline_days: default_offline_days(),
            offline_attachments: false,
            offline_trim: false,
            proton_events_seconds: default_proton_events_seconds(),
            proton_push: false,
            proton_alt_routing: true,
            subscribed_only: false,
            pop_delete_after_days: None,
            pop_delete_with_local: false,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub name: String,
    /// A name the person chose, shown instead of `name` in the sidebar and Settings.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub nickname: String,
    pub provider: Provider,
    pub incoming_host: String,
    pub incoming_port: u16,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub oauth: bool,
    pub client_id: String,
    pub client_secret: String,
    #[serde(default)]
    pub service: Service,
    /// Upgrade a plain incoming connection with STARTTLS (IMAP, RFC 3501
    /// §6.2.1) or STLS (POP3, RFC 2595) instead of connecting with TLS:
    /// servers that only offer port 143 or 110, and Proton Mail Bridge on
    /// this computer. The upgrade is required; nothing is sent in the clear.
    #[serde(default)]
    pub incoming_starttls: bool,
    /// How the outgoing server is secured: TLS from the first byte (true)
    /// or a plain connection upgraded with STARTTLS (false). Unset: TLS on
    /// port 465, STARTTLS elsewhere (`smtp_implicit_tls`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smtp_tls: Option<bool>,
    #[serde(default)]
    pub sync: SyncSettings,
    /// The name the servers know this sign-in by, when it isn't the email
    /// address (some hosts use a plain user name). Empty: the address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub username: String,
    /// An IMAP or POP3 account: the identity to act as once signed in, where it
    /// isn't the sign-in's own (a shared or delegated mailbox the sign-in
    /// may use): SASL's authorization identity (RFC 4422 §2), sent to the
    /// incoming, outgoing and filter servers. Only ways of signing in that
    /// can carry it are used (`sasl::Mechanism::carries_authzid`). Empty:
    /// the sign-in's own.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub act_as: String,
    /// Where replies go unless a message names somewhere else; empty for
    /// the sending address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reply_to: String,
    /// Addresses put in Cc of each message written from the account's own
    /// address (comma-separated, as a recipient field); see
    /// `manage::auto_copies`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub auto_cc: String,
    /// Addresses put in Bcc of each message written from its own address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub auto_bcc: String,
    /// Ask recipients' mail apps to confirm when a message is read
    /// (Disposition-Notification-To, RFC 8098).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub read_receipts: bool,
    /// Ask the receiving servers to report delivery (SMTP DSN, RFC 3461),
    /// where the sending server supports it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub delivery_receipts: bool,
    /// With `delivery_receipts`: what reports are asked for and how much
    /// of the message a failure report returns (RFC 3461 NOTIFY and RET).
    #[serde(default, skip_serializing_if = "DsnOptions::is_default")]
    pub dsn: DsnOptions,
    /// Only send where every server on the way must use TLS (REQUIRETLS,
    /// RFC 8689): the outgoing server has to offer it, and mail that can't
    /// go encrypted the whole way bounces rather than going in the clear.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub require_tls: bool,
    /// Give up on delivering a message after this many hours rather than
    /// the servers' usual days (SMTP DELIVERBY, RFC 2852, with return); 0:
    /// as long as the servers try. Only where the outgoing server has it.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub deliver_within_hours: u32,
    /// With `deliver_within_hours`: a message not delivered in time is
    /// delivered anyway and you're told (DELIVERBY's N mode, RFC 2852 §4),
    /// rather than coming back to you (R mode).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deliver_late_notify: bool,
    /// With `deliver_within_hours`: each server on the way reports
    /// relaying it (DELIVERBY's trace, RFC 2852 §4, `T`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deliver_by_trace: bool,
    /// Other addresses this mailbox sends as, each optionally through its
    /// own outgoing server.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub identities: Vec<Identity>,
    /// JMAP: the mail account this one reads, when it isn't the sign-in's
    /// own (one shared with it); its id at the server.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub jmap_account: String,
    /// Signs in with another account's credentials (by its id): a JMAP
    /// account shared with that one's sign-in.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub credentials_of: String,
    /// Scheduled messages are handed to the server, which sends them at
    /// their time even with Picacho closed (SMTP FUTURERELEASE, JMAP
    /// HOLDUNTIL), where it can.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub server_send_later: bool,
    /// Tuta: mail to recipients without Tuta keys goes password-protected
    /// with the passwords kept with their contacts at Tuta, where every
    /// such recipient has one and the message has no password of its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tuta_contact_passwords: bool,
    /// The sending address new messages start from, when it isn't the
    /// account's own: one of `identities`. Tuta: its apps' default sender.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub default_sender: String,
    /// Messages from this account start as plain text, whatever
    /// Settings → Composing says. Tuta: its "plain text only" setting.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plain_text_only: bool,
    /// Signs in to the incoming, outgoing and filter servers with Kerberos
    /// (SASL GSSAPI, RFC 4752) using the ticket this computer already has,
    /// instead of a password. For IMAP and POP3 accounts at organizations
    /// whose servers use Kerberos. Off by default; never chosen on its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kerberos: bool,
    /// Presents a TLS client certificate to the account's servers
    /// (`sync::client_tls`): an IMAP or POP3 account's incoming, outgoing
    /// and filter servers, signing in with it (SASL EXTERNAL) where they
    /// offer that; a JMAP or Exchange account's server; and the CalDAV and
    /// CardDAV servers signing in as the account. Who the certificate
    /// names, its key being in the keychain. Empty: none
    /// (`takes_client_certificate` says which accounts can).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub client_certificate: String,
    /// An organization's own single sign-on (OpenID Connect / OAuth 2.0)
    /// for an IMAP or POP3 account: the identity provider (Keycloak, Okta,
    /// Entra ID, ADFS, Authentik…) that issues tokens the mail servers take
    /// with OAUTHBEARER or XOAUTH2. The provider may itself sign people in
    /// with SAML; Picacho only sees its browser pages. With `oauth` on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sso: Option<Sso>,
    /// Gmail and Outlook: the mailbox is reached through the provider's
    /// own API (the Gmail API, Microsoft Graph) instead of IMAP and SMTP.
    /// For Microsoft 365 organizations that turn IMAP off, and for what
    /// only the API offers: Exchange calendars and contacts, the
    /// organization's address book, and the server's own filters. Needs
    /// browser sign-in.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub api: bool,
    /// Exchange Web Services: the server's EWS address
    /// (`https://mail.example.com/EWS/Exchange.asmx`), as Autodiscover
    /// found it or as entered; empty: `/EWS/Exchange.asmx` at
    /// `incoming_host`. ActiveSync's address
    /// (`https://mail.example.com/Microsoft-Server-ActiveSync`) where the
    /// server has no EWS (`Account::activesync`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ews_url: String,
    /// Exchange: sign in with Basic (the name and password themselves,
    /// over TLS) instead of NTLM. Only where the server offers nothing
    /// else, and only as the person chose; never a silent fallback.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ews_basic: bool,
    /// Pinal Mail: the mailbox is zero-access (Private or Open mode at
    /// Pinal Accounts) and this device was granted its keys, which are in
    /// the keychain (`Secret::za_keys`). Mail, calendars and contacts are
    /// then read and written as ciphertext over Pinal Mail's REST API,
    /// opened here (`manage::zero_access`). None: IMAP and SMTP as usual.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_access: Option<ZeroAccess>,
}
/// A zero-access Pinal Mail account's state, as the last key grant and the
/// server said. Nothing here is secret.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZeroAccess {
    /// The mode Mail is in at Pinal Accounts, as the last grant said
    /// (switched only there, in the Privacy tab).
    pub mode: crate::sync::za::grant::Mode,
    /// The mail service key's current version: what Picacho seals to.
    pub version: u64,
    /// The account's number at the mail server, which sealed content keys
    /// are bound to (`item:z/<number>/<blob>`); 0 until the server said.
    #[serde(default)]
    pub server_account: i64,
    /// Open mode only: the mailbox is read over IMAP and SMTP with an app
    /// password (in the keychain as the password) instead of the REST API.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub app_password: bool,
    /// Key versions older than `version` whose messages are all resealed
    /// to it, and retired at Pinal Accounts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired: Vec<u64>,
}
/// Where an account's single sign-on happens and how Picacho is known there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sso {
    /// The identity provider's issuer (`https://login.example.com/realms/mail`):
    /// its endpoints come from the issuer's metadata.
    pub issuer: String,
    /// What to ask for; empty: `openid email offline_access`, plus what the
    /// mail domain's configuration names.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub scope: String,
}
/// An address a mailbox sends as besides its own (a sending identity): the
/// name and address recipients see, where replies go, and the outgoing
/// server, when it isn't the mailbox's. Its password is in the keychain
/// under `secret_id`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    pub id: String,
    pub email: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reply_to: String,
    /// Addresses put in Cc of each message written as it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub auto_cc: String,
    /// Addresses put in Bcc of each message written as it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub auto_bcc: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smtp: Option<OutgoingServer>,
    /// Whose address it is: yours (an alias of your mailbox), or a shared
    /// or someone else's mailbox you were given Send As or Send on Behalf
    /// for (Exchange, Microsoft 365, or any server that grants it).
    #[serde(default, skip_serializing_if = "Delegation::is_own")]
    pub delegation: Delegation,
    /// A shared or another's mailbox: the copy of what is sent as it is
    /// kept in that mailbox's Sent Items rather than yours, where the
    /// account can (`delegation::can_copy_to_mailbox`: Microsoft Graph and
    /// Exchange Web Services).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copy_to_mailbox: bool,
}
/// How a sending address that isn't the mailbox's own is sent as
/// (`Identity::delegation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Delegation {
    /// One of your own addresses: From names it, and nothing else.
    #[default]
    Own,
    /// A shared mailbox (or another's) with Send As permission: From names
    /// it alone, as if it sent the message itself.
    SendAs,
    /// Another's mailbox with Send on Behalf permission: From names it and
    /// Sender names you (RFC 5322 §3.6.2), so recipients see "you on
    /// behalf of it"; bounces and your signature are yours.
    OnBehalf,
}
impl Delegation {
    pub fn is_own(&self) -> bool {
        *self == Delegation::Own
    }
}
/// An outgoing (SMTP) server and the name to sign in to it with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutgoingServer {
    pub host: String,
    pub port: u16,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub username: String,
    /// TLS from the first byte (true) or STARTTLS (false); unset, by port
    /// as `Account::smtp_tls`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls: Option<bool>,
}
/// Whether an outgoing server on `port` takes TLS from its first byte:
/// `setting` when chosen, else by the port (465 is submission over TLS,
/// RFC 8314; the others start plain and upgrade with STARTTLS).
pub fn smtp_implicit_tls(setting: Option<bool>, port: u16) -> bool {
    setting.unwrap_or(port == 465)
}
impl Identity {
    /// Whether it is a shared or another's mailbox (`delegation`).
    pub fn delegated(&self) -> bool {
        !self.delegation.is_own()
    }
    /// Where its outgoing server's password is kept in the keychain.
    pub fn secret_id(&self) -> String {
        format!("identity:{}", self.id)
    }
    /// The name to sign in to its own outgoing server with.
    pub fn login(&self) -> &str {
        match &self.smtp {
            Some(s) if !s.username.trim().is_empty() => s.username.trim(),
            _ => &self.email,
        }
    }
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.email.trim().parse::<lettre::Address>().is_ok(),
            t!("manage-model-enter-a-valid-email-address")
        );
        anyhow::ensure!(
            !self.name.contains(['\r', '\n']),
            t!("manage-model-enter-a-name-without-line-breaks")
        );
        crate::sync::smtp::recipients(&self.reply_to)
            .map_err(|_| anyhow::anyhow!(t!("manage-model-enter-a-valid-reply-to-address")))?;
        crate::manage::auto_copies::validate(&self.auto_cc)
            .map_err(|_| anyhow::anyhow!(t!("manage-model-enter-valid-automatic-cc-addresses")))?;
        crate::manage::auto_copies::validate(&self.auto_bcc)
            .map_err(|_| anyhow::anyhow!(t!("manage-model-enter-valid-automatic-bcc-addresses")))?;
        if let Some(s) = &self.smtp {
            anyhow::ensure!(
                !s.host.is_empty() && !s.host.contains(['\r', '\n', ' ', '/', ':']),
                t!("manage-model-enter-a-valid-outgoing-server-hostname")
            );
            anyhow::ensure!(s.port > 0, t!("manage-model-ports-must-be-between-1-and"));
            anyhow::ensure!(
                !s.username.contains(['\r', '\n']),
                t!("manage-model-enter-a-sign-in-name-without")
            );
        }
        Ok(())
    }
}
impl Account {
    /// Whether Proton's pushes announce this account's new mail
    /// (`SyncSettings::proton_push`, which needs `notify`), in place of the
    /// announcements from checking for mail.
    pub fn pushes_new_mail(&self) -> bool {
        self.provider == Provider::Proton
            && self.sync.notify
            && self.sync.proton_push
            && crate::sync::proton_push::available()
    }
    /// One of the addresses it sends as, by id.
    pub fn identity(&self, id: &str) -> Option<&Identity> {
        self.identities.iter().find(|i| i.id == id)
    }
    /// The identity to act as once signed in (`act_as`), or "" for the
    /// sign-in's own. IMAP and POP3 accounts only.
    pub fn authzid(&self) -> &str {
        if matches!(self.provider, Provider::Imap | Provider::Pop3) {
            self.act_as.trim()
        } else {
            ""
        }
    }
    /// The name to sign in to the mail servers with.
    pub fn login(&self) -> &str {
        if self.username.trim().is_empty() {
            &self.email
        } else {
            self.username.trim()
        }
    }
    pub fn new(provider: Provider) -> Self {
        let (host, smtp) = match provider {
            Provider::Gmail => ("imap.gmail.com", "smtp.gmail.com"),
            Provider::Outlook => ("outlook.office365.com", "smtp.office365.com"),
            Provider::Proton => ("mail-api.proton.me", "mail-api.proton.me"),
            _ => ("", ""),
        };
        let tuta_host = (provider == Provider::Tuta).then(crate::sync::tuta::api_host);
        let (host, smtp) = match &tuta_host {
            Some(h) => (h.as_str(), h.as_str()),
            None => (host, smtp),
        };
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            email: String::new(),
            name: String::new(),
            nickname: String::new(),
            provider,
            incoming_host: host.into(),
            incoming_port: match provider {
                Provider::Pop3 => 995,
                Provider::Proton | Provider::Jmap | Provider::Ews | Provider::Tuta => 443,
                _ => 993,
            },
            smtp_host: smtp.into(),
            smtp_port: if provider.api_sending() { 443 } else { 587 },
            oauth: provider == Provider::Outlook,
            client_id: String::new(),
            client_secret: String::new(),
            service: match provider {
                Provider::Gmail => Service::Gmail,
                Provider::Outlook => Service::Outlook,
                Provider::Proton => Service::Proton,
                Provider::Tuta => Service::Tuta,
                _ => Service::Other,
            },
            incoming_starttls: false,
            smtp_tls: None,
            sync: SyncSettings::default(),
            username: String::new(),
            act_as: String::new(),
            reply_to: String::new(),
            auto_cc: String::new(),
            auto_bcc: String::new(),
            read_receipts: false,
            delivery_receipts: false,
            dsn: DsnOptions::default(),
            require_tls: false,
            deliver_within_hours: 0,
            deliver_late_notify: false,
            deliver_by_trace: false,
            identities: Vec::new(),
            jmap_account: String::new(),
            credentials_of: String::new(),
            server_send_later: false,
            tuta_contact_passwords: false,
            default_sender: String::new(),
            plain_text_only: false,
            kerberos: false,
            client_certificate: String::new(),
            sso: None,
            api: false,
            ews_url: String::new(),
            ews_basic: false,
            zero_access: None,
        }
    }
    /// An Exchange account's server as typed: its whole EWS address
    /// (`https://…/EWS/Exchange.asmx`), or a server name.
    pub fn set_ews_server(&mut self, typed: &str) {
        let typed = typed.trim();
        if typed.starts_with("https://") || typed.starts_with("http://") {
            self.ews_url = typed.to_owned();
            if let Ok(url) = url::Url::parse(typed) {
                self.incoming_host = url.host_str().unwrap_or_default().to_owned();
                self.incoming_port = url.port_or_known_default().unwrap_or(443);
            }
        } else if !typed.is_empty() {
            self.incoming_host = typed.trim_end_matches('/').to_owned();
            self.ews_url.clear();
        }
        self.smtp_host = self.incoming_host.clone();
        self.smtp_port = self.incoming_port;
    }
    /// What an organization's sign-in is asked for beyond who you are: the
    /// scopes the account names, or, for Exchange Server signed in through
    /// Microsoft Entra (hybrid modern authentication), EWS on its server.
    pub fn sso_scope(&self) -> String {
        let Some(sso) = &self.sso else {
            return String::new();
        };
        if !sso.scope.trim().is_empty() || !self.ews() {
            return sso.scope.trim().to_owned();
        }
        let host = url::Url::parse(&self.ews_endpoint())
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_default();
        if self.activesync() {
            format!("https://{host}/EAS.AccessAsUser.All")
        } else {
            format!("https://{host}/EWS.AccessAsUser.All")
        }
    }
    /// Exchange Web Services: where its requests go.
    pub fn ews_endpoint(&self) -> String {
        if !self.ews_url.trim().is_empty() {
            return self.ews_url.trim().to_owned();
        }
        let scheme = if cfg!(test) && self.incoming_host == "127.0.0.1" {
            "http"
        } else {
            "https"
        };
        match self.incoming_port {
            443 | 0 => format!("{scheme}://{}/EWS/Exchange.asmx", self.incoming_host),
            port => format!("{scheme}://{}:{port}/EWS/Exchange.asmx", self.incoming_host),
        }
    }
    /// Whether it is a zero-access Pinal Mail account read through Pinal
    /// Mail's REST API, its mail opened here (`manage::zero_access`).
    pub fn zero_access(&self) -> bool {
        self.service == Service::Pinal && self.zero_access.as_ref().is_some_and(|z| !z.app_password)
    }
    /// Whether it reads and sends through the Gmail API.
    pub fn gmail_api(&self) -> bool {
        self.api && self.provider == Provider::Gmail && self.sso.is_none()
    }
    /// Whether it reads and sends through Microsoft Graph.
    pub fn graph(&self) -> bool {
        self.api && self.provider == Provider::Outlook && self.sso.is_none()
    }
    /// Whether it is an Exchange Server account (Exchange Web Services, or
    /// ActiveSync where the server has no EWS).
    pub fn ews(&self) -> bool {
        self.provider == Provider::Ews
    }
    /// Whether it is an Exchange account reached through Exchange
    /// ActiveSync: its server's address (`ews_url`) is ActiveSync's.
    pub fn activesync(&self) -> bool {
        self.ews() && crate::sync::ews::activesync::is_url(&self.ews_url)
    }
    /// Whether it is a Tuta account, read and sent through Tuta's API.
    pub fn tuta(&self) -> bool {
        self.provider == Provider::Tuta
    }
    /// Whether it can present a TLS client certificate to its servers
    /// (`sync::client_tls`): IMAP, POP3, JMAP and Exchange Server accounts,
    /// whose servers an organization runs; not those signing in to a
    /// provider's own API (Gmail, Outlook, Proton, Pinal's zero-access).
    pub fn takes_client_certificate(&self) -> bool {
        matches!(
            self.provider,
            Provider::Imap | Provider::Pop3 | Provider::Jmap | Provider::Ews
        ) && !self.zero_access()
    }
    /// Whether it uses its provider's own API (`api`).
    pub fn native_api(&self) -> bool {
        self.gmail_api() || self.graph()
    }
    /// Whether its mail comes over IMAP (`Provider::imap`, unless it uses
    /// its provider's API).
    pub fn imap(&self) -> bool {
        self.provider.imap() && !self.native_api() && !self.zero_access()
    }
    /// Whether it sends through an API rather than SMTP.
    pub fn api_sending(&self) -> bool {
        self.provider.api_sending() || self.native_api() || self.zero_access()
    }
    /// The name shown for the account: its nickname, if it has one.
    pub fn label(&self) -> &str {
        if self.nickname.is_empty() {
            &self.name
        } else {
            &self.nickname
        }
    }
    /// How the account appears in Settings, e.g. "iCloud Mail · IMAP".
    pub fn service_label(&self) -> &'static str {
        match self.service {
            Service::Other => self.provider.label(),
            s => s.label(),
        }
    }
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.email.parse::<lettre::Address>().is_ok(),
            t!("manage-model-enter-a-valid-email-address")
        );
        // JMAP and Exchange send through the server they read from.
        let smtp =
            (!matches!(self.provider, Provider::Jmap | Provider::Ews)).then_some(&self.smtp_host);
        for host in std::iter::once(&self.incoming_host).chain(smtp) {
            anyhow::ensure!(
                !host.is_empty() && !host.contains(['\r', '\n', ' ', '/', ':']),
                t!("manage-model-enter-valid-incoming-and-smtp-server")
            );
        }
        anyhow::ensure!(
            self.incoming_port > 0 && self.smtp_port > 0,
            t!("manage-model-ports-must-be-between-1-and")
        );
        // A JMAP server or an organization's sign-in may register Picacho
        // as it signs in.
        anyhow::ensure!(
            !self.oauth
                || !self.client_id.is_empty()
                || self.provider == Provider::Jmap
                || self.sso.is_some(),
            t!(
                "manage-model-browser-sign-in-isnt-set-up",
                label = self.provider.label()
            )
        );
        anyhow::ensure!(
            !self.oauth
                || matches!(
                    self.provider,
                    Provider::Gmail | Provider::Outlook | Provider::Jmap
                )
                || self.service == Service::Pinal
                || (self.sso.is_some()
                    && matches!(
                        self.provider,
                        Provider::Imap | Provider::Pop3 | Provider::Ews
                    )),
            t!("manage-model-oauth-is-available-for-pinal-mail")
        );
        anyhow::ensure!(
            !self.api
                || (matches!(self.provider, Provider::Gmail | Provider::Outlook)
                    && self.oauth
                    && self.sso.is_none()),
            t!("manage-model-the-gmail-api-and-microsoft-graph")
        );
        if let Some(sso) = &self.sso {
            anyhow::ensure!(
                self.oauth,
                t!("manage-model-single-sign-on-needs-browser-sign")
            );
            anyhow::ensure!(
                matches!(
                    self.provider,
                    Provider::Imap | Provider::Pop3 | Provider::Ews
                ),
                t!("manage-model-single-sign-on-is-for-imap")
            );
            // Exchange's token is for its own server, which has to be known
            // before signing in (Autodiscover needs the sign-in).
            anyhow::ensure!(
                !self.ews()
                    || !self.incoming_host.trim().is_empty()
                    || !self.ews_url.trim().is_empty()
                    || !sso.scope.trim().is_empty(),
                t!("manage-model-enter-the-exchange-server-to-sign-in")
            );
            anyhow::ensure!(
                !self.kerberos,
                t!("manage-model-choose-kerberos-or-single-sign-on")
            );
            let issuer = url::Url::parse(sso.issuer.trim()).map_err(|_| {
                anyhow::anyhow!(t!("manage-model-enter-the-sign-in-services-address"))
            })?;
            anyhow::ensure!(
                issuer.scheme() == "https" && issuer.host_str().is_some(),
                t!("manage-model-the-sign-in-services-address-must")
            );
            anyhow::ensure!(
                !sso.scope.chars().any(char::is_control),
                t!("manage-model-the-sign-in-scopes-cant-contain")
            );
        }
        // STARTTLS is an upgrade of IMAP or POP3; other protocols start
        // with TLS (JMAP is HTTPS).
        anyhow::ensure!(
            !self.incoming_starttls
                || !matches!(
                    self.provider,
                    Provider::Proton | Provider::Jmap | Provider::Ews | Provider::Tuta
                ),
            t!("manage-model-starttls-is-only-used-for-imap")
        );
        anyhow::ensure!(
            !self.username.chars().any(char::is_control),
            t!("manage-model-the-sign-in-name-cant-contain")
        );
        anyhow::ensure!(
            !self.act_as.chars().any(char::is_control) && self.act_as.len() <= MAX_ACT_AS,
            t!("manage-model-the-act-as-name-cant-contain")
        );
        anyhow::ensure!(
            self.ews_url.is_empty()
                || url::Url::parse(self.ews_url.trim())
                    .is_ok_and(|u| u.scheme() == "https" || cfg!(test)),
            t!("manage-model-the-exchange-address-must-start-with")
        );
        anyhow::ensure!(
            !self.kerberos
                || (matches!(
                    self.provider,
                    Provider::Imap | Provider::Pop3 | Provider::Ews
                ) && !self.oauth),
            t!("manage-model-kerberos-sign-in-is-for-imap")
        );
        anyhow::ensure!(
            !self.kerberos || !cfg!(any(target_os = "android", target_os = "ios")),
            t!("manage-model-kerberos-sign-in-isnt-available-on")
        );
        anyhow::ensure!(
            !self.ews_basic || (self.ews() && !self.oauth && !self.kerberos && self.sso.is_none()),
            t!("manage-model-basic-sign-in-is-for-exchange")
        );
        anyhow::ensure!(
            self.reply_to.trim().is_empty()
                || crate::sync::smtp::recipients(&self.reply_to).is_ok_and(|r| !r.is_empty()),
            t!("manage-model-enter-a-valid-reply-to-address")
        );
        anyhow::ensure!(
            crate::manage::auto_copies::validate(&self.auto_cc).is_ok(),
            t!("manage-model-enter-valid-automatic-cc-addresses")
        );
        anyhow::ensure!(
            crate::manage::auto_copies::validate(&self.auto_bcc).is_ok(),
            t!("manage-model-enter-valid-automatic-bcc-addresses")
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Folder {
    #[default]
    Inbox,
    Starred,
    Sent,
    Drafts,
    Archive,
    Junk,
    Trash,
    /// A server folder outside the standard set. `Mail::remote_folder` names it.
    Other,
    /// Every message of the account, whatever folder it is in (drafts
    /// aside). Like Starred, it is assembled from the other mailboxes.
    All,
}
impl Folder {
    pub const ALL: [Self; 8] = [
        Self::Inbox,
        Self::Starred,
        Self::Sent,
        Self::Drafts,
        Self::Archive,
        Self::Junk,
        Self::Trash,
        Self::All,
    ];
    /// Mailboxes assembled from the others rather than kept on a server.
    pub fn is_virtual(self) -> bool {
        matches!(self, Self::Starred | Self::All)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Inbox => t!("manage-model-inbox"),
            Self::Starred => t!("manage-model-starred"),
            Self::Sent => t!("manage-model-sent"),
            Self::Drafts => t!("manage-model-drafts"),
            Self::Archive => t!("manage-model-archive"),
            Self::Junk => t!("manage-model-spam"),
            Self::Trash => t!("manage-model-trash"),
            Self::Other => t!("manage-model-folder"),
            Self::All => t!("manage-model-all-mail"),
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Starred => "starred",
            Self::Sent => "sent",
            Self::Drafts => "drafts",
            Self::Archive => "archive",
            Self::Junk => "junk",
            Self::Trash => "trash",
            Self::Other => "other",
            Self::All => "all",
        }
    }
}

/// A mailbox view: one of the standard folders, or a server folder by name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mailbox {
    Standard(Folder),
    Remote(String),
}
impl Mailbox {
    pub fn key(&self) -> String {
        match self {
            Self::Standard(f) => f.key().into(),
            Self::Remote(name) => format!("remote:{name}"),
        }
    }
    pub fn folder(&self) -> Folder {
        match self {
            Self::Standard(f) => *f,
            Self::Remote(_) => Folder::Other,
        }
    }
}
impl From<Folder> for Mailbox {
    fn from(f: Folder) -> Self {
        Self::Standard(f)
    }
}
impl From<&Mailbox> for Mailbox {
    fn from(m: &Mailbox) -> Self {
        m.clone()
    }
}

/// A server folder that is not one of the standard mailboxes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteFolder {
    pub name: String,
    pub label: String,
    pub depth: usize,
    /// Whether the server allows folders inside this one.
    #[serde(default)]
    pub nestable: bool,
    /// JMAP (RFC 8621 §2: `isSubscribed`): whether it is subscribed to;
    /// `None` where the server keeps no subscriptions this way (IMAP lists
    /// only subscribed folders when asked, rather than marking them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Attachment {
    pub name: String,
    pub size: usize,
    pub mime: String,
    pub part: usize,
    /// Its IMAP section ("1.2"), for messages too large to download whole,
    /// whose parts are fetched one at a time; empty otherwise.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub section: String,
    /// Its transfer encoding, with `section`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub encoding: String,
}
/// One language a multilingual message (RFC 8255) comes in: its part's
/// first Content-Language tag as written, and its Content-Translation-Type
/// (`original`, `human`, `automated`), lowercase, where it says.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageVersion {
    pub tag: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub translation: String,
    /// The one the reader shows.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shown: bool,
}
impl LanguageVersion {
    /// The language-independent part (`zxx`, RFC 8255 §3.3).
    pub fn independent(&self) -> bool {
        self.tag.eq_ignore_ascii_case("zxx")
    }
}
/// A message: what the cache keeps of it, and what lists and the reader show.
///
/// Fields few messages have (copied recipients, a thread's references,
/// labels, attachments, a server thread id, the save date, a receipt
/// address) are kept apart in `extra`, absent when all are empty: a list
/// holds tens of thousands of messages, and inline they made every one
/// half again as large. Read them through their accessors (`cc()`…) and
/// change them with the setters (`set_cc`…), which keep `extra` absent
/// while there is nothing in it. The cache's format is unchanged (see
/// `MailRecord`).
#[derive(Clone, Debug, Default)]
pub struct Mail {
    pub id: String,
    /// Shared: every message of the account names the same one.
    pub account: SharedStr,
    pub folder: Folder,
    /// Shared, as `account`: a folder's messages all name it.
    pub remote_folder: SharedStr,
    pub uid: u32,
    /// The sender's name and address, their address, and the recipients:
    /// shared with every message that has the same (`SharedStr`).
    pub from: SharedStr,
    pub sender: SharedStr,
    pub to: SharedStr,
    /// Where replies go, when the sender asked for somewhere else (alias
    /// services and mailing lists do). Empty in older cache entries.
    pub reply_to: SharedStr,
    pub subject: String,
    pub snippet: String,
    pub date: i64,
    pub unread: bool,
    pub starred: bool,
    pub size: u32,
    pub body: OptText,
    /// Original decoded HTML; absent in header-only and older cache entries.
    pub html: OptText,
    pub message_id: String,
    pub has_attachments: bool,
    /// Gmail's permanent id, shared by the copies under each label; 0 elsewhere.
    pub gmail_id: u64,
    /// The List-Unsubscribe header of mail from a subscription: where to
    /// ask to stop it (mailto: and https: addresses in angle brackets).
    pub list_unsubscribe: SharedStr,
    /// The sender accepts a one-click unsubscribe (RFC 8058).
    pub one_click: bool,
    /// Replied to (\\Answered), here or in another mail app.
    pub answered: bool,
    /// Forwarded ($Forwarded).
    pub forwarded: bool,
    /// A read receipt was sent or declined ($MDNSent).
    pub mdn_sent: bool,
    /// Too large to download whole: its text was read from its parts, and
    /// attachments download one at a time (`Attachment::section`).
    pub partial: bool,
    /// A row the list knows exists on the server but has not listed yet.
    /// Never stored; the list draws it as a placeholder until it loads.
    pub pending: bool,
    /// The parts its HTML shows in place (`cid:` images), found when the
    /// message is read. Never stored: the downloaded source holds them.
    pub inline: std::sync::Arc<InlineParts>,
    /// Visible so that `Mail { .., ..other }` can be written; its fields
    /// are private, set through `Mail`'s setters.
    pub extra: Option<Box<MailExtra>>,
}

/// A message's text or its HTML, where it is held: one word, where an
/// `Option<String>` took three. A list's messages hold neither (only the
/// one open does), so every row of tens of thousands paid for two empty
/// strings' room. Read it as `Option`s are read (`as_deref`, `is_none`…);
/// set it from an `Option<String>` or a `String` (`into`).
// A boxed `String` on purpose: one word where it's absent (as on nearly
// every message in a list), where a `Box<str>` would take two.
#[allow(clippy::box_collection)]
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct OptText(Option<Box<String>>);

impl OptText {
    pub const NONE: Self = Self(None);
    pub fn as_deref(&self) -> Option<&str> {
        self.0.as_deref().map(String::as_str)
    }
    pub fn as_ref(&self) -> Option<&String> {
        self.0.as_deref()
    }
    pub fn as_mut(&mut self) -> Option<&mut String> {
        self.0.as_deref_mut()
    }
    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }
    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }
    pub fn is_some_and(&self, f: impl FnOnce(&String) -> bool) -> bool {
        self.0.as_deref().is_some_and(f)
    }
    pub fn is_none_or(&self, f: impl FnOnce(&String) -> bool) -> bool {
        self.0.as_deref().is_none_or(f)
    }
    pub fn take(&mut self) -> Option<String> {
        self.0.take().map(|b| *b)
    }
    pub fn replace(&mut self, text: String) -> Option<String> {
        self.0.replace(Box::new(text)).map(|b| *b)
    }
    pub fn insert(&mut self, text: String) -> &mut String {
        self.0.insert(Box::new(text))
    }
    pub fn get_or_insert_with(&mut self, make: impl FnOnce() -> String) -> &mut String {
        self.0.get_or_insert_with(|| Box::new(make()))
    }
    pub fn into_option(self) -> Option<String> {
        self.0.map(|b| *b)
    }
    pub fn unwrap(self) -> String {
        *self.0.expect("text")
    }
    pub fn unwrap_or_else(self, make: impl FnOnce() -> String) -> String {
        self.0.map(|b| *b).unwrap_or_else(make)
    }
    pub fn unwrap_or_default(self) -> String {
        self.0.map(|b| *b).unwrap_or_default()
    }
    pub fn map<U>(self, f: impl FnOnce(String) -> U) -> Option<U> {
        self.0.map(|b| f(*b))
    }
    pub fn filter(self, keep: impl FnOnce(&String) -> bool) -> Self {
        Self(self.0.filter(|b| keep(b)))
    }
    pub fn or(self, other: Self) -> Self {
        if self.is_some() { self } else { other }
    }
    pub fn or_else(self, other: impl FnOnce() -> Self) -> Self {
        if self.is_some() { self } else { other() }
    }
    /// `Some(text)` as it is, an `Option` to match on.
    pub fn as_option(&self) -> Option<&String> {
        self.0.as_deref()
    }
}

impl std::fmt::Debug for OptText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_ref().fmt(f)
    }
}

impl From<Option<String>> for OptText {
    fn from(text: Option<String>) -> Self {
        Self(text.map(Box::new))
    }
}
impl From<String> for OptText {
    fn from(text: String) -> Self {
        Self(Some(Box::new(text)))
    }
}
impl From<&str> for OptText {
    fn from(text: &str) -> Self {
        Self(Some(Box::new(text.to_owned())))
    }
}
impl rusqlite::ToSql for OptText {
    fn to_sql(&self, a: rusqlite::types::Assign) -> rusqlite::Result<()> {
        self.as_deref().to_sql(a)
    }
}
impl From<OptText> for Option<String> {
    fn from(text: OptText) -> Self {
        text.into_option()
    }
}
impl From<&OptText> for Option<String> {
    fn from(text: &OptText) -> Self {
        text.as_ref().cloned()
    }
}
impl PartialEq<Option<String>> for OptText {
    fn eq(&self, other: &Option<String>) -> bool {
        self.as_ref() == other.as_ref()
    }
}
impl PartialEq<Option<&str>> for OptText {
    fn eq(&self, other: &Option<&str>) -> bool {
        self.as_deref() == *other
    }
}

/// A message as a list holds it (`Store::summary_rows`): shared, so that a
/// list read again shares the rows that didn't change with the list it
/// replaces (`RowReuse`), rather than holding a second copy of every message
/// while the new list is built, and parsing each again.
///
/// It reads as the `Mail` it holds; changing it (`DerefMut`) copies the
/// message first if anything else shares it, so a change is never seen
/// through another list, and it forgets what it was read from, so a changed
/// row is never taken for the stored one.
#[derive(Clone)]
pub struct MailRow(std::sync::Arc<RowInner>);

#[derive(Clone)]
struct RowInner {
    mail: Mail,
    /// `row_source` of the stored JSON it was read from, unchanged since;
    /// 0 for a row made otherwise, or changed.
    source: u64,
}

/// The hash `MailRow`s remember of the stored JSON they were read from:
/// keyed afresh in each process (a sender can't arrange two messages to
/// hash the same), the same for every list of it.
pub fn row_source(data: &str) -> u64 {
    use std::hash::BuildHasher;
    static KEY: std::sync::LazyLock<std::hash::RandomState> =
        std::sync::LazyLock::new(std::hash::RandomState::new);
    // Never 0, which says "not read from the store".
    KEY.hash_one(data).max(1)
}

impl MailRow {
    pub fn new(mail: Mail) -> Self {
        Self(std::sync::Arc::new(RowInner { mail, source: 0 }))
    }
    /// `mail`, read from stored JSON whose `row_source` is `source`.
    pub fn read(mail: Mail, source: u64) -> Self {
        Self(std::sync::Arc::new(RowInner { mail, source }))
    }
    /// The message, copied only if something else shares it.
    pub fn into_mail(self) -> Mail {
        match std::sync::Arc::try_unwrap(self.0) {
            Ok(inner) => inner.mail,
            Err(shared) => shared.mail.clone(),
        }
    }
    /// A copy of the message, its own (for what outlives the list).
    pub fn to_mail(&self) -> Mail {
        self.0.mail.clone()
    }
    /// Whether `self` and `other` are the same row (not a copy).
    #[cfg(test)]
    pub fn same_row(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0)
    }
    /// What it was read from (`row_source`); 0 if not read, or changed.
    pub fn source(&self) -> u64 {
        self.0.source
    }
}

impl std::ops::Deref for MailRow {
    type Target = Mail;
    fn deref(&self) -> &Mail {
        &self.0.mail
    }
}

impl std::ops::DerefMut for MailRow {
    fn deref_mut(&mut self) -> &mut Mail {
        let inner = std::sync::Arc::make_mut(&mut self.0);
        inner.source = 0;
        &mut inner.mail
    }
}

impl AsRef<Mail> for MailRow {
    fn as_ref(&self) -> &Mail {
        self
    }
}

impl AsMut<Mail> for MailRow {
    fn as_mut(&mut self) -> &mut Mail {
        self
    }
}

impl AsRef<Mail> for Mail {
    fn as_ref(&self) -> &Mail {
        self
    }
}

impl AsMut<Mail> for Mail {
    fn as_mut(&mut self) -> &mut Mail {
        self
    }
}

impl std::borrow::Borrow<Mail> for MailRow {
    fn borrow(&self) -> &Mail {
        self
    }
}

impl From<Mail> for MailRow {
    fn from(mail: Mail) -> Self {
        Self::new(mail)
    }
}

impl From<MailRow> for Mail {
    fn from(row: MailRow) -> Self {
        row.into_mail()
    }
}

impl std::fmt::Debug for MailRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.mail.fmt(f)
    }
}

/// Messages as a list holds them, for what reads a whole list: its
/// `MailRow`s, or `&Mail`s of messages held otherwise.
pub trait Listing: std::ops::Deref<Target = Mail> + Sync {}
impl<T: std::ops::Deref<Target = Mail> + Sync> Listing for T {}

/// `mails` as a list of `Listing`s, for what reads lists.
pub fn refs(mails: &[Mail]) -> Vec<&Mail> {
    mails.iter().collect()
}

/// Rows of `mails`, each its own.
pub fn rows(mails: Vec<Mail>) -> Vec<MailRow> {
    mails.into_iter().map(MailRow::new).collect()
}

/// The rows of a list being replaced, by id, for the list read in its
/// place to take those still as stored rather than reading them again
/// (`Store::summary_rows`).
#[derive(Default)]
pub struct RowReuse {
    rows: std::collections::HashMap<u64, MailRow>,
}

impl RowReuse {
    /// The rows of `rows` read from the store and unchanged since.
    pub fn new<'a>(rows: impl IntoIterator<Item = &'a MailRow>) -> Self {
        Self {
            rows: rows
                .into_iter()
                .filter(|r| r.source() != 0)
                .map(|r| (row_source(&r.id), r.clone()))
                .collect(),
        }
    }
    /// The row with id `id` read from JSON whose `row_source` is `source`,
    /// if there is one.
    pub fn get(&self, id: &str, source: u64) -> Option<MailRow> {
        self.rows
            .get(&row_source(id))
            .filter(|r| r.source() == source && r.id == id)
            .cloned()
    }
}

/// What few messages have; see `Mail`. Most messages have some of it
/// (a reply its References, mail delivered to an alias its Delivered-To),
/// so it is kept compact: text as `SharedStr` (the delivered-to address,
/// list ids, categories and labels the same on many messages, kept once),
/// lists as boxed slices (no room for more kept).
#[derive(Clone, Debug, Default)]
pub struct MailExtra {
    /// Copied recipients; empty in cache entries from before it was kept.
    cc: SharedStr,
    /// Blind-copied recipients, where the copy still names them (the
    /// sender's own: Sent, Drafts); empty elsewhere and in older entries.
    bcc: SharedStr,
    attachments: Box<[Attachment]>,
    /// The thread's earlier message ids (References, or In-Reply-To).
    references: SharedStr,
    /// Its labels: IMAP keywords set on it, or Gmail's labels (`X-GM-LABELS`),
    /// as the server names them.
    labels: Box<[SharedStr]>,
    /// The server's conversation id: Gmail's X-GM-THRID ("gm:…"), OBJECTID's
    /// THREADID ("oid:…") or IMAP THREAD's ("t:…"); empty where unknown.
    thread_id: SharedStr,
    /// When it was put in its mailbox (SAVEDATE), where the server says.
    saved: i64,
    /// Where the sender asked for a read receipt (Disposition-Notification-To).
    receipt_to: SharedStr,
    /// The mailing list it came through (List-Id, RFC 2919), lowercase.
    list_id: SharedStr,
    /// The list's other addresses (RFC 2369: List-Help, -Subscribe,
    /// -Post, -Owner, -Archive), stored only, never opened by themselves.
    list_links: Box<[crate::manage::list_headers::ListLink]>,
    /// Where an archive keeps a copy of this message (Archived-At, RFC
    /// 5064), a web address; stored only, never opened by itself.
    archived_at: SharedStr,
    /// The languages a multilingual message (RFC 8255) comes in, in its
    /// order, the one shown marked.
    languages: Box<[LanguageVersion]>,
    /// The server's id for the message itself (OBJECTID's EMAILID, RFC
    /// 8474 §5.1): the same in every mailbox of the account.
    email_id: SharedStr,
    /// The inbox category the server sorted it into, where it does
    /// (`categories::gmail_category`, `categories::outlook_category`).
    category: SharedStr,
    /// Sent by a machine, as its headers say (Auto-Submitted, X-Autoreply,
    /// X-Autorespond, Precedence: auto_reply): an out-of-office answer, a
    /// report, a notification.
    automatic: bool,
    /// The address it was delivered to (Delivered-To, RFC 9228: the
    /// newest), lowercase: which of the person's addresses it came to,
    /// also when To and Cc don't name it (a Bcc, a list).
    delivered_to: SharedStr,
    /// The server's verdict on its S/MIME signature (RFC 9219
    /// `smimeStatus`: `signed/verified`, `signed/failed`…), where the
    /// server checks them.
    smime_status: SharedStr,
    /// The server's verdict when the message arrived (RFC 9219
    /// `smimeStatusAtDelivery`), then a tab and when it last checked the
    /// signature (`smimeVerifiedAt`, Unix seconds) where it says.
    smime_delivery: SharedStr,
    /// What the receiving server's spam filter wrote in its headers
    /// (SpamAssassin, Rspamd, Microsoft's SCL), where it did.
    spam_report: Option<crate::manage::junk::ServerVerdict>,
    /// How urgent its sender marked it (X-Priority, Importance, Priority;
    /// Exchange's and Graph's importance); normal where it doesn't say.
    priority: Priority,
    /// Pinned to the top of its folder, as its server keeps it: IMAP's
    /// and zero-access mail's `$Pinned` keyword, JMAP's `$pinned`,
    /// Exchange's own pin (Graph and EWS, `manage::pins`). Independent of
    /// the star. Pins kept only on this computer are in the store's
    /// `message_pins`, not here.
    pinned: bool,
    /// Whether end-to-end encrypted mail proved who sent it, where its
    /// provider says (Tuta's `encryptionAuthStatus`).
    encryption_auth: Option<EncryptionAuth>,
    /// Whether the receiving server found its From domain authentic (its
    /// topmost Authentication-Results: DMARC, aligned DKIM, Microsoft's
    /// compauth); `None` where it didn't say.
    sender_auth: Option<bool>,
    /// The RFC 9979 keywords it carries on its server (flag color, muted,
    /// memo…), `manage::keywords`.
    keywords: crate::manage::keywords::Keywords,
    /// When its sender says it loses its validity (Expires, RFC 10080),
    /// Unix seconds; 0 where it doesn't say (`manage::expiry`).
    expires: i64,
    /// It is an emoji reaction to another message (RFC 9078, Gmail's),
    /// `manage::reactions`.
    reaction: Option<Box<crate::manage::reactions::Reaction>>,
    /// Who it says wrote it (Author, RFC 9057), which no one vouches for
    /// (`manage::author`).
    authors: Box<[crate::manage::author::Author]>,
    /// How sensitive its sender says it is (SIO-Label, RFC 7444),
    /// `manage::security_label`.
    security_label: Option<Box<crate::manage::security_label::SecurityLabel>>,
    /// What kind of message its sender says it is (Message-Context, RFC
    /// 3458), `manage::message_context`.
    context: crate::manage::message_context::MessageContext,
}
impl MailExtra {
    fn is_empty(&self) -> bool {
        self.cc.is_empty()
            && self.bcc.is_empty()
            && self.attachments.is_empty()
            && self.references.is_empty()
            && self.labels.is_empty()
            && self.thread_id.is_empty()
            && self.saved == 0
            && self.receipt_to.is_empty()
            && self.list_id.is_empty()
            && self.list_links.is_empty()
            && self.archived_at.is_empty()
            && self.languages.is_empty()
            && self.email_id.is_empty()
            && self.category.is_empty()
            && !self.automatic
            && self.delivered_to.is_empty()
            && self.smime_status.is_empty()
            && self.smime_delivery.is_empty()
            && self.spam_report.is_none()
            && self.priority.is_normal()
            && !self.pinned
            && self.encryption_auth.is_none()
            && self.sender_auth.is_none()
            && self.keywords.is_empty()
            && self.expires == 0
            && self.reaction.is_none()
            && self.authors.is_empty()
            && self.security_label.is_none()
            && self.context.is_none()
    }
}

impl Mail {
    /// Copied recipients.
    pub fn cc(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.cc)
    }
    /// Blind-copied recipients, where the copy names them (see
    /// `MailExtra::bcc`).
    pub fn bcc(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.bcc)
    }
    pub fn attachments(&self) -> &[Attachment] {
        self.extra.as_ref().map_or(&[], |e| &e.attachments)
    }
    /// The thread's earlier message ids (References, or In-Reply-To).
    pub fn references(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.references)
    }
    /// IMAP keywords set on it, or Gmail's labels, as the server names them.
    pub fn labels(&self) -> &[SharedStr] {
        self.extra.as_ref().map_or(&[], |e| &e.labels)
    }
    /// The server's conversation id; empty where unknown.
    pub fn thread_id(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.thread_id)
    }
    /// When it was put in its mailbox (SAVEDATE); 0 where unknown.
    pub fn saved(&self) -> i64 {
        self.extra.as_ref().map_or(0, |e| e.saved)
    }
    /// Where the sender asked for a read receipt.
    pub fn receipt_to(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.receipt_to)
    }
    /// The address it was delivered to (Delivered-To, RFC 9228).
    pub fn delivered_to(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.delivered_to)
    }
    pub fn set_delivered_to(&mut self, address: impl AsRef<str>) {
        let address = address.as_ref().trim().to_lowercase();
        self.change_extra(address.is_empty(), |e| {
            e.delivered_to = address.into();
        });
    }
    /// The server's verdict on its S/MIME signature (RFC 9219).
    pub fn smime_status(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.smime_status)
    }
    pub fn set_smime_status(&mut self, status: impl Into<SharedStr>) {
        let status = status.into();
        self.change_extra(status.is_empty(), |e| e.smime_status = status);
    }
    /// The server's S/MIME verdict when the message arrived, and when it
    /// last checked the signature (RFC 9219 §4.1: `smimeStatusAtDelivery`,
    /// `smimeVerifiedAt`); empty and 0 where it doesn't say.
    pub fn smime_at_delivery(&self) -> (&str, i64) {
        let kept = self.extra.as_ref().map_or("", |e| &e.smime_delivery);
        let (status, at) = kept.split_once('\t').unwrap_or((kept, ""));
        (status, at.parse().unwrap_or(0))
    }
    pub fn set_smime_at_delivery(&mut self, status: &str, verified_at: i64) {
        let status: String = status
            .chars()
            .filter(|c| !c.is_control())
            .take(64)
            .collect();
        let kept: SharedStr = match (status.is_empty(), verified_at > 0) {
            (true, false) => SharedStr::default(),
            (_, true) => format!("{status}\t{verified_at}").into(),
            (false, false) => status.into(),
        };
        self.change_extra(kept.is_empty(), |e| e.smime_delivery = kept);
    }
    /// The receiving server's spam filter's verdict, from its headers.
    pub fn spam_report(&self) -> Option<crate::manage::junk::ServerVerdict> {
        self.extra.as_ref().and_then(|e| e.spam_report)
    }
    pub fn set_spam_report(&mut self, report: Option<crate::manage::junk::ServerVerdict>) {
        let report = report.and_then(crate::manage::junk::ServerVerdict::sanitized);
        self.change_extra(report.is_none(), |e| e.spam_report = report);
    }
    pub fn set_cc(&mut self, cc: impl Into<SharedStr>) {
        let cc = cc.into();
        self.change_extra(cc.is_empty(), |e| e.cc = cc);
    }
    pub fn set_bcc(&mut self, bcc: impl Into<SharedStr>) {
        let bcc = bcc.into();
        self.change_extra(bcc.is_empty(), |e| e.bcc = bcc);
    }
    pub fn set_attachments(&mut self, attachments: Vec<Attachment>) {
        self.change_extra(attachments.is_empty(), |e| {
            e.attachments = attachments.into_boxed_slice();
        });
    }
    pub fn set_references(&mut self, references: impl Into<SharedStr>) {
        let references = references.into();
        self.change_extra(references.is_empty(), |e| e.references = references);
    }
    pub fn set_labels(&mut self, labels: Vec<String>) {
        let labels: Box<[SharedStr]> = labels.into_iter().map(SharedStr::from).collect();
        self.change_extra(labels.is_empty(), |e| e.labels = labels);
    }
    /// `set_labels`, from labels kept shared (another message's).
    pub fn set_shared_labels(&mut self, labels: &[SharedStr]) {
        self.change_extra(labels.is_empty(), |e| e.labels = labels.into());
    }
    /// Its labels as a person set them, without a team inbox's status,
    /// assignee and replying marks (`team::is_team_label`).
    pub fn shown_labels(&self) -> impl Iterator<Item = &SharedStr> {
        self.labels()
            .iter()
            .filter(|l| !crate::manage::backend::team::is_team_label(l))
    }
    /// Whether it has the label `label`.
    pub fn has_label(&self, label: &str) -> bool {
        self.labels().iter().any(|l| *l == *label)
    }
    pub fn set_thread_id(&mut self, thread_id: impl Into<SharedStr>) {
        let thread_id = thread_id.into();
        self.change_extra(thread_id.is_empty(), |e| e.thread_id = thread_id);
    }
    pub fn set_saved(&mut self, saved: i64) {
        self.change_extra(saved == 0, |e| e.saved = saved);
    }
    pub fn set_receipt_to(&mut self, receipt_to: impl Into<SharedStr>) {
        let receipt_to = receipt_to.into();
        self.change_extra(receipt_to.is_empty(), |e| e.receipt_to = receipt_to);
    }
    /// The mailing list it came through (List-Id), lowercase; empty if none.
    pub fn list_id(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.list_id)
    }
    pub fn set_list_id(&mut self, list_id: impl Into<SharedStr>) {
        let list_id = list_id.into();
        self.change_extra(list_id.is_empty(), |e| e.list_id = list_id);
    }
    /// The list's help, subscribe, post, owner and archive addresses.
    pub fn list_links(&self) -> &[crate::manage::list_headers::ListLink] {
        self.extra.as_ref().map_or(&[], |e| &e.list_links)
    }
    pub fn set_list_links(&mut self, links: Vec<crate::manage::list_headers::ListLink>) {
        self.change_extra(links.is_empty(), |e| {
            e.list_links = links.into_boxed_slice();
        });
    }
    /// Where an archive keeps a copy of it (Archived-At); empty if none.
    pub fn archived_at(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.archived_at)
    }
    pub fn set_archived_at(&mut self, uri: impl Into<SharedStr>) {
        let uri = uri.into();
        self.change_extra(uri.is_empty(), |e| e.archived_at = uri);
    }
    /// The languages it comes in, where it's multilingual (RFC 8255).
    pub fn languages(&self) -> &[LanguageVersion] {
        self.extra.as_ref().map_or(&[], |e| &e.languages)
    }
    pub fn set_languages(&mut self, languages: Vec<LanguageVersion>) {
        self.change_extra(languages.is_empty(), |e| {
            e.languages = languages.into_boxed_slice();
        });
    }
    /// The server's EMAILID for it (OBJECTID); empty where unknown.
    pub fn email_id(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.email_id)
    }
    pub fn set_email_id(&mut self, email_id: impl Into<SharedStr>) {
        let email_id = email_id.into();
        self.change_extra(email_id.is_empty(), |e| e.email_id = email_id);
    }
    /// The inbox category the server sorted it into ("promotions",
    /// "focused"…); empty where it doesn't say.
    pub fn server_category(&self) -> &str {
        self.extra.as_ref().map_or("", |e| &e.category)
    }
    pub fn set_server_category(&mut self, category: impl Into<SharedStr>) {
        let category = category.into();
        self.change_extra(category.is_empty(), |e| e.category = category);
    }
    /// Sent by a machine, as its headers say (see `MailExtra::automatic`).
    pub fn automatic(&self) -> bool {
        self.extra.as_ref().is_some_and(|e| e.automatic)
    }
    pub fn set_automatic(&mut self, automatic: bool) {
        self.change_extra(!automatic, |e| e.automatic = automatic);
    }
    /// How urgent its sender marked it (see `MailExtra::priority`).
    pub fn priority(&self) -> Priority {
        self.extra.as_ref().map_or(Priority::Normal, |e| e.priority)
    }
    pub fn set_priority(&mut self, priority: Priority) {
        self.change_extra(priority.is_normal(), |e| e.priority = priority);
    }
    /// Pinned to the top of its folder at its server (see
    /// `MailExtra::pinned`); `Organizing::is_pinned` also counts pins kept
    /// on this computer.
    pub fn pinned(&self) -> bool {
        self.extra.as_ref().is_some_and(|e| e.pinned)
    }
    pub fn set_pinned(&mut self, pinned: bool) {
        self.change_extra(!pinned, |e| e.pinned = pinned);
    }
    /// Whether its end-to-end encryption proved who sent it; `None` where
    /// that isn't known or doesn't apply.
    pub fn encryption_auth(&self) -> Option<EncryptionAuth> {
        self.extra.as_ref().and_then(|e| e.encryption_auth)
    }
    pub fn set_encryption_auth(&mut self, auth: Option<EncryptionAuth>) {
        self.change_extra(auth.is_none(), |e| e.encryption_auth = auth);
    }
    /// Whether the receiving server found the From domain authentic
    /// (`MailExtra::sender_auth`).
    pub fn sender_auth(&self) -> Option<bool> {
        self.extra.as_ref().and_then(|e| e.sender_auth)
    }
    pub fn set_sender_auth(&mut self, auth: Option<bool>) {
        self.change_extra(auth.is_none(), |e| e.sender_auth = auth);
    }
    /// The RFC 9979 keywords it carries (`MailExtra::keywords`).
    pub fn keywords(&self) -> crate::manage::keywords::Keywords {
        self.extra
            .as_ref()
            .map_or_else(Default::default, |e| e.keywords)
    }
    pub fn set_keywords(&mut self, keywords: crate::manage::keywords::Keywords) {
        self.change_extra(keywords.is_empty(), |e| e.keywords = keywords);
    }
    /// When its sender says it loses its validity (Expires, RFC 10080);
    /// 0 where it doesn't say.
    pub fn expires(&self) -> i64 {
        self.extra.as_ref().map_or(0, |e| e.expires)
    }
    pub fn set_expires(&mut self, at: i64) {
        let at = at.max(0);
        self.change_extra(at == 0, |e| e.expires = at);
    }
    /// Whether it has expired by `now` (Unix seconds).
    pub fn expired(&self, now: i64) -> bool {
        crate::manage::expiry::expired(self.expires(), now)
    }
    /// The reaction it is, where it is one (`manage::reactions`).
    pub fn reaction(&self) -> Option<&crate::manage::reactions::Reaction> {
        self.extra.as_ref().and_then(|e| e.reaction.as_deref())
    }
    pub fn set_reaction(&mut self, reaction: Option<crate::manage::reactions::Reaction>) {
        self.change_extra(reaction.is_none(), |e| e.reaction = reaction.map(Box::new));
    }
    /// Who it says wrote it (Author, RFC 9057): never the sender, which is
    /// From's (`manage::author`).
    pub fn authors(&self) -> &[crate::manage::author::Author] {
        self.extra.as_ref().map_or(&[], |e| &e.authors)
    }
    pub fn set_authors(&mut self, authors: Vec<crate::manage::author::Author>) {
        self.change_extra(authors.is_empty(), |e| {
            e.authors = authors.into_boxed_slice();
        });
    }
    /// Its security label, as its sender claims it (SIO-Label, RFC 7444).
    pub fn security_label(&self) -> Option<&crate::manage::security_label::SecurityLabel> {
        self.extra
            .as_ref()
            .and_then(|e| e.security_label.as_deref())
    }
    pub fn set_security_label(
        &mut self,
        label: Option<crate::manage::security_label::SecurityLabel>,
    ) {
        self.change_extra(label.is_none(), |e| e.security_label = label.map(Box::new));
    }
    /// What kind of message its sender says it is (Message-Context).
    pub fn context(&self) -> crate::manage::message_context::MessageContext {
        self.extra
            .as_ref()
            .map_or_else(Default::default, |e| e.context)
    }
    pub fn set_context(&mut self, context: crate::manage::message_context::MessageContext) {
        self.change_extra(context.is_none(), |e| e.context = context);
    }
    /// Whether it has any of the three above.
    pub fn has_sender_fields(&self) -> bool {
        !self.authors().is_empty() || self.security_label().is_some() || !self.context().is_none()
    }
    /// Takes those three from `parsed` where it has them: its source, whose
    /// fields are whole where a listing's may not be, or its decrypted text.
    pub fn take_sender_fields(&mut self, parsed: &Mail) {
        if !parsed.authors().is_empty() {
            self.set_authors(parsed.authors().to_vec());
        }
        if parsed.security_label().is_some() {
            self.set_security_label(parsed.security_label().cloned());
        }
        if !parsed.context().is_none() {
            self.set_context(parsed.context());
        }
    }
    /// Takes what only a message's source says from `parsed` (its source,
    /// read): its attachments and preview, and the headers a message list
    /// may not carry, where this row doesn't have them already.
    pub fn take_source_headers(&mut self, parsed: &mut Mail) {
        self.has_attachments = !parsed.attachments().is_empty();
        self.set_attachments(parsed.take_attachments());
        if self.snippet.is_empty() {
            self.snippet = std::mem::take(&mut parsed.snippet);
        }
        if self.references().is_empty() {
            self.set_references(parsed.references());
        }
        if parsed.automatic() {
            self.set_automatic(true);
        }
        if self.priority().is_normal() {
            self.set_priority(parsed.priority());
        }
        if self.receipt_to().is_empty() {
            self.set_receipt_to(parsed.receipt_to());
        }
        if self.list_unsubscribe.is_empty() {
            self.list_unsubscribe = std::mem::take(&mut parsed.list_unsubscribe);
            self.one_click = parsed.one_click;
        }
        if self.list_id().is_empty() {
            self.set_list_id(parsed.list_id());
        }
        if self.list_links().is_empty() {
            self.set_list_links(parsed.list_links().to_vec());
        }
        if self.archived_at().is_empty() {
            self.set_archived_at(parsed.archived_at());
        }
        if self.languages().is_empty() {
            self.set_languages(parsed.languages().to_vec());
        }
        if self.expires() == 0 {
            self.set_expires(parsed.expires());
        }
        if self.reaction().is_none() {
            self.set_reaction(parsed.reaction().cloned());
        }
        self.take_sender_fields(parsed);
    }
    /// The color of its flag, when starred (RFC 9979 §3).
    pub fn flag_color(&self) -> Option<crate::manage::keywords::FlagColor> {
        self.keywords().flag_color(self.starred)
    }
    /// Takes the attachments out, leaving none.
    pub fn take_attachments(&mut self) -> Vec<Attachment> {
        let taken = self
            .extra
            .as_mut()
            .map(|e| std::mem::take(&mut e.attachments).into_vec())
            .unwrap_or_default();
        self.compact_extra();
        taken
    }
    /// Applies `change` to the extra fields; an empty value set where there
    /// are none allocates nothing, and none left frees them.
    fn change_extra(&mut self, empty: bool, change: impl FnOnce(&mut MailExtra)) {
        if empty && self.extra.is_none() {
            return;
        }
        change(self.extra.get_or_insert_with(Default::default));
        self.compact_extra();
    }
    fn compact_extra(&mut self) {
        if self.extra.as_ref().is_some_and(|e| e.is_empty()) {
            self.extra = None;
        }
    }
}

/// `Mail` as the cache stores it, field for field as it always has been,
/// so stored messages read back unchanged and unchanged ones save the same.
/// Read owned (strings are moved into the `Mail`, not copied); written from
/// borrows (`MailRecordRef`), so saving copies nothing.
#[derive(Deserialize)]
struct MailRecord {
    id: String,
    account: SharedStr,
    folder: Folder,
    remote_folder: SharedStr,
    uid: u32,
    from: SharedStr,
    sender: SharedStr,
    to: SharedStr,
    #[serde(default)]
    cc: SharedStr,
    #[serde(default)]
    bcc: SharedStr,
    #[serde(default)]
    reply_to: SharedStr,
    subject: String,
    snippet: String,
    date: i64,
    unread: bool,
    starred: bool,
    size: u32,
    body: Option<String>,
    #[serde(default)]
    html: Option<String>,
    attachments: Box<[Attachment]>,
    message_id: String,
    #[serde(default)]
    references: SharedStr,
    #[serde(default)]
    has_attachments: bool,
    #[serde(default)]
    gmail_id: u64,
    #[serde(default)]
    list_unsubscribe: SharedStr,
    #[serde(default)]
    one_click: bool,
    #[serde(default)]
    labels: Box<[SharedStr]>,
    #[serde(default)]
    answered: bool,
    #[serde(default)]
    forwarded: bool,
    #[serde(default)]
    thread_id: SharedStr,
    #[serde(default)]
    saved: i64,
    #[serde(default)]
    receipt_to: SharedStr,
    #[serde(default)]
    list_id: SharedStr,
    #[serde(default)]
    list_links: Box<[crate::manage::list_headers::ListLink]>,
    #[serde(default)]
    archived_at: SharedStr,
    #[serde(default)]
    languages: Box<[LanguageVersion]>,
    #[serde(default)]
    email_id: SharedStr,
    #[serde(default)]
    category: SharedStr,
    #[serde(default)]
    automatic: bool,
    #[serde(default)]
    mdn_sent: bool,
    #[serde(default)]
    partial: bool,
    #[serde(default)]
    delivered_to: SharedStr,
    #[serde(default)]
    smime_status: SharedStr,
    #[serde(default)]
    smime_delivery: SharedStr,
    #[serde(default, deserialize_with = "lenient_spam_report")]
    spam_report: Option<crate::manage::junk::ServerVerdict>,
    #[serde(default, deserialize_with = "lenient_priority")]
    priority: Priority,
    #[serde(default)]
    pinned: bool,
    #[serde(default, deserialize_with = "lenient_encryption_auth")]
    encryption_auth: Option<EncryptionAuth>,
    #[serde(default)]
    sender_auth: Option<bool>,
    #[serde(default)]
    keywords: crate::manage::keywords::Keywords,
    #[serde(default)]
    expires: i64,
    #[serde(default, deserialize_with = "lenient_reaction")]
    reaction: Option<crate::manage::reactions::Reaction>,
    #[serde(default, deserialize_with = "lenient")]
    authors: Vec<crate::manage::author::Author>,
    #[serde(default, deserialize_with = "lenient")]
    security_label: Option<crate::manage::security_label::SecurityLabel>,
    #[serde(default)]
    context: crate::manage::message_context::MessageContext,
}
/// A saved value, or its default where what was saved can't be read (a
/// later version's): a message's row is never lost over it.
fn lenient<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned + Default>(
    d: D,
) -> Result<T, D::Error> {
    Ok(serde_json::from_value(serde_json::Value::deserialize(d)?).unwrap_or_default())
}
/// A saved reaction, or none where what was saved can't be read.
fn lenient_reaction<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<crate::manage::reactions::Reaction>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(d)?.and_then(|v| serde_json::from_value(v).ok()))
}
/// A saved sender check, or none where what was saved can't be read (a
/// later version's): a message's row is never lost over it.
fn lenient_encryption_auth<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<EncryptionAuth>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Lenient {
        Read(EncryptionAuth),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Option::<Lenient>::deserialize(d)? {
        Some(Lenient::Read(v)) => Some(v),
        _ => None,
    })
}
/// A saved priority, or normal where what was saved can't be read (a
/// later version's level, a damaged row): a message's row is never lost
/// over it.
fn lenient_priority<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Priority, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Lenient {
        Read(Priority),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Option::<Lenient>::deserialize(d)? {
        Some(Lenient::Read(p)) => p,
        _ => Priority::Normal,
    })
}
/// A saved spam verdict, or none where what was saved can't be read: a
/// message's row is never lost over it.
fn lenient_spam_report<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<crate::manage::junk::ServerVerdict>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Lenient {
        Read(crate::manage::junk::ServerVerdict),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Option::<Lenient>::deserialize(d)? {
        Some(Lenient::Read(v)) => Some(v),
        _ => None,
    })
}
#[derive(Serialize)]
struct MailRecordRef<'a> {
    id: &'a str,
    account: &'a str,
    folder: Folder,
    remote_folder: &'a str,
    uid: u32,
    from: &'a str,
    sender: &'a str,
    to: &'a str,
    cc: &'a str,
    #[serde(skip_serializing_if = "no_text")]
    bcc: &'a str,
    #[serde(skip_serializing_if = "no_text")]
    reply_to: &'a str,
    subject: &'a str,
    snippet: &'a str,
    date: i64,
    unread: bool,
    starred: bool,
    size: u32,
    // `None` leaves the key out (`Mail::metadata_json`, the store's rows,
    // which keep the text elsewhere); `Some(None)` writes `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<Option<&'a str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    html: Option<Option<&'a str>>,
    attachments: &'a [Attachment],
    message_id: &'a str,
    #[serde(skip_serializing_if = "no_text")]
    references: &'a str,
    has_attachments: bool,
    #[serde(skip_serializing_if = "is_zero")]
    gmail_id: u64,
    #[serde(skip_serializing_if = "no_text")]
    list_unsubscribe: &'a str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    one_click: bool,
    #[serde(skip_serializing_if = "no_items")]
    labels: &'a [SharedStr],
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    answered: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    forwarded: bool,
    #[serde(skip_serializing_if = "no_text")]
    thread_id: &'a str,
    #[serde(skip_serializing_if = "is_zero_i64")]
    saved: i64,
    #[serde(skip_serializing_if = "no_text")]
    receipt_to: &'a str,
    #[serde(skip_serializing_if = "no_text")]
    list_id: &'a str,
    #[serde(skip_serializing_if = "no_items")]
    list_links: &'a [crate::manage::list_headers::ListLink],
    #[serde(skip_serializing_if = "no_text")]
    archived_at: &'a str,
    #[serde(skip_serializing_if = "no_items")]
    languages: &'a [LanguageVersion],
    #[serde(skip_serializing_if = "no_text")]
    email_id: &'a str,
    #[serde(skip_serializing_if = "no_text")]
    category: &'a str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    automatic: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    mdn_sent: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    partial: bool,
    #[serde(skip_serializing_if = "no_text")]
    delivered_to: &'a str,
    #[serde(skip_serializing_if = "no_text")]
    smime_status: &'a str,
    #[serde(skip_serializing_if = "no_text")]
    smime_delivery: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    spam_report: Option<crate::manage::junk::ServerVerdict>,
    #[serde(skip_serializing_if = "Priority::is_normal")]
    priority: Priority,
    // Written only when set: the store's partial index of pinned rows
    // (`store_pins.rs`) is on `json_extract(data,'$.pinned')`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pinned: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    encryption_auth: Option<EncryptionAuth>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sender_auth: Option<bool>,
    #[serde(skip_serializing_if = "crate::manage::keywords::Keywords::absent")]
    keywords: crate::manage::keywords::Keywords,
    #[serde(skip_serializing_if = "is_zero_i64")]
    expires: i64,
    // The store's partial index `reactions` is on
    // `json_extract(data,'$.reaction.to')`.
    #[serde(skip_serializing_if = "Option::is_none")]
    reaction: Option<&'a crate::manage::reactions::Reaction>,
    #[serde(skip_serializing_if = "no_items")]
    authors: &'a [crate::manage::author::Author],
    #[serde(skip_serializing_if = "Option::is_none")]
    security_label: Option<&'a crate::manage::security_label::SecurityLabel>,
    #[serde(skip_serializing_if = "crate::manage::message_context::MessageContext::is_none")]
    context: crate::manage::message_context::MessageContext,
}
fn no_text(s: &&str) -> bool {
    s.is_empty()
}
fn no_items<T>(items: &&[T]) -> bool {
    items.is_empty()
}
impl From<MailRecord> for Mail {
    fn from(r: MailRecord) -> Self {
        let extra = MailExtra {
            cc: r.cc,
            bcc: r.bcc,
            attachments: r.attachments,
            references: r.references,
            labels: r.labels,
            thread_id: r.thread_id,
            saved: r.saved,
            receipt_to: r.receipt_to,
            list_id: r.list_id,
            list_links: r.list_links,
            archived_at: r.archived_at,
            languages: r.languages,
            email_id: r.email_id,
            category: r.category,
            automatic: r.automatic,
            delivered_to: r.delivered_to,
            smime_status: r.smime_status,
            smime_delivery: r.smime_delivery,
            spam_report: r
                .spam_report
                .and_then(crate::manage::junk::ServerVerdict::sanitized),
            priority: r.priority,
            pinned: r.pinned,
            encryption_auth: r.encryption_auth,
            sender_auth: r.sender_auth,
            keywords: r.keywords,
            expires: r.expires.max(0),
            reaction: r.reaction.map(Box::new),
            authors: r.authors.into_boxed_slice(),
            security_label: r.security_label.map(Box::new),
            context: r.context,
        };
        Mail {
            id: r.id,
            account: r.account,
            folder: r.folder,
            remote_folder: r.remote_folder,
            uid: r.uid,
            from: r.from,
            sender: r.sender,
            to: r.to,
            reply_to: r.reply_to,
            subject: r.subject,
            snippet: r.snippet,
            date: r.date,
            unread: r.unread,
            starred: r.starred,
            size: r.size,
            body: r.body.into(),
            html: r.html.into(),
            message_id: r.message_id,
            has_attachments: r.has_attachments,
            gmail_id: r.gmail_id,
            list_unsubscribe: r.list_unsubscribe,
            one_click: r.one_click,
            answered: r.answered,
            forwarded: r.forwarded,
            mdn_sent: r.mdn_sent,
            partial: r.partial,
            pending: false,
            inline: InlineParts::none(),
            extra: (!extra.is_empty()).then(|| Box::new(extra)),
        }
    }
}
impl Serialize for Mail {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.record(true).serialize(serializer)
    }
}
impl Mail {
    /// The message as JSON without its text and HTML (no `body` or `html`
    /// keys): what the store's `messages.data` keeps, written without
    /// copying a long text into the JSON only for it to be removed again.
    pub fn metadata_json(&self) -> serde_json::Result<String> {
        serde_json::to_string(&self.record(false))
    }
    fn record(&self, with_text: bool) -> MailRecordRef<'_> {
        MailRecordRef {
            id: &self.id,
            account: &self.account,
            folder: self.folder,
            remote_folder: &self.remote_folder,
            uid: self.uid,
            from: &self.from,
            sender: &self.sender,
            to: &self.to,
            cc: self.cc(),
            bcc: self.bcc(),
            reply_to: &self.reply_to,
            subject: &self.subject,
            snippet: &self.snippet,
            date: self.date,
            unread: self.unread,
            starred: self.starred,
            size: self.size,
            body: with_text.then_some(self.body.as_deref()),
            html: with_text.then_some(self.html.as_deref()),
            attachments: self.attachments(),
            message_id: &self.message_id,
            references: self.references(),
            has_attachments: self.has_attachments,
            gmail_id: self.gmail_id,
            list_unsubscribe: &self.list_unsubscribe,
            one_click: self.one_click,
            labels: self.labels(),
            answered: self.answered,
            forwarded: self.forwarded,
            thread_id: self.thread_id(),
            saved: self.saved(),
            receipt_to: self.receipt_to(),
            list_id: self.list_id(),
            list_links: self.list_links(),
            archived_at: self.archived_at(),
            languages: self.languages(),
            email_id: self.email_id(),
            category: self.server_category(),
            automatic: self.automatic(),
            mdn_sent: self.mdn_sent,
            partial: self.partial,
            delivered_to: self.delivered_to(),
            smime_status: self.smime_status(),
            smime_delivery: self.extra.as_ref().map_or("", |e| &e.smime_delivery),
            spam_report: self.spam_report(),
            priority: self.priority(),
            pinned: self.pinned(),
            encryption_auth: self.encryption_auth(),
            sender_auth: self.sender_auth(),
            keywords: self.keywords(),
            expires: self.expires(),
            reaction: self.reaction(),
            authors: self.authors(),
            security_label: self.security_label(),
            context: self.context(),
        }
    }
}
impl<'de> Deserialize<'de> for Mail {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        MailRecord::deserialize(deserializer).map(Mail::from)
    }
}
fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}
fn is_zero(v: &u64) -> bool {
    *v == 0
}
fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}
/// A message's parts that its HTML refers to by Content-ID (`cid:`), such
/// as the pictures in a newsletter sent with its images attached.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct InlineParts {
    /// By Content-ID, lowercase, without its angle brackets.
    parts: std::collections::HashMap<String, std::sync::Arc<Vec<u8>>>,
    /// The parts' bytes in all, kept as they are added and replaced, so
    /// adding one needn't add up all the others (a message of thousands
    /// of small parts made that quadratic).
    bytes: usize,
}
impl InlineParts {
    /// No parts, shared: every message read from the cache starts with
    /// these, and a list holds tens of thousands of messages.
    pub fn none() -> std::sync::Arc<Self> {
        static NONE: std::sync::LazyLock<std::sync::Arc<InlineParts>> =
            std::sync::LazyLock::new(Default::default);
        NONE.clone()
    }
    /// Whether `html` shows parts of its message (`cid:` images).
    pub fn wanted_by(html: &str) -> bool {
        html.as_bytes()
            .windows(4)
            .any(|w| w.eq_ignore_ascii_case(b"cid:"))
    }
    /// At most this much is kept per message.
    pub const MAX_BYTES: usize = 32 * 1024 * 1024;
    /// The parts' bytes in all.
    pub fn bytes(&self) -> usize {
        self.bytes
    }
    pub fn each(&self) -> impl Iterator<Item = &std::sync::Arc<Vec<u8>>> {
        self.parts.values()
    }
    /// At most this many parts are kept per message.
    pub const MAX_PARTS: usize = 1024;
    /// Adds a part under its Content-ID header (`<id>`). Returns false,
    /// adding nothing, once the message's parts would grow too large or
    /// too many.
    pub fn insert(&mut self, content_id: &str, bytes: Vec<u8>) -> bool {
        let id = content_id
            .trim()
            .trim_start_matches('<')
            .trim_end_matches('>')
            .trim()
            .to_lowercase();
        if id.is_empty() {
            return false;
        }
        let replaced = self.parts.get(&id).map(|b| b.len());
        let total = self.bytes - replaced.unwrap_or(0) + bytes.len();
        if total > Self::MAX_BYTES || (replaced.is_none() && self.parts.len() >= Self::MAX_PARTS) {
            return false;
        }
        self.bytes = total;
        self.parts.insert(id, std::sync::Arc::new(bytes));
        true
    }
    /// Adds a part under its Content-Location (RFC 2557): an absolute
    /// URL the HTML refers to it by, kept apart from Content-IDs.
    pub fn insert_location(&mut self, location: &str, bytes: Vec<u8>) -> bool {
        let location = location.trim();
        if !location.contains(':') || location.len() > 2048 {
            return false;
        }
        self.insert(&format!("loc:{location}"), bytes)
    }
    /// The part at a Content-Location the message gave, if any: the
    /// message's own copy, served without fetching anything.
    pub fn at_location(&self, url: &str) -> Option<std::sync::Arc<Vec<u8>>> {
        if self.parts.is_empty() {
            return None;
        }
        self.parts
            .get(&format!("loc:{}", url.trim()).to_lowercase())
            .cloned()
    }
    /// The part a `cid:` URL names, if the message has it. The URL's id
    /// may be percent-encoded (RFC 2392).
    pub fn get(&self, url: &str) -> Option<std::sync::Arc<Vec<u8>>> {
        let id = url
            .get(..4)?
            .eq_ignore_ascii_case("cid:")
            .then(|| &url[4..])?;
        self.parts
            .get(&percent_decoded(id).trim().to_lowercase())
            .cloned()
    }
}
/// `%XX` escapes decoded; anything else, including a malformed escape, kept.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |b: u8| (b as char).to_digit(16);
        match (
            bytes[i],
            bytes.get(i + 1).copied().and_then(hex),
            bytes.get(i + 2).copied().and_then(hex),
        ) {
            (b'%', Some(hi), Some(lo)) => {
                out.push((hi * 16 + lo) as u8);
                i += 3;
            }
            (b, ..) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
impl std::fmt::Debug for InlineParts {
    // The ids, not megabytes of image data.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.parts.keys()).finish()
    }
}
impl Mail {
    /// Whether the HTML shows parts of the message that haven't been read
    /// from its source yet; the cache keeps the HTML without them.
    pub fn lacks_inline_parts(&self) -> bool {
        self.inline.parts.is_empty() && self.html.as_deref().is_some_and(InlineParts::wanted_by)
    }
    /// Newest first, ties broken by id, so every list of the same messages
    /// comes out in the same order (as SQLite's `date DESC, id DESC`).
    pub fn newest_first(a: &Mail, b: &Mail) -> std::cmp::Ordering {
        b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id))
    }
    /// A row for a message the server has that is not listed here yet.
    pub fn placeholder(
        id: String,
        account: &str,
        mailbox: &Mailbox,
        remote: &str,
        uid: u32,
    ) -> Self {
        Self {
            id,
            account: account.into(),
            folder: mailbox.folder(),
            remote_folder: remote.into(),
            uid,
            from: String::new().into(),
            sender: String::new().into(),
            to: String::new().into(),
            pending: true,
            ..Self::default()
        }
    }
    pub fn mailbox(&self) -> Mailbox {
        if self.folder == Folder::Other {
            Mailbox::Remote(self.remote_folder.to_string())
        } else {
            Mailbox::Standard(self.folder)
        }
    }
    pub fn has_attachments(&self) -> bool {
        self.has_attachments || !self.attachments().is_empty()
    }
    pub fn initials(&self) -> String {
        initials(&self.sender)
    }
}
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|s| s.chars().next())
        .collect::<String>()
        .to_uppercase()
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Secret {
    pub password: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    #[serde(default)]
    pub client_secret: String,
    /// Pinal Mail's key bundle (JSON). Every secret in it is ciphertext.
    #[serde(default)]
    pub mail_bundle: String,
    /// The unwrapped Pinal mail key once this device was unlocked; it can
    /// always be rebuilt from the password, so the keychain is only a cache.
    #[serde(default)]
    pub mail_key: String,
    /// Proton (without Bridge): the session's UID. Its tokens are in
    /// `access_token` and `refresh_token`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub proton_uid: String,
    /// Proton: the salted key passphrase (base64) that unlocks the
    /// account's keys. The password itself isn't kept.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub proton_key: String,
    /// Microsoft: scopes granted besides the mail ones (OneDrive, for
    /// sharing large attachments), asked for again with each renewal, as
    /// Microsoft renews only what is named.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub extra_scopes: String,
    /// Pinal zero-access: the mail service's private keys by version
    /// (`KeyRing::to_json`), from the key grant made at sign-in. Kept here,
    /// in the keychain, and never in the database.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub za_keys: String,
    /// Pinal zero-access: the Ed25519 identity key (base64url) the first
    /// grant was signed with; later grants must be signed with it too.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub za_identity: String,
    /// Tuta: the user's id. The session's access token is `access_token`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tuta_user: String,
    /// Tuta: the passphrase key (base64), wrapped with a key only Tuta's
    /// record of the session holds. The password itself isn't kept.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tuta_key: String,
    /// Tuta: recipients' identity keys seen so far (JSON), so a changed
    /// key is noticed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tuta_trust: String,
    /// The key this sign-in's tokens are bound to with DPoP (RFC 9449;
    /// `oauth::dpop::DpopKey::to_text`): every token request is signed with
    /// it, and so is every request the access token goes with where `dpop`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dpop_key: String,
    /// The access token is DPoP-bound (`token_type` DPoP), not a bearer token.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dpop: bool,
    /// The access token is bound to the certificate in `client_secret`
    /// (RFC 8705 §3), shown to the servers it's sent to.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub certificate_bound: bool,
    /// JMAP: the issuer that gave these tokens, where the server named
    /// another than itself (RFC 9728), and the resource they are for
    /// (RFC 8707). Renewals go there without asking the server again: one
    /// taken over since could name an issuer that collects refresh tokens.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub oauth_issuer: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub oauth_resource: String,
}
/// Says which secrets are there, never what they are: one printed for
/// debugging (`{:?}`, an error's details) would otherwise put passwords
/// and tokens in a log.
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kept = |s: &str| if s.is_empty() { "" } else { "<redacted>" };
        f.debug_struct("Secret")
            .field("password", &kept(&self.password))
            .field("access_token", &kept(&self.access_token))
            .field("refresh_token", &kept(&self.refresh_token))
            .field("expires_at", &self.expires_at)
            .field("client_secret", &kept(&self.client_secret))
            .field("mail_bundle", &kept(&self.mail_bundle))
            .field("mail_key", &kept(&self.mail_key))
            .field("proton_uid", &self.proton_uid)
            .field("proton_key", &kept(&self.proton_key))
            .field("za_keys", &kept(&self.za_keys))
            .field("za_identity", &self.za_identity)
            .field("tuta_user", &self.tuta_user)
            .field("tuta_key", &kept(&self.tuta_key))
            .field("dpop_key", &kept(&self.dpop_key))
            .field("dpop", &self.dpop)
            .field("certificate_bound", &self.certificate_bound)
            .field("oauth_issuer", &self.oauth_issuer)
            .field("oauth_resource", &self.oauth_resource)
            .finish()
    }
}
impl Secret {
    /// The key a DPoP-bound access token goes with, where it is one.
    pub(crate) fn dpop_key(&self) -> Option<crate::sync::oauth::dpop::DpopKey> {
        self.dpop
            .then(|| crate::sync::oauth::dpop::DpopKey::from_text(&self.dpop_key))
            .flatten()
    }
    pub(crate) fn proton(&self) -> crate::sync::proton::Saved {
        crate::sync::proton::Saved {
            uid: self.proton_uid.clone(),
            access_token: self.access_token.clone(),
            refresh_token: self.refresh_token.clone(),
            key: self.proton_key.clone(),
        }
    }
    pub(crate) fn set_proton(&mut self, saved: &crate::sync::proton::Saved) {
        self.proton_uid = saved.uid.clone();
        self.access_token = saved.access_token.clone();
        self.refresh_token = saved.refresh_token.clone();
        self.proton_key = saved.key.clone();
    }
    pub(crate) fn tuta(&self) -> crate::sync::tuta::Saved {
        crate::sync::tuta::Saved {
            user_id: self.tuta_user.clone(),
            access_token: self.access_token.clone(),
            key: self.tuta_key.clone(),
            trust: self.tuta_trust.clone(),
        }
    }
    pub(crate) fn set_tuta(&mut self, saved: &crate::sync::tuta::Saved) {
        self.tuta_user = saved.user_id.clone();
        self.access_token = saved.access_token.clone();
        self.tuta_key = saved.key.clone();
        self.tuta_trust = saved.trust.clone();
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Draft {
    pub id: String,
    /// The account it is sent from.
    pub account: String,
    /// An alias (at a forwarding service that can send) the message is sent
    /// as, through `account`; empty to send as the account itself.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub send_as: String,
    /// One of the account's other addresses (`Account::identities`) it is
    /// sent as; empty to send as the account (or `send_as`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub identity: String,
    /// A plus-addressing tag (`manage::subaddress`): From names the
    /// account's address, or `identity`'s, as `you+tag@domain`, as a reply
    /// to mail that came to that address is. Empty for the address itself;
    /// never used with `send_as` (an alias is its own address).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub plus_tag: String,
    /// Set only while sending: the address From names, when routing made
    /// it one of the account's own addresses at its provider (a Proton
    /// address listed as an alias), which the provider sends from itself.
    #[serde(skip)]
    pub from_address: String,
    /// The name From gives `from_address`; empty for the account's.
    #[serde(skip)]
    pub from_name: String,
    /// When to send it (seconds since the epoch), for a message scheduled
    /// with Send Later; it waits in Drafts until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_at: Option<i64>,
    /// Why it couldn't be sent when it was scheduled to be, if it couldn't.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub send_error: String,
    /// It was sent while its server couldn't be reached and waits in the
    /// Outbox (`backend::outbox`): `send_at` is when it was put there, so it
    /// goes as soon as a connection lets it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outbox: Option<crate::manage::backend::outbox::Outboxed>,
    /// "Remind me if no reply": how long after it is sent (seconds) to
    /// remind, if nobody has replied by then (`backend::follow_up`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_up: Option<i64>,
    pub to: String,
    #[serde(default)]
    pub cc: String,
    #[serde(default)]
    pub bcc: String,
    pub subject: String,
    /// Plain text; when `formatted`, the text version of `html` (or, in
    /// drafts kept before the formatted composer wrote HTML, Markdown).
    pub body: String,
    /// It is sent with an HTML version: `html`, or else `body` as Markdown.
    #[serde(default)]
    pub formatted: bool,
    /// A formatted message's HTML as the composer edits it (without the
    /// document around it), its pictures `file:<attachment name>`. Empty
    /// for plain messages and Markdown drafts.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub html: String,
    pub reply_id: String,
    /// The thread's message ids, oldest first, for the References header.
    #[serde(default)]
    pub references: String,
    pub attachments: Vec<std::path::PathBuf>,
    /// Where replies go, for this message; empty for the account's own.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reply_to: String,
    /// The Cc and Bcc addresses its sender's automatic copies put in (and
    /// that weren't there already), so choosing another sender takes them
    /// out again (`manage::auto_copies::apply`).
    #[serde(
        default,
        skip_serializing_if = "crate::manage::auto_copies::AutoCopies::is_empty"
    )]
    pub auto_copies: crate::manage::auto_copies::AutoCopies,
    /// Its copy in the server's Drafts folder, once uploaded or found there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<RemoteDraft>,
    /// A fingerprint of what was last uploaded, so unchanged drafts aren't
    /// uploaded again.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub uploaded: String,
    /// The message this replies to or forwards (its id here), marked
    /// answered or forwarded once this is sent.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub original: String,
    /// It forwards `original`, rather than replying to it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub forwarding: bool,
    /// Sign it with your OpenPGP key (PGP/MIME).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sign: bool,
    /// Encrypt it to every recipient's OpenPGP key (PGP/MIME).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub encrypt: bool,
    /// When encrypting, hide the subject too (protected headers).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub encrypt_subject: bool,
    /// Sign and encrypt it with S/MIME instead of OpenPGP.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub smime: bool,
    /// Sign and encrypt it with OpenPGP as inline PGP rather than
    /// PGP/MIME, for recipients whose apps read only that (plain text).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pgp_inline: bool,
    /// How urgent it is: shown to recipients (Importance, X-Priority) and,
    /// where the outgoing server has MT-PRIORITY (RFC 6710), given to it.
    #[serde(default, skip_serializing_if = "Priority::is_normal")]
    pub priority: Priority,
    /// An HTML signature, as written in Settings: the body holds its text
    /// (`composing::signature_text`) after the `-- ` line, and a formatted
    /// message's HTML shows the signature's own HTML in its place while
    /// that text is there unchanged.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub signature_html: String,
    /// The signature's text as it was put in the body
    /// (`composing::Signature::text`), so it is found there without its
    /// `-- ` line (Settings → Composing → Signature separator off).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub signature: String,
    /// How large its attached pictures are sent, when chosen for it;
    /// otherwise as Settings → Composing says (`ComposeOptions::image_size`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_size: Option<crate::manage::composing::ImageSize>,
    /// Since when each recipient's address is known to be theirs (the
    /// first mail heard from it), for a server that checks the mailbox
    /// hasn't changed owner since (RRVS, RFC 7293). Filled as it is sent.
    #[serde(skip)]
    pub valid_since: Vec<(String, i64)>,
    /// Set only for mail a rule sends on its own (RFC 3834 §5's
    /// Auto-Submitted: `auto-replied`, `auto-generated`): said in the
    /// message so other systems don't answer it, and no after-sending rule
    /// applies to it, so rules can't set each other off.
    #[serde(skip)]
    pub auto_submitted: String,
    /// Ask for a read receipt with this message (Disposition-Notification-To,
    /// RFC 8098), or not; `None` as the account says (`Account::read_receipts`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_receipt: Option<bool>,
    /// Ask for delivery reports for this message (SMTP DSN, RFC 3461), or
    /// not; `None` as the account says (`Account::delivery_receipts`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_receipt: Option<bool>,
    /// Headers of the sender's own it is sent with (`X-…`), checked by
    /// `custom_headers::check` before it is built.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<crate::manage::custom_headers::CustomHeader>,
    /// With `formatted`: `html` was written by hand (Edit HTML) and is sent
    /// as written, rather than as the formatted editor writes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub html_source: bool,
    /// The language its spelling is checked in, as the spellchecker names
    /// it (`en_US`); empty for the languages in use (the interface's and
    /// the system's). Only the composer reads it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub spell_language: String,
    /// What the recipient rules applied to it keep (`compose_rules`): its
    /// format and encryption chosen by hand, and what a rule changed. None
    /// for drafts never under rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<crate::manage::compose_rules::DraftRules>,
    /// Set only while sending (`outgoing::prepare`, from Settings →
    /// Composing): how a formatted message's code blocks and math are
    /// drawn in the HTML sent. The default leaves them as written, as a
    /// draft's copy in Drafts keeps them.
    #[serde(skip)]
    pub typeset: crate::manage::typeset::Options,
    /// The Message-ID it is sent with, when chosen before sending: a patch
    /// series names its first message's in the others' In-Reply-To
    /// (`patch_series`). Empty for a new one each time it is sent.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message_id: String,
    /// Plain text sent exactly as written: not format=flowed, so no line
    /// is wrapped, space-stuffed or loses its trailing spaces. Patches,
    /// which `git am` applies only as they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub verbatim: bool,
    /// An emoji reaction to `reply_id` (`manage::reactions`): sent as RFC
    /// 9078's reaction part with Gmail's beside it, `body` unused. Empty
    /// for any other message.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reaction: String,
    /// An abuse report (`manage::abuse_reports`): sent as its three parts,
    /// `body` unused. Never kept with a draft: it is sent as it's confirmed.
    #[serde(skip)]
    pub abuse_report: Option<Box<crate::sync::arf::compose::AbuseReport>>,
    /// Proton and Tuta: recipients it can't be sent to encrypted otherwise
    /// read it with this password, on the service's site (Proton's
    /// Encrypt-Outside, Tuta's mailbox for outside recipients). Never kept
    /// with the draft: in memory, and in the keychain while it waits to be
    /// sent later (`proton_extras::keep_message_password`).
    #[serde(skip)]
    pub message_password: MessagePassword,
    /// Proton: the password's hint, shown to those recipients.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub password_hint: String,
    /// Proton: it deletes itself, for every recipient, this long after it
    /// is sent (seconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_after: Option<i64>,
    /// When it loses its validity (Unix seconds), said to recipients'
    /// apps in its Expires header (RFC 10080); nothing is deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
    /// The security label it is sent with (SIO-Label, RFC 7444), one of
    /// those the organization offers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_label: Option<crate::manage::security_label::SecurityLabel>,
    /// The label of the message it answers or forwards, shown where its
    /// own differs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_label: Option<crate::manage::security_label::SecurityLabel>,
    /// The Message-Context (RFC 3458) of the message it forwards.
    #[serde(
        default,
        skip_serializing_if = "crate::manage::message_context::MessageContext::is_none"
    )]
    pub context: crate::manage::message_context::MessageContext,
    /// The file name of a recording made in the composer: alone, it makes
    /// the draft a voice message (`message_context::of_draft`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub voice_note: String,
    /// Set only while sending: it goes to a mailing list, which may put its
    /// own address in From (`Backend::writes_to_list`).
    #[serde(skip)]
    pub to_list: bool,
    /// Set only while sending: Proton (or Tuta) holds it this many seconds
    /// before delivering it, so Undo takes it back from the service
    /// (`cancel_send`, `unschedule`) rather than Picacho waiting before
    /// sending.
    #[serde(skip)]
    pub server_undo: u32,
}
/// A message's password (`Draft::message_password`): wiped from memory when
/// dropped, never printed.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct MessagePassword(pub Option<zeroize::Zeroizing<String>>);
impl MessagePassword {
    pub fn new(text: &str) -> Self {
        Self((!text.is_empty()).then(|| zeroize::Zeroizing::new(text.to_owned())))
    }
    pub fn get(&self) -> Option<&str> {
        self.0.as_deref().map(String::as_str)
    }
    pub fn is_set(&self) -> bool {
        self.0.is_some()
    }
}
impl std::fmt::Debug for MessagePassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.is_set() {
            "MessagePassword(…)"
        } else {
            "None"
        })
    }
}
/// Delivery report options (RFC 3461 §4.1, §4.3). The defaults ask for
/// every report and only the headers back, as Picacho always did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DsnOptions {
    /// Report delivery (NOTIFY=SUCCESS).
    pub success: bool,
    /// Report failure (NOTIFY=FAILURE).
    pub failure: bool,
    /// Report a delay (NOTIFY=DELAY).
    pub delay: bool,
    /// A failure report returns the whole message (RET=FULL) rather than
    /// its headers (RET=HDRS).
    pub return_full: bool,
}
impl Default for DsnOptions {
    fn default() -> Self {
        Self {
            success: true,
            failure: true,
            delay: true,
            return_full: false,
        }
    }
}
impl DsnOptions {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
    /// The NOTIFY value (RFC 3461 §4.1): the reports asked for, or NEVER.
    pub fn notify(&self) -> String {
        let asked: Vec<&str> = [
            (self.success, "SUCCESS"),
            (self.failure, "FAILURE"),
            (self.delay, "DELAY"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect();
        if asked.is_empty() {
            "NEVER".into()
        } else {
            asked.join(",")
        }
    }
    /// The RET value (RFC 3461 §4.3).
    pub fn ret(&self) -> &'static str {
        if self.return_full { "FULL" } else { "HDRS" }
    }
}
/// Whether a message's end-to-end encryption proved who sent it (Tuta's
/// `encryptionAuthStatus`, §7.8.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EncryptionAuth {
    /// The sender's key pair at the time is the one that encrypted it.
    Verified,
    /// As `Verified`, and the sender's identity key is one you verified
    /// (compared its fingerprint, or scanned its code) when it was read.
    VerifiedByYou,
    /// It names a sender whose key didn't encrypt it: perhaps not theirs.
    Failed,
    /// Sent with older encryption though the recipient has TutaCrypt keys,
    /// which proves nothing about the sender.
    Downgraded,
    /// Checked, and its encryption proves nothing either way (encrypted
    /// for you only, or by Tuta for mail from outside): nothing is shown,
    /// and it isn't checked again.
    NotProven,
}
/// A message's urgency.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}
impl Priority {
    pub fn is_normal(&self) -> bool {
        *self == Self::Normal
    }
    /// The next one, for a button that cycles them.
    pub fn next(self) -> Self {
        match self {
            Self::Normal => Self::High,
            Self::High => Self::Low,
            Self::Low => Self::Normal,
        }
    }
    /// MT-PRIORITY's level (RFC 6710 §3: -9..9; the MIXER profile's -4, 0
    /// and 4 are used).
    pub fn mt_priority(self) -> i8 {
        match self {
            Self::Low => -4,
            Self::Normal => 0,
            Self::High => 4,
        }
    }
}
/// Where a draft is in the server's Drafts folder.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteDraft {
    pub mailbox: String,
    pub validity: u32,
    pub uid: u32,
}
impl Draft {
    /// Whether anything has been written: an untouched draft is not kept.
    pub fn is_empty(&self) -> bool {
        self.to.trim().is_empty()
            && self.cc.trim().is_empty()
            && self.bcc.trim().is_empty()
            && self.subject.trim().is_empty()
            && self.body.trim().is_empty()
            && self.attachments.is_empty()
    }
    /// Whether a read receipt is asked for: as chosen for this message,
    /// else as its account says.
    pub fn asks_read_receipt(&self, a: &Account) -> bool {
        self.read_receipt.unwrap_or(a.read_receipts)
    }
    /// Whether delivery reports are asked for: as chosen for this message,
    /// else as its account says.
    pub fn asks_delivery_receipt(&self, a: &Account) -> bool {
        self.delivery_receipt.unwrap_or(a.delivery_receipts)
    }
    /// What the message says, to tell whether the server's copy is current.
    pub fn fingerprint(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        for part in [
            &self.send_as,
            &self.to,
            &self.cc,
            &self.bcc,
            &self.subject,
            &self.body,
            &self.reply_id,
            &self.references,
            &self.reply_to,
        ] {
            h.update(part.as_bytes());
            h.update([0]);
        }
        h.update([u8::from(self.formatted)]);
        // Added later: drafts without one keep their earlier fingerprints.
        if !self.identity.is_empty() {
            h.update(b"identity\0");
            h.update(self.identity.as_bytes());
        }
        // Added later, likewise.
        if !self.priority.is_normal() {
            h.update(b"priority\0");
            h.update([self.priority.mt_priority() as u8]);
        }
        // Added later, likewise.
        if !self.html.is_empty() {
            h.update(b"html\0");
            h.update(self.html.as_bytes());
        }
        // Added later, likewise: what the draft's copy says of them.
        if self.read_receipt.is_some() || self.delivery_receipt.is_some() {
            h.update(b"receipts\0");
            for choice in [self.read_receipt, self.delivery_receipt] {
                h.update([choice.map_or(0, |on| 1 + u8::from(on))]);
            }
        }
        if !self.headers.is_empty() {
            h.update(b"headers\0");
            for header in &self.headers {
                h.update(header.name.as_bytes());
                h.update([0]);
                h.update(header.value.as_bytes());
                h.update([0]);
            }
        }
        if self.html_source {
            h.update(b"html-source\0");
        }
        // Added later, likewise: From names it.
        if !self.plus_tag.is_empty() {
            h.update(b"plus-tag\0");
            h.update(self.plus_tag.as_bytes());
        }
        // Added later, likewise: the draft's copy names it.
        if !self.spell_language.is_empty() {
            h.update(b"spelling\0");
            h.update(self.spell_language.as_bytes());
        }
        // Added later, likewise: the draft's copy carries them.
        if let Some(label) = &self.security_label {
            h.update(b"security-label\0");
            h.update(label.header_value().as_bytes());
        }
        if let Some(context) = crate::manage::message_context::of_draft(self).header_value() {
            h.update(b"context\0");
            h.update(context.as_bytes());
        }
        // Added later, likewise: how it is protected changes what's uploaded.
        if self.encrypt || self.sign || self.smime || self.encrypt_subject {
            h.update(b"protect\0");
            h.update([
                u8::from(self.sign),
                u8::from(self.encrypt),
                u8::from(self.smime),
                u8::from(self.encrypt_subject),
            ]);
        }
        for path in &self.attachments {
            h.update(path.to_string_lossy().as_bytes());
            // The contents' size, the same sealed or not (`sealed_files`).
            let size = crate::manage::sealed_files::len(path).unwrap_or(0);
            h.update(size.to_le_bytes());
        }
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

#[cfg(any(test, feature = "sample-data"))]
pub fn demo_mail() -> Vec<Mail> {
    let examples = [
        (
            "Alex Morgan",
            "alex@studio.design",
            "A little room for something great",
            "Hey there,\n\nI've been thinking about our conversation yesterday. There's something exciting about starting with a blank canvas — a little space to slow down, explore, and build something that feels right.\n\nI've put together a few ideas for the next chapter. The direction is simple: less noise, more intention. Thoughtful details, a clearer story, and room for the work to speak for itself.\n\nWould love to hear what you think. How does a quick catch-up on Monday sound?\n\nTalk soon,\nAlex",
            true,
        ),
        (
            "Linear",
            "updates@linear.app",
            "Your team's week, at a glance",
            "Your weekly workspace digest is here. See what shipped and what's coming next.",
            true,
        ),
        (
            "Sophie Chen",
            "sophie@example.com",
            "Re: Weekend plans",
            "That sounds perfect! Let's meet at the usual place around 10. Coffee is on me this time.",
            false,
        ),
        (
            "Figma",
            "news@figma.com",
            "Made for your next big idea",
            "A fresh set of tools to help you bring your next idea to life. Here's what's new, and 30% off Professional this month.",
            true,
        ),
        (
            "Daniel Kim",
            "daniel@example.com",
            "Re: Weekend plans",
            "Finally got around to sorting through the photos from the trip. Such a good weekend — we need to do it again.\n\nOn Fri, Sophie Chen wrote:\n> That sounds perfect! Let's meet at the usual place around 10.\n>\n> On Thu, Daniel Kim wrote:\n>> Are we still on for Saturday?",
            false,
        ),
        (
            "Notion",
            "team@makenotion.com",
            "A calmer place for your work",
            "Your notes, projects, and ideas. All together in one beautifully simple workspace.",
            false,
        ),
        (
            "Emma Wilson",
            "emma@example.com",
            "The first draft is ready",
            "Hi! Sharing the first pass of the proposal. I've included your feedback from last week.",
            false,
        ),
        (
            "GitHub",
            "notifications@github.com",
            "All checks have passed",
            "Your pull request is ready for review. All automated checks completed successfully.",
            false,
        ),
        (
            "Oliver James",
            "oliver@example.com",
            "Something I thought you'd like",
            "Came across this little studio and immediately thought of you. Their attention to detail is incredible.",
            false,
        ),
        (
            "The Browser",
            "hello@thebrowser.com",
            "Five things worth your time",
            "A small collection of good reads for a quiet afternoon. Enjoy the weekend.",
            false,
        ),
    ];
    examples
        .iter()
        .enumerate()
        .map(|(i, (name, from, subject, body, unread))| {
            let mut m = Mail {
                id: format!("demo-{i}"),
                account: "demo".into(),
                folder: Folder::Inbox,
                remote_folder: "INBOX".into(),
                uid: i as u32,
                from: (*from).into(),
                sender: (*name).into(),
                to: "you@example.com".into(),
                subject: (*subject).into(),
                snippet: body
                    .lines()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" "),
                date: chrono::Utc::now().timestamp() - i as i64 * 3900,
                unread: *unread,
                starred: i == 0 || i == 4,
                size: body.len() as u32,
                body: crate::manage::model::OptText::from(Some((*body).into())),
                html: crate::manage::model::OptText::NONE,
                message_id: format!("<demo-{i}@picacho.example>"),
                has_attachments: i == 2,
                gmail_id: 0,
                list_unsubscribe: if *from == "hello@thebrowser.com" {
                    "<mailto:unsubscribe@thebrowser.com?subject=unsubscribe>".into()
                } else {
                    String::new().into()
                },
                one_click: false,
                pending: false,
                reply_to: String::new().into(),
                inline: Default::default(),
                answered: i == 2,
                forwarded: false,
                mdn_sent: false,
                partial: false,
                extra: None,
            };
            // One sample message copies others, to show Cc and Reply All.
            if i == 2 {
                m.set_cc("Daniel Kim <daniel@example.com>, Emma Wilson <emma@example.com>");
            }
            m
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// What's typed for an Exchange server: a whole EWS address, or a name.
    #[test]
    fn exchange_servers_are_addresses_or_names() {
        let mut a = Service::Exchange.account("qa@corp.example").unwrap();
        assert_eq!(
            (a.provider, a.incoming_host.as_str(), a.incoming_port),
            (Provider::Ews, "mail.corp.example", 443)
        );
        a.set_ews_server("https://owa.corp.example:8443/EWS/Exchange.asmx");
        assert_eq!(a.ews_url, "https://owa.corp.example:8443/EWS/Exchange.asmx");
        assert_eq!(
            (
                a.incoming_host.as_str(),
                a.incoming_port,
                a.smtp_host.as_str()
            ),
            ("owa.corp.example", 8443, "owa.corp.example")
        );
        assert_eq!(
            a.ews_endpoint(),
            "https://owa.corp.example:8443/EWS/Exchange.asmx"
        );
        a.set_ews_server("exchange.corp.example/");
        assert!(a.ews_url.is_empty());
        a.incoming_port = 443;
        assert_eq!(
            a.ews_endpoint(),
            "https://exchange.corp.example/EWS/Exchange.asmx"
        );
        a.email = "qa@corp.example".into();
        assert!(a.validate().is_ok());
        a.ews_url = "http://plain.example/EWS/Exchange.asmx".into();
        assert!(cfg!(test) || a.validate().is_err());
    }
    /// Where the browser is how a service signs in, Fastmail offers an API
    /// token and Google an app password instead; Microsoft and services
    /// without one, or typed already, offer nothing.
    #[test]
    fn tokens_are_offered_instead_of_the_browser_where_taken() {
        assert_eq!(Service::Fastmail.token_offer(true), Some("API token"));
        assert_eq!(Service::Gmail.token_offer(true), Some("app password"));
        for none in [
            Service::Outlook,
            Service::Pinal,
            Service::ICloud,
            Service::Zoho,
            Service::Proton,
            Service::Tuta,
            Service::Other,
        ] {
            assert_eq!(none.token_offer(true), None, "{none:?}");
        }
        // Without browser sign-in in this build, the token is the only way,
        // not an alternative.
        assert_eq!(Service::Gmail.token_offer(false), None);
    }

    #[test]
    fn single_sign_on_is_for_imap_and_pop3_over_https() {
        let mut a = Account::new(Provider::Imap);
        a.email = "ana@example.edu".into();
        a.incoming_host = "imap.example.edu".into();
        a.smtp_host = "smtp.example.edu".into();
        a.oauth = true;
        // No client id: the identity provider may register Picacho.
        a.sso = Some(Sso {
            issuer: "https://login.example.edu/realms/mail".into(),
            scope: String::new(),
        });
        assert!(a.validate().is_ok());
        a.provider = Provider::Pop3;
        assert!(a.validate().is_ok());
        let mut plain = a.clone();
        plain.sso.as_mut().unwrap().issuer = "http://login.example.edu".into();
        assert!(plain.validate().is_err());
        let mut both = a.clone();
        both.kerberos = true;
        assert!(both.validate().is_err());
        let mut no_browser = a.clone();
        no_browser.oauth = false;
        assert!(no_browser.validate().is_err());
        // Without single sign-on, IMAP still can't use browser sign-in.
        let mut none = a.clone();
        none.sso = None;
        assert!(none.validate().is_err());
    }
    #[test]
    fn exchange_signs_in_through_entra_for_its_own_server() {
        let mut a = Service::Exchange.account("ana@corp.example").unwrap();
        a.oauth = true;
        a.client_id = "app".into();
        a.sso = Some(Sso {
            issuer: "https://login.microsoftonline.com/tenant/v2.0".into(),
            scope: String::new(),
        });
        // The token is for the server (guessed as mail.domain), which must
        // be known first.
        assert_eq!(
            a.sso_scope(),
            "https://mail.corp.example/EWS.AccessAsUser.All"
        );
        a.incoming_host.clear();
        assert!(a.validate().is_err());
        a.set_ews_server("mail.corp.example");
        assert!(a.validate().is_ok());
        assert_eq!(
            a.sso_scope(),
            "https://mail.corp.example/EWS.AccessAsUser.All"
        );
        a.set_ews_server("https://webmail.corp.example/EWS/Exchange.asmx");
        assert_eq!(
            a.sso_scope(),
            "https://webmail.corp.example/EWS.AccessAsUser.All"
        );
        // A scope the account names is used as given.
        a.sso.as_mut().unwrap().scope = "https://other.example/EWS.AccessAsUser.All".into();
        assert_eq!(a.sso_scope(), "https://other.example/EWS.AccessAsUser.All");
    }
    #[test]
    fn basic_sign_in_is_only_for_exchange_password_accounts() {
        let mut a = Service::Exchange.account("ana@corp.example").unwrap();
        a.ews_basic = true;
        assert!(a.validate().is_ok());
        let mut kerberos = a.clone();
        kerberos.kerberos = true;
        assert!(kerberos.validate().is_err());
        let mut imap = Account::new(Provider::Imap);
        imap.email = "ana@example.com".into();
        imap.incoming_host = "mail.example.com".into();
        imap.smtp_host = "mail.example.com".into();
        imap.ews_basic = true;
        assert!(imap.validate().is_err());
        // Saved accounts from before read without it, and it stays off.
        let old: Account = serde_json::from_str(
            &serde_json::to_string(&Service::Exchange.account("ana@corp.example").unwrap())
                .unwrap(),
        )
        .unwrap();
        assert!(!old.ews_basic);
        assert!(!serde_json::to_string(&old).unwrap().contains("ews_basic"));
    }
    #[test]
    fn kerberos_is_only_for_imap_and_pop3_password_accounts() {
        let mut a = Account::new(Provider::Imap);
        a.email = "ana@example.com".into();
        a.incoming_host = "mail.example.com".into();
        a.smtp_host = "mail.example.com".into();
        a.kerberos = true;
        assert!(a.validate().is_ok());
        a.provider = Provider::Pop3;
        assert!(a.validate().is_ok());
        a.provider = Provider::Jmap;
        assert!(a.validate().is_err());
        let mut g = Account::new(Provider::Gmail);
        g.email = "ana@gmail.com".into();
        g.kerberos = true;
        assert!(g.validate().is_err());
        // Saved accounts from before read without it.
        let old: Account =
            serde_json::from_str(&serde_json::to_string(&Account::new(Provider::Imap)).unwrap())
                .unwrap();
        assert!(!old.kerberos);
        assert!(!serde_json::to_string(&old).unwrap().contains("kerberos"));
    }

    use super::*;

    /// A message with every field set, as the cache stores it.
    fn full_mail_json() -> &'static str {
        r#"{"id":"a:INBOX:1:7","account":"a","folder":"Inbox","remote_folder":"INBOX","uid":7,"from":"ana@example.com","sender":"Ana","to":"bo@example.com","cc":"cy@example.com","reply_to":"list@example.com","subject":"Plans","snippet":"Lunch?","date":1700000000,"unread":true,"starred":true,"size":1234,"body":"Lunch? Bo","html":"<p>Lunch?</p>","attachments":[{"name":"a.pdf","size":10,"mime":"application/pdf","part":2,"section":"2","encoding":"base64"}],"message_id":"<m@x>","references":"<r@x>","has_attachments":true,"gmail_id":42,"list_unsubscribe":"<https://x/u>","one_click":true,"labels":["Work"],"answered":true,"forwarded":true,"thread_id":"gm:9","saved":1700000001,"receipt_to":"ana@example.com","mdn_sent":true,"partial":true}"#
    }
    /// Old and new keep the cache's format exactly: a stored message reads
    /// back and writes out the same, and an empty one stays minimal.
    #[test]
    fn mail_keeps_the_cache_format() {
        let full: Mail = serde_json::from_str(full_mail_json()).unwrap();
        assert_eq!(serde_json::to_string(&full).unwrap(), full_mail_json());
        assert_eq!(
            serde_json::to_string(&Mail::default()).unwrap(),
            r#"{"id":"","account":"","folder":"Inbox","remote_folder":"","uid":0,"from":"","sender":"","to":"","cc":"","subject":"","snippet":"","date":0,"unread":false,"starred":false,"size":0,"body":null,"html":null,"attachments":[],"message_id":"","has_attachments":false}"#
        );
    }

    /// What the store's rows keep: the message as JSON without its text,
    /// as `json_remove(…,'$.body','$.html')` left it.
    #[test]
    fn metadata_json_leaves_the_text_out() {
        let m = Mail {
            subject: "Hi".into(),
            body: "a long text".into(),
            html: "<p>a long text</p>".into(),
            ..Mail::default()
        };
        let mut whole: serde_json::Value = serde_json::to_value(&m).unwrap();
        let object = whole.as_object_mut().unwrap();
        object.remove("body");
        object.remove("html");
        let meta: serde_json::Value = serde_json::from_str(&m.metadata_json().unwrap()).unwrap();
        assert_eq!(meta, whole);
        let back: Mail = serde_json::from_str(&m.metadata_json().unwrap()).unwrap();
        assert_eq!(
            (
                back.subject.as_str(),
                back.body.into_option(),
                back.html.into_option()
            ),
            ("Hi", None, None)
        );
    }

    /// A mailing list's identity and links are kept (by name, the kind as
    /// a word), and mail cached before them reads and writes as it did.
    #[test]
    fn list_headers_are_kept_in_the_cache() {
        use crate::manage::list_headers::{ListLink, ListLinkKind};
        let old: Mail = serde_json::from_str(full_mail_json()).unwrap();
        assert_eq!(old.list_id(), "");
        assert!(old.list_links().is_empty());
        let mut m = old.clone();
        m.set_list_id("users.example.org");
        m.set_list_links(vec![ListLink {
            kind: ListLinkKind::Archive,
            uri: "https://example.org/archive".into(),
        }]);
        let json = serde_json::to_string(&m).unwrap();
        assert!(
            json.contains(r#""list_id":"users.example.org","list_links":[{"kind":"Archive","uri":"https://example.org/archive"}]"#),
            "{json}"
        );
        let back: Mail = serde_json::from_str(&json).unwrap();
        assert_eq!(back.list_id(), "users.example.org");
        assert_eq!(back.list_links(), m.list_links());
        assert_eq!(serde_json::to_string(&back).unwrap(), json);
        let mut archived = back.clone();
        archived.set_archived_at("https://example.org/msg/1");
        let json = serde_json::to_string(&archived).unwrap();
        assert!(
            json.contains(r#""archived_at":"https://example.org/msg/1""#),
            "{json}"
        );
        let back: Mail = serde_json::from_str(&json).unwrap();
        assert_eq!(back.archived_at(), "https://example.org/msg/1");
        let mut multilingual = back.clone();
        multilingual.set_languages(vec![
            LanguageVersion {
                tag: "en".into(),
                translation: "original".into(),
                shown: true,
            },
            LanguageVersion {
                tag: "es".into(),
                ..LanguageVersion::default()
            },
        ]);
        let json = serde_json::to_string(&multilingual).unwrap();
        assert!(
            json.contains(
                r#""languages":[{"tag":"en","translation":"original","shown":true},{"tag":"es"}]"#
            ),
            "{json}"
        );
        let back: Mail = serde_json::from_str(&json).unwrap();
        assert_eq!(back.languages(), multilingual.languages());
    }
    /// RFC 9219's verdict at delivery and when the server last checked
    /// are kept with the message, and mail cached before reads as it did.
    #[test]
    fn smime_verdicts_at_delivery_are_kept_in_the_cache() {
        let old: Mail = serde_json::from_str(full_mail_json()).unwrap();
        assert_eq!(old.smime_at_delivery(), ("", 0));
        let mut m = old.clone();
        m.set_smime_at_delivery("signed/verified", 1_790_000_000);
        let json = serde_json::to_string(&m).unwrap();
        let back: Mail = serde_json::from_str(&json).unwrap();
        assert_eq!(back.smime_at_delivery(), ("signed/verified", 1_790_000_000));
        // A status alone, then nothing: the message is as it was.
        m.set_smime_at_delivery("signed\t9", 0);
        assert_eq!(m.smime_at_delivery(), ("signed9", 0));
        m.set_smime_at_delivery("", 0);
        assert_eq!(
            serde_json::to_string(&m).unwrap(),
            serde_json::to_string(&old).unwrap()
        );
    }
    /// Accounts saved before Proton's event pace was a setting keep the
    /// pace they had: about every 30 seconds.
    #[test]
    fn sync_settings_saved_before_the_proton_pace_ask_every_30_seconds() {
        let old: SyncSettings = serde_json::from_str(
            r#"{"days":0,"refresh_minutes":5,"notify":true,"offline_days":30}"#,
        )
        .unwrap();
        assert_eq!(old.proton_events_seconds, 30);
        assert_eq!(old, SyncSettings::default());
        // Attachments aren't downloaded ahead of time unless asked for.
        assert!(!old.offline_attachments);
    }

    #[test]
    fn inline_parts_match_their_cid_addresses() {
        let mut parts = InlineParts::default();
        assert!(parts.insert(" <Scan 1@USPS.com> ", vec![1, 2, 3]));
        // Brackets, case and percent-encoding don't matter (RFC 2392).
        assert_eq!(
            parts.get("cid:scan%201@usps.com").as_deref(),
            Some(&vec![1, 2, 3])
        );
        assert_eq!(
            parts.get("CID:Scan 1@USPS.com").as_deref(),
            Some(&vec![1, 2, 3])
        );
        assert!(parts.get("cid:other@usps.com").is_none());
        assert!(parts.get("https://usps.com/scan 1").is_none());
        assert!(!parts.insert("<>", vec![1]), "an empty id names nothing");
        // A message can't hold more than the limit in memory.
        assert!(!parts.insert("<big>", vec![0; InlineParts::MAX_BYTES]));
        assert!(InlineParts::wanted_by("<img src=\"CID:x\">"));
        assert!(!InlineParts::wanted_by("<img src=\"https://x\">"));
    }
}
