//! Proton Pass's vaults and their items beyond aliases (Settings → the
//! account → Proton Pass): logins, notes, cards, identities, SSH keys,
//! Wi-Fi networks and custom items, decrypted here with the account's keys
//! by the same Vault Client as the aliases (`aliases.rs`), read and shown,
//! their secrets copied, their attached files downloaded; logins and notes
//! made, any item's fields, title and note changed (`Field::key` names
//! where each lives, so the rest of the item stays as it was), any item
//! moved to Pass's trash. A login's one-time code is worked out here from
//! its TOTP secret (RFC 6238).
//!
//! What's decrypted stays in memory: the client keeps the items it opened
//! for the session, and nothing of them is written to disk but a file the
//! person saves.
use super::{Passed, Session, block_on, proton_id};
use anyhow::{Context, Result, ensure};
use protected_email_bridge::pass::{
    OpenItem,
    content::{
        AutofillUrl, CustomSection, ExtraField, ExtraValue, Identity, Item, ItemContent, Login,
        TextField, Timestamp, TimestampField,
    },
    files,
    items::item_state,
};
use zeroize::Zeroizing;

/// The most items listed.
pub const MAX_ITEMS: usize = 10_000;
/// The longest title, note and field Picacho writes, in bytes.
const MAX_TITLE: usize = 1024;
const MAX_NOTE: usize = 64 * 1024;
const MAX_FIELD: usize = 16 * 1024;
/// The most addresses a login is saved with.
const MAX_URLS: usize = 32;
/// The most files listed for an item, and the largest downloaded (Pass's
/// own limit is 100 MB).
const MAX_FILES: usize = 100;
pub const MAX_FILE: u64 = 100 * 1024 * 1024;

/// What kind of item it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Login,
    Note,
    Card,
    Identity,
    Alias,
    SshKey,
    Wifi,
    Custom,
    Other,
}
impl Kind {
    fn of(content: &ItemContent) -> Self {
        match content {
            ItemContent::Login(_) => Kind::Login,
            ItemContent::Note(_) => Kind::Note,
            ItemContent::CreditCard(_) => Kind::Card,
            ItemContent::Identity(_) => Kind::Identity,
            ItemContent::Alias(_) => Kind::Alias,
            ItemContent::SshKey(_) => Kind::SshKey,
            ItemContent::Wifi(_) => Kind::Wifi,
            ItemContent::Custom(_) => Kind::Custom,
            ItemContent::None => Kind::Other,
        }
    }
}

/// A vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vault {
    pub id: String,
    pub name: String,
    pub writable: bool,
}

/// An item as listed: no secrets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub vault: String,
    pub id: String,
    pub kind: Kind,
    pub title: String,
    /// What tells it apart: a login's user name or address, a card's
    /// holder, an identity's name.
    pub subtitle: String,
    pub pinned: bool,
    pub modified: i64,
}

/// One field of an item: its name, its value, whether it's a secret
/// (hidden until shown), and where it lives (`None`: shown only).
#[derive(Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub value: Zeroizing<String>,
    pub secret: bool,
    pub key: Option<String>,
}
impl std::fmt::Debug for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Field")
            .field("name", &self.name)
            .field("secret", &self.secret)
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

/// A file attached to an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attached {
    pub id: String,
    pub name: String,
    pub size: u64,
}

/// An item opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub listed: Listed,
    pub fields: Vec<Field>,
    pub note: Zeroizing<String>,
    pub urls: Vec<String>,
    /// A login's TOTP secret or `otpauth://` address, for its code.
    pub totp: Option<Zeroizing<String>>,
    pub files: Vec<Attached>,
    /// Its content format is one Picacho writes back whole.
    pub editable: bool,
}

/// What a save changes: the title, the note, each field by its key, and
/// for a login its web addresses. A new item's kind is `new`.
#[derive(Default)]
pub struct Edit {
    pub title: String,
    pub note: Zeroizing<String>,
    pub fields: Vec<(String, Zeroizing<String>)>,
    pub urls: Option<Vec<String>>,
}

/// The keys of a new login's fields, in order: user name, email, password.
pub const LOGIN_KEYS: [&str; 3] = ["login.username", "login.email", "login.password"];

fn keyed(name: &str, value: &str, secret: bool, key: Option<String>) -> Option<Field> {
    (!value.trim().is_empty()).then(|| Field {
        name: name.to_owned(),
        value: Zeroizing::new(value.to_owned()),
        secret,
        key,
    })
}

fn extra_fields(fields: &[ExtraField], prefix: &str) -> Vec<Field> {
    fields
        .iter()
        .enumerate()
        .filter_map(|(i, f)| {
            let key = Some(format!("{prefix}.{i}"));
            match &f.value {
                ExtraValue::Text(t) => keyed(&f.field_name, &t.content, false, key),
                ExtraValue::Hidden(t) => keyed(&f.field_name, &t.content, true, key),
                ExtraValue::Totp(t) => keyed(&f.field_name, &t.uri, true, key),
                ExtraValue::Timestamp(t) => t.timestamp.as_ref().and_then(|ts| {
                    let day = chrono::DateTime::from_timestamp(ts.seconds, 0)?
                        .format("%Y-%m-%d")
                        .to_string();
                    keyed(&f.field_name, &day, false, key)
                }),
                ExtraValue::None => None,
            }
        })
        .collect()
}

fn sections(sections: &[CustomSection], prefix: &str) -> Vec<Field> {
    sections
        .iter()
        .enumerate()
        .flat_map(|(s, section)| extra_fields(&section.fields, &format!("{prefix}.{s}")))
        .collect()
}

fn subtitle(content: &ItemContent) -> String {
    match content {
        ItemContent::Login(l) => [&l.username, &l.email]
            .into_iter()
            .find(|s| !s.trim().is_empty())
            .cloned()
            .unwrap_or_default(),
        ItemContent::CreditCard(c) => c.cardholder_name.clone(),
        ItemContent::Identity(i) => i.full_name.clone(),
        ItemContent::Wifi(w) => w.ssid.clone(),
        _ => String::new(),
    }
}

fn listed(vault: &str, it: &OpenItem) -> Listed {
    Listed {
        vault: vault.to_owned(),
        id: it.revision.item_id.clone(),
        kind: Kind::of(it.content.kind()),
        title: it.content.name().to_owned(),
        subtitle: subtitle(it.content.kind()),
        pinned: it.revision.pinned,
        modified: it.revision.modify_time,
    }
}

/// An identity's plain fields: (key, label, secret).
fn identity_fields() -> [(&'static str, &'static str, bool); 16] {
    [
        (
            "identity.full_name",
            t!("sync-proton-pass-full-name"),
            false,
        ),
        ("identity.email", t!("sync-proton-pass-email"), false),
        ("identity.phone_number", t!("sync-proton-pass-phone"), false),
        (
            "identity.birthdate",
            t!("sync-proton-pass-birthdate"),
            false,
        ),
        (
            "identity.organization",
            t!("sync-proton-pass-organization"),
            false,
        ),
        (
            "identity.street_address",
            t!("sync-proton-pass-address"),
            false,
        ),
        (
            "identity.zip_or_postal_code",
            t!("sync-proton-pass-postal-code"),
            false,
        ),
        ("identity.city", t!("sync-proton-pass-city"), false),
        (
            "identity.state_or_province",
            t!("sync-proton-pass-region"),
            false,
        ),
        (
            "identity.country_or_region",
            t!("sync-proton-pass-country"),
            false,
        ),
        ("identity.company", t!("sync-proton-pass-company"), false),
        (
            "identity.job_title",
            t!("sync-proton-pass-job-title"),
            false,
        ),
        ("identity.website", t!("sync-proton-pass-website"), false),
        (
            "identity.social_security_number",
            t!("sync-proton-pass-social-security"),
            true,
        ),
        (
            "identity.passport_number",
            t!("sync-proton-pass-passport"),
            true,
        ),
        (
            "identity.license_number",
            t!("sync-proton-pass-license"),
            true,
        ),
    ]
}

fn identity_slot<'a>(i: &'a mut Identity, key: &str) -> Option<&'a mut String> {
    Some(match key {
        "identity.full_name" => &mut i.full_name,
        "identity.email" => &mut i.email,
        "identity.phone_number" => &mut i.phone_number,
        "identity.birthdate" => &mut i.birthdate,
        "identity.organization" => &mut i.organization,
        "identity.street_address" => &mut i.street_address,
        "identity.zip_or_postal_code" => &mut i.zip_or_postal_code,
        "identity.city" => &mut i.city,
        "identity.state_or_province" => &mut i.state_or_province,
        "identity.country_or_region" => &mut i.country_or_region,
        "identity.company" => &mut i.company,
        "identity.job_title" => &mut i.job_title,
        "identity.website" => &mut i.website,
        "identity.social_security_number" => &mut i.social_security_number,
        "identity.passport_number" => &mut i.passport_number,
        "identity.license_number" => &mut i.license_number,
        _ => return None,
    })
}

/// The fields an item shows, by kind; labels in the person's language.
/// Every field is listed with its key, even empty ones a kind always has,
/// so they can be filled in; `shown` leaves the empty ones out.
fn all_fields(it: &OpenItem) -> Vec<Field> {
    let mut fields: Vec<Field> = Vec::new();
    let mut fixed = |name: &str, value: &str, secret: bool, key: &str| {
        fields.push(Field {
            name: name.to_owned(),
            value: Zeroizing::new(value.to_owned()),
            secret,
            key: Some(key.to_owned()),
        });
    };
    match it.content.kind() {
        ItemContent::Login(l) => {
            fixed(
                t!("sync-proton-pass-username"),
                &l.username,
                false,
                LOGIN_KEYS[0],
            );
            fixed(t!("sync-proton-pass-email"), &l.email, false, LOGIN_KEYS[1]);
            fixed(
                t!("sync-proton-pass-password"),
                &l.password,
                true,
                LOGIN_KEYS[2],
            );
            fixed(t!("sync-proton-pass-totp"), &l.totp_uri, true, "login.totp");
            if !l.passkeys.is_empty() {
                let sites: Vec<&str> = l.passkeys.iter().map(|p| p.domain.as_str()).collect();
                fields.extend(keyed(
                    t!("sync-proton-pass-passkeys"),
                    &sites.join(", "),
                    false,
                    None,
                ));
            }
        }
        ItemContent::CreditCard(c) => {
            fixed(
                t!("sync-proton-pass-cardholder"),
                &c.cardholder_name,
                false,
                "card.holder",
            );
            fixed(
                t!("sync-proton-pass-card-number"),
                &c.number,
                true,
                "card.number",
            );
            fixed(
                t!("sync-proton-pass-expires"),
                &c.expiration_date,
                false,
                "card.expires",
            );
            fixed(
                t!("sync-proton-pass-security-code"),
                &c.verification_number,
                true,
                "card.code",
            );
            fixed(t!("sync-proton-pass-pin"), &c.pin, true, "card.pin");
        }
        ItemContent::Identity(i) => {
            let mut copy = i.clone();
            for (key, name, secret) in identity_fields() {
                let value = identity_slot(&mut copy, key).cloned().unwrap_or_default();
                fixed(name, &value, secret, key);
            }
            for (prefix, extra) in [
                ("identity.personal", &i.extra_personal_details),
                ("identity.addr", &i.extra_address_details),
                ("identity.contact", &i.extra_contact_details),
                ("identity.work", &i.extra_work_details),
            ] {
                fields.extend(extra_fields(extra, prefix));
            }
            fields.extend(sections(&i.extra_sections, "section"));
        }
        ItemContent::SshKey(k) => {
            fixed(
                t!("sync-proton-pass-public-key"),
                &k.public_key,
                false,
                "ssh.public",
            );
            fixed(
                t!("sync-proton-pass-private-key"),
                &k.private_key,
                true,
                "ssh.private",
            );
            fields.extend(sections(&k.sections, "section"));
        }
        ItemContent::Wifi(w) => {
            fixed(t!("sync-proton-pass-network"), &w.ssid, false, "wifi.ssid");
            fixed(
                t!("sync-proton-pass-password"),
                &w.password,
                true,
                "wifi.password",
            );
            fields.extend(sections(&w.sections, "section"));
        }
        ItemContent::Custom(c) => {
            fields.extend(sections(&c.sections, "section"));
        }
        ItemContent::Alias(_) => {
            if let Some(email) = it.revision.alias_email.as_deref() {
                fields.extend(keyed(t!("sync-proton-pass-alias"), email, false, None));
            }
        }
        ItemContent::Note(_) | ItemContent::None => {}
    }
    fields.extend(extra_fields(&it.content.extra_fields, "extra"));
    fields
}

/// An item opened, its fields as `all_fields` gives them.
pub fn opened(vault: &str, it: &OpenItem) -> Opened {
    let urls = match it.content.kind() {
        ItemContent::Login(l) => l
            .effective_urls()
            .into_iter()
            .map(|u| u.url)
            .filter(|u| !u.trim().is_empty())
            .take(MAX_URLS)
            .collect(),
        _ => Vec::new(),
    };
    let totp = match it.content.kind() {
        ItemContent::Login(l) => Some(l.totp_uri.trim())
            .filter(|t| !t.is_empty())
            .map(|t| Zeroizing::new(t.to_owned())),
        _ => None,
    };
    let note = it
        .content
        .metadata
        .as_ref()
        .map(|m| m.note.clone())
        .unwrap_or_default();
    Opened {
        listed: listed(vault, it),
        fields: all_fields(it),
        note: Zeroizing::new(note),
        urls,
        totp,
        files: Vec::new(),
        editable: protected_email_bridge::pass::items::rewritable(
            it.revision.content_format_version,
        ) && !matches!(it.content.kind(), ItemContent::Alias(_) | ItemContent::None),
    }
}

impl Opened {
    /// The fields with something in them, for reading.
    pub fn shown(&self) -> impl Iterator<Item = (usize, &Field)> {
        self.fields
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.value.trim().is_empty())
    }
}

/// The base32 secret of a TOTP field (`otpauth://…?secret=` or bare), with
/// its digits and period (6 and 30 unless it says).
fn totp_parameters(totp: &str) -> Option<(Vec<u8>, u32, u64)> {
    let (secret, digits, period) = if totp.trim().starts_with("otpauth://") {
        let url = url::Url::parse(totp.trim()).ok()?;
        let mut secret = None;
        let (mut digits, mut period) = (6, 30);
        for (k, v) in url.query_pairs() {
            match k.as_ref() {
                "secret" => secret = Some(v.into_owned()),
                "digits" => digits = v.parse().ok()?,
                "period" => period = v.parse().ok()?,
                "algorithm" if !v.eq_ignore_ascii_case("SHA1") => return None,
                _ => {}
            }
        }
        (secret?, digits, period)
    } else {
        (totp.to_owned(), 6, 30)
    };
    let clean: String = secret
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let key = protected_email_bridge::mobile::transport::base32_decode(&clean)?;
    ((6..=8).contains(&digits) && (1..=300).contains(&period) && !key.is_empty())
        .then_some((key, digits, period))
}

/// A login's one-time code at `now` (RFC 6238, SHA-1), and the seconds it
/// still holds.
pub fn totp_code(totp: &str, now: i64) -> Option<(String, u64)> {
    use hmac::Mac as _;
    let (key, digits, period) = totp_parameters(totp)?;
    let now = u64::try_from(now).ok()?;
    let counter = now / period;
    let mut mac = <hmac::Hmac<sha1::Sha1> as hmac::KeyInit>::new_from_slice(&key).ok()?;
    mac.update(&counter.to_be_bytes());
    let hash = mac.finalize().into_bytes();
    let offset = usize::from(hash[hash.len() - 1] & 0x0f);
    let bin = u32::from_be_bytes([
        hash[offset] & 0x7f,
        hash[offset + 1],
        hash[offset + 2],
        hash[offset + 3],
    ]);
    let code = bin % 10u32.pow(digits);
    Some((
        format!("{code:0width$}", width = digits as usize),
        period - now % period,
    ))
}

fn bounded(text: &str, most: usize) -> Result<String> {
    ensure!(text.len() <= most, t!("sync-proton-pass-too-long"));
    Ok(text.to_owned())
}

/// A web address as Pass keeps it: `https://` added where it has no
/// scheme; only http(s).
fn web_address(url: &str) -> Option<String> {
    let url = url.trim();
    if url.is_empty() || url.len() > MAX_FIELD {
        return None;
    }
    let with_scheme = if url.contains("://") {
        url.to_owned()
    } else {
        format!("https://{url}")
    };
    let parsed = url::Url::parse(&with_scheme).ok()?;
    matches!(parsed.scheme(), "https" | "http")
        .then(|| parsed.host_str().is_some())
        .filter(|h| *h)
        .map(|_| with_scheme)
}

/// `value` written into the custom field `f`, keeping its kind; a date as
/// `YYYY-MM-DD`.
fn set_extra(f: &mut ExtraField, value: &str) -> Result<()> {
    match &mut f.value {
        ExtraValue::Text(t) | ExtraValue::Hidden(t) => t.content = value.to_owned(),
        ExtraValue::Totp(t) => t.uri = value.to_owned(),
        ExtraValue::Timestamp(t) => {
            let day = chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
                .ok()
                .and_then(|d| d.and_hms_opt(0, 0, 0))
                .with_context(|| t!("sync-proton-pass-bad-date"))?;
            *t = TimestampField {
                timestamp: Some(Timestamp {
                    seconds: day.and_utc().timestamp(),
                    ..Default::default()
                }),
                ..Default::default()
            };
        }
        ExtraValue::None => {
            f.value = ExtraValue::Text(TextField {
                content: value.to_owned(),
                ..Default::default()
            })
        }
    }
    Ok(())
}

/// The custom field at `rest` (`"<index>"`) of `fields`.
fn extra_at<'a>(fields: &'a mut [ExtraField], rest: &str) -> Option<&'a mut ExtraField> {
    fields.get_mut(rest.parse::<usize>().ok()?)
}

/// The custom field at `rest` (`"<section>.<index>"`) of `sections`.
fn section_at<'a>(sections: &'a mut [CustomSection], rest: &str) -> Option<&'a mut ExtraField> {
    let (s, f) = rest.split_once('.')?;
    sections
        .get_mut(s.parse::<usize>().ok()?)?
        .fields
        .get_mut(f.parse::<usize>().ok()?)
}

/// Writes `value` where `key` says in `item`.
fn set_field(item: &mut Item, key: &str, value: &str) -> Result<()> {
    let value = bounded(value, MAX_FIELD)?;
    let unknown = || anyhow::anyhow!(t!("sync-proton-pass-change-in-pass"));
    if let Some(rest) = key.strip_prefix("extra.") {
        return set_extra(
            extra_at(&mut item.extra_fields, rest).ok_or_else(unknown)?,
            &value,
        );
    }
    let content = item.content.get_or_insert_with(Default::default);
    match (&mut content.case, key) {
        (ItemContent::Login(l), "login.username") => l.username = value.trim().to_owned(),
        (ItemContent::Login(l), "login.email") => l.email = value.trim().to_owned(),
        (ItemContent::Login(l), "login.password") => l.password = value,
        (ItemContent::Login(l), "login.totp") => l.totp_uri = value.trim().to_owned(),
        (ItemContent::CreditCard(c), "card.holder") => c.cardholder_name = value,
        (ItemContent::CreditCard(c), "card.number") => {
            c.number = value.chars().filter(|ch| !ch.is_whitespace()).collect()
        }
        (ItemContent::CreditCard(c), "card.expires") => c.expiration_date = value.trim().to_owned(),
        (ItemContent::CreditCard(c), "card.code") => {
            c.verification_number = value.trim().to_owned()
        }
        (ItemContent::CreditCard(c), "card.pin") => c.pin = value.trim().to_owned(),
        (ItemContent::SshKey(k), "ssh.public") => k.public_key = value,
        (ItemContent::SshKey(k), "ssh.private") => k.private_key = value,
        (ItemContent::Wifi(w), "wifi.ssid") => w.ssid = value,
        (ItemContent::Wifi(w), "wifi.password") => w.password = value,
        (ItemContent::Identity(i), key) => {
            let extra = |name: &str| key.strip_prefix(name);
            if let Some(slot) = identity_slot(i, key) {
                *slot = value;
            } else if let Some(rest) = extra("identity.personal.") {
                set_extra(
                    extra_at(&mut i.extra_personal_details, rest).ok_or_else(unknown)?,
                    &value,
                )?;
            } else if let Some(rest) = extra("identity.addr.") {
                set_extra(
                    extra_at(&mut i.extra_address_details, rest).ok_or_else(unknown)?,
                    &value,
                )?;
            } else if let Some(rest) = extra("identity.contact.") {
                set_extra(
                    extra_at(&mut i.extra_contact_details, rest).ok_or_else(unknown)?,
                    &value,
                )?;
            } else if let Some(rest) = extra("identity.work.") {
                set_extra(
                    extra_at(&mut i.extra_work_details, rest).ok_or_else(unknown)?,
                    &value,
                )?;
            } else if let Some(rest) = extra("section.") {
                set_extra(
                    section_at(&mut i.extra_sections, rest).ok_or_else(unknown)?,
                    &value,
                )?;
            } else {
                return Err(unknown());
            }
        }
        (ItemContent::SshKey(k), key) if key.starts_with("section.") => set_extra(
            section_at(&mut k.sections, &key[8..]).ok_or_else(unknown)?,
            &value,
        )?,
        (ItemContent::Wifi(w), key) if key.starts_with("section.") => set_extra(
            section_at(&mut w.sections, &key[8..]).ok_or_else(unknown)?,
            &value,
        )?,
        (ItemContent::Custom(c), key) if key.starts_with("section.") => set_extra(
            section_at(&mut c.sections, &key[8..]).ok_or_else(unknown)?,
            &value,
        )?,
        _ => return Err(unknown()),
    }
    Ok(())
}

/// `edit` applied to `item`, keeping all it has besides.
fn applied(mut item: Item, edit: &Edit) -> Result<Item> {
    let title = bounded(edit.title.trim(), MAX_TITLE)?;
    ensure!(!title.is_empty(), t!("sync-proton-pass-needs-title"));
    let note = bounded(&edit.note, MAX_NOTE)?;
    let meta = item.metadata.get_or_insert_with(Default::default);
    meta.name = title;
    meta.note = note;
    for (key, value) in &edit.fields {
        set_field(&mut item, key, value)?;
    }
    if let Some(urls) = &edit.urls
        && let Some(ItemContent::Login(login)) = item.content.as_mut().map(|c| &mut c.case)
    {
        let urls: Vec<AutofillUrl> = urls
            .iter()
            .filter_map(|u| web_address(u))
            .take(MAX_URLS)
            .map(|url| AutofillUrl {
                url,
                ..Default::default()
            })
            .collect();
        login.set_urls(urls);
    }
    Ok(item)
}

/// A TOTP field's value Pass takes: an `otpauth://` address or a base32
/// secret, checked as a code is worked out from it.
fn check_totp(edit: &Edit) -> Result<()> {
    for (key, value) in &edit.fields {
        if key == "login.totp" && !value.trim().is_empty() {
            ensure!(
                totp_parameters(value).is_some(),
                t!("sync-proton-pass-bad-totp")
            );
        }
    }
    Ok(())
}

impl Session {
    /// Every vault and its items (trashed ones left out), read again from
    /// Pass's change log.
    pub fn pass_items(&self) -> Result<(Vec<Vault>, Vec<Listed>)> {
        let vc = self.vault_client()?;
        self.pass_register()?;
        let address = self
            .ctx
            .primary_address()
            .with_context(|| t!("sync-proton-this-proton-account-has-no-address"))?;
        block_on(vc.poll(&address.id)).passed()?;
        Ok(vc.with_state(|s| {
            let vaults: Vec<Vault> = s
                .shares
                .values()
                .filter(|o| o.share.is_vault() && proton_id(&o.share.share_id))
                .map(|o| Vault {
                    id: o.share.share_id.clone(),
                    name: o
                        .content
                        .as_ref()
                        .map(|c| c.name.clone())
                        .filter(|n| !n.trim().is_empty())
                        .unwrap_or_else(|| t!("sync-proton-pass-vault").to_owned()),
                    writable: o.share.can_write(),
                })
                .collect();
            let mut items: Vec<Listed> = s
                .items
                .iter()
                .filter(|(share, _)| vaults.iter().any(|v| v.id == **share))
                .flat_map(|(share, items)| {
                    items
                        .values()
                        .filter(|it| it.revision.state == item_state::ACTIVE)
                        .map(move |it| listed(share, it))
                })
                .take(MAX_ITEMS)
                .collect();
            items.sort_by(|a, b| {
                b.pinned
                    .cmp(&a.pinned)
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            });
            (vaults, items)
        }))
    }
    fn pass_open(&self, vault: &str, item: &str) -> Result<OpenItem> {
        ensure!(
            proton_id(vault) && proton_id(item),
            t!("sync-proton-pass-no-such-item")
        );
        self.vault_client()?
            .open_item(vault, item)
            .map_err(|_| anyhow::anyhow!(t!("sync-proton-pass-no-such-item")))
    }
    /// The files of an item with their names, and each one's file (for
    /// downloading) and key.
    fn pass_files(
        &self,
        vault: &str,
        item: &str,
    ) -> Result<
        Vec<(
            files::File,
            protected_email_bridge::pass::content::FileMetadata,
        )>,
    > {
        let vc = self.vault_client()?;
        let listed = block_on(files::list(&vc.api, vault, item, false)).passed()?;
        if listed.is_empty() {
            return Ok(Vec::new());
        }
        let keys = block_on(vc.item_key_rotations(vault, item)).passed()?;
        let sealer = vc.sealer();
        Ok(listed
            .into_iter()
            .take(MAX_FILES)
            .filter_map(|f| {
                let key = keys
                    .iter()
                    .find(|(r, _)| *r == f.item_key_rotation)
                    .map(|(_, k)| k)?;
                let (_, metadata) = files::open_file(&f, key, &sealer).ok()?;
                Some((f, metadata))
            })
            .collect())
    }
    /// An item with its fields, secrets and all, and its files' names (kept
    /// in memory only). Files that won't list leave the item still shown.
    pub fn pass_item(&self, vault: &str, item: &str) -> Result<Opened> {
        let mut out = opened(vault, &self.pass_open(vault, item)?);
        out.files = self
            .pass_files(vault, item)
            .unwrap_or_default()
            .into_iter()
            .map(|(f, m)| Attached {
                name: if m.name.trim().is_empty() {
                    f.file_id.clone()
                } else {
                    m.name
                },
                size: u64::try_from(f.size).unwrap_or(0),
                id: f.file_id,
            })
            .collect();
        Ok(out)
    }
    /// A file of an item, decrypted (in memory, for the caller to save).
    pub fn pass_file(&self, vault: &str, item: &str, file: &str) -> Result<Zeroizing<Vec<u8>>> {
        self.pass_open(vault, item)?;
        let (f, _) = self
            .pass_files(vault, item)?
            .into_iter()
            .find(|(f, _)| f.file_id == file)
            .with_context(|| t!("sync-proton-pass-no-such-item"))?;
        ensure!(
            u64::try_from(f.size).unwrap_or(u64::MAX) <= MAX_FILE,
            t!("sync-proton-pass-file-too-large")
        );
        let got = block_on(self.vault_client()?.download_file(vault, item, &f)).passed()?;
        ensure!(
            got.data.len() as u64 <= MAX_FILE,
            t!("sync-proton-pass-file-too-large")
        );
        Ok(Zeroizing::new(got.data))
    }
    /// Makes a login (`login`) or a note in `vault`.
    pub fn pass_create(&self, vault: &str, login: bool, edit: &Edit) -> Result<()> {
        ensure!(proton_id(vault), t!("sync-proton-pass-no-such-item"));
        check_totp(edit)?;
        let vc = self.vault_client()?;
        let kind = if login {
            ItemContent::Login(Login::default())
        } else {
            ItemContent::Note(Default::default())
        };
        let item = applied(Item::new("", "", kind), edit)?;
        block_on(vc.create_item(vault, None, &item)).passed()?;
        Ok(())
    }
    /// Saves an item's changes, keeping the rest of it.
    pub fn pass_update(&self, vault: &str, item: &str, edit: &Edit) -> Result<()> {
        let open = self.pass_open(vault, item)?;
        ensure!(
            protected_email_bridge::pass::items::rewritable(open.revision.content_format_version)
                && !matches!(
                    open.content.kind(),
                    ItemContent::Alias(_) | ItemContent::None
                ),
            t!("sync-proton-pass-change-in-pass")
        );
        check_totp(edit)?;
        let changed = applied(open.content.clone(), edit)?;
        block_on(self.vault_client()?.update_item(vault, item, &changed)).passed()?;
        Ok(())
    }
    /// Moves an item to Pass's trash.
    pub fn pass_trash(&self, vault: &str, item: &str) -> Result<()> {
        let open = self.pass_open(vault, item)?;
        block_on(
            self.vault_client()?
                .trash_items(vault, &[(item.to_owned(), open.revision.revision)]),
        )
        .passed()
    }
}

#[cfg(test)]
#[path = "pass_items_tests.rs"]
mod tests;
