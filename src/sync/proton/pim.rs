//! Proton Contacts, for a Proton account signed in without Bridge: the
//! same session and keys as its mail; and what Proton Calendar's side
//! (`calendar.rs`) shares with it: Proton's API, called with the
//! session's tokens, and the content lines both kinds of cards are made of.
//!
//! Contacts are end-to-end encrypted, kept as parts ("cards") of each
//! vCard: some signed and in the clear (what Proton's servers need: a
//! card's name and addresses), the rest encrypted and signed. A card's
//! parts are encrypted to, and signed with, the account's own (user) key,
//! and read and written by the library's contact-card functions
//! (`mobile::contacts::cards`), which verify each signature. Read, the
//! parts are put together into one vCard; a contact with a part that
//! can't be read or verified is shown by its name and addresses only, and
//! not written back (that would lose the rest). Written, the name, UID and
//! addresses go in the signed part, the rest in the encrypted one.
//!
//! The library has no calls for creating and changing contacts; those are
//! made here with the session's tokens, renewed by the library when Proton
//! refuses them.
//!
//! Contact groups (Proton's labels of type 2) are cards of their own here
//! (`group`, `GROUP_PREFIX` and the label's id): their members are the
//! contacts with an address in the group, as Proton keeps membership per
//! address. Saving one names (or makes) the label and puts every address
//! of each member in it, and takes out those of contacts no longer in it.
use super::{Explained, Session, block_on};
use crate::sync::carddav::{self, Card};
use anyhow::{Context, Result, anyhow, bail, ensure};
use protected_email_bridge::config::limits::mobile as limits;
use protected_email_bridge::mobile::contacts::{self as pcontacts, cards as pcards};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// Picacho's own client for Proton's API, by route: pinned to Proton's
/// keys (`routing::API_TLS_PINS`).
static DIRECT: crate::sync::proxy::KeptClients = crate::sync::proxy::KeptClients::new();
/// Clients to Proton's relays, by relay name, addresses and route.
static RELAYED: std::sync::Mutex<Vec<(String, reqwest::blocking::Client)>> =
    std::sync::Mutex::new(Vec::new());
/// The most relay clients kept.
const MAX_RELAYED: usize = 8;

fn pim_builder() -> reqwest::blocking::ClientBuilder {
    crate::sync::proxy::http_client()
        .timeout(std::time::Duration::from_secs(90))
        .connect_timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .https_only(true)
}

/// The client, base URL and relayed host for a request to `direct` (a base
/// URL at one of Proton's hosts): straight there, or while the session's
/// client is on one of Proton's relays (`session`, its base URL now), to
/// that host's relay with its pins, the host named in `x-pm-doh-host`.
fn pim_client(
    direct: &str,
    session: &str,
) -> Result<(reqwest::blocking::Client, String, Option<String>)> {
    use super::routing;
    if !routing::is_relay(session) {
        let client = crate::sync::proxy::kept_client(&DIRECT, || {
            Ok(pim_builder()
                .tls_backend_preconfigured(routing::pinned_tls(&routing::pins())?)
                .build()?)
        })?;
        return Ok((client, direct.to_owned(), None));
    }
    let mut url = url::Url::parse(direct)?;
    let host = url
        .host_str()
        .map(str::to_ascii_lowercase)
        .context("no host")?;
    let (relay, addrs) = block_on(routing::relay_for(&host))?;
    url.set_host(Some(&relay))?;
    let key = format!(
        "{relay}|{addrs:?}|{:?}",
        crate::sync::proxy::Route::ambient()
    );
    let kept = RELAYED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, c)| c.clone());
    let client = match kept {
        Some(c) => c,
        None => {
            let built = pim_builder()
                .resolve_to_addrs(&relay, &addrs)
                .tls_backend_preconfigured(routing::pinned_tls(&routing::alt_pins())?)
                .build()?;
            let mut relayed = RELAYED.lock().unwrap_or_else(|e| e.into_inner());
            relayed.retain(|(k, _)| !k.starts_with(&format!("{relay}|")));
            if relayed.len() >= MAX_RELAYED {
                relayed.remove(0);
            }
            relayed.push((key, built.clone()));
            built
        }
    };
    Ok((
        client,
        url.as_str().trim_end_matches('/').to_owned(),
        Some(host),
    ))
}

/// The properties of a vCard Proton keeps signed in the clear: who it is,
/// and how mail to them is signed and encrypted (`contact_pgp`), which
/// Proton reads from the signed card alone.
const CARD_SIGNED: &[&str] = &[
    "FN",
    "UID",
    "EMAIL",
    "KEY",
    "X-PM-ENCRYPT",
    "X-PM-ENCRYPT-UNTRUSTED",
    "X-PM-SIGN",
    "X-PM-SCHEME",
    "X-PM-MIMETYPE",
];

/// What a contact group is called here: this and its label's id.
pub const GROUP_PREFIX: &str = "proton-group:";
/// The longest name Proton gives a label, in characters.
pub const MAX_GROUP_NAME: usize = 100;
/// The most contact groups read.
const MAX_GROUPS: usize = 1_000;
/// Contact addresses are read this many a page, at most `MAX_EMAIL_PAGES`.
const EMAILS_PAGE: usize = 1_000;
const MAX_EMAIL_PAGES: usize = 100;
/// Addresses put in (or taken out of) a group a request at a time.
const LABEL_CHUNK: usize = 100;

/// A contact group as a card: its members by their cards' UIDs
/// (`uid_of`, by contact id), those with an address in it.
pub fn group_cards(
    groups: &[pcontacts::ContactGroup],
    emails: &[pcontacts::ContactEmail],
    uid_of: &HashMap<String, String>,
) -> Vec<Card> {
    use sha2::Digest as _;
    groups
        .iter()
        .filter(|g| safe_label(&g.id))
        .take(MAX_GROUPS)
        .map(|g| {
            let mut members: Vec<String> = emails
                .iter()
                .filter(|e| e.label_ids.contains(&g.id))
                .filter_map(|e| uid_of.get(&e.contact_id).cloned())
                .collect();
            members.sort();
            members.dedup();
            let etag = sha2::Sha256::digest(
                format!("{}\n{}\n{}", g.name, g.color, members.join("\n")).as_bytes(),
            )
            .iter()
            .take(8)
            .map(|b| format!("{b:02x}"))
            .collect();
            Card {
                uid: format!("proton-group-{}", g.id),
                name: g.name.chars().take(MAX_GROUP_NAME).collect(),
                group: true,
                members,
                href: format!("{GROUP_PREFIX}{}", g.id),
                etag,
                ..Default::default()
            }
        })
        .collect()
}

/// The addresses to put in label `label` and those to take out of it, so
/// its members are the contacts `wanted` (by contact id): every address of
/// theirs in it, none of anyone else's.
pub fn membership_changes(
    label: &str,
    emails: &[pcontacts::ContactEmail],
    wanted: &HashSet<String>,
) -> (Vec<String>, Vec<String>) {
    let mut add = Vec::new();
    let mut remove = Vec::new();
    for e in emails.iter().filter(|e| safe_label(&e.id)) {
        let has = e.label_ids.iter().any(|l| l == label);
        match (wanted.contains(&e.contact_id), has) {
            (true, false) => add.push(e.id.clone()),
            (false, true) => remove.push(e.id.clone()),
            _ => {}
        }
    }
    (add, remove)
}

/// The contact a group member given by address (`mailto:…`) is: the one
/// with that address (ignoring case), where there is one.
pub fn mailto_contact<'a>(member: &str, emails: &'a [pcontacts::ContactEmail]) -> Option<&'a str> {
    let address = member
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map(|_| member[7..].trim())
        .filter(|a| !a.is_empty())?;
    emails
        .iter()
        .find(|e| e.email.trim().eq_ignore_ascii_case(address) && !e.contact_id.is_empty())
        .map(|e| e.contact_id.as_str())
}

/// Whether a Proton id may go in a path or a body: Proton's are base64url.
fn safe_label(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 512
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '='))
}

/// A group's name as Proton takes it.
fn group_name(name: &str) -> Result<String> {
    let name: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_owned();
    ensure!(!name.is_empty(), t!("sync-proton-group-needs-a-name"));
    ensure!(
        name.chars().count() <= MAX_GROUP_NAME,
        t!(
            "sync-proton-group-name-too-long",
            most = MAX_GROUP_NAME as i64
        )
    );
    Ok(name)
}

/// A colour for a new group, from Proton's palette, the same for a name.
fn group_color(name: &str) -> &'static str {
    let sum = name
        .bytes()
        .fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
    super::spec::ACCENT_COLORS[sum % super::spec::ACCENT_COLORS.len()]
}

pub(super) fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}

/// Content lines, unfolded (RFC 5545 §3.1, RFC 6350 §3.2).
pub(super) fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        match line.strip_prefix([' ', '\t']) {
            Some(rest) if !lines.is_empty() => lines.last_mut().unwrap().push_str(rest),
            _ if line.is_empty() => {}
            _ => lines.push(line.to_owned()),
        }
    }
    lines
}

/// A content line's property name, without its group (`item1.EMAIL`).
pub(super) fn property(line: &str) -> String {
    let head = line.split([':', ';']).next().unwrap_or_default();
    head.rsplit('.').next().unwrap_or(head).to_ascii_uppercase()
}

/// The lines inside the first `component` (its own sub-components
/// included, as an event's alarms).
pub(super) fn inside(text: &str, component: &str) -> Vec<String> {
    let begin = format!("BEGIN:{component}");
    let end = format!("END:{component}");
    let mut out = Vec::new();
    let mut depth = 0usize;
    for line in unfold(text) {
        let upper = line.to_ascii_uppercase();
        if depth == 0 {
            if upper == begin {
                depth = 1;
            }
            continue;
        }
        if upper == end && depth == 1 {
            break;
        }
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            depth -= 1;
        }
        out.push(line);
    }
    out
}

/// Puts the properties of several parts together, each of `once` only
/// from the first part that has it.
pub(super) fn merge(parts: &[Vec<String>], once: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in parts {
        for line in part {
            let name = property(line);
            if once.contains(&name.as_str()) && out.iter().any(|l| property(l) == name) {
                continue;
            }
            out.push(line.clone());
        }
    }
    out
}

/// A vCard's parts put together, as one vCard.
pub fn merged_vcard(parts: &[String]) -> String {
    let lines: Vec<Vec<String>> = parts
        .iter()
        .map(|p| {
            inside(p, "VCARD")
                .into_iter()
                .filter(|l| property(l) != "VERSION")
                .collect()
        })
        .collect();
    let mut out = String::from("BEGIN:VCARD\r\nVERSION:4.0\r\n");
    for line in merge(&lines, &["UID", "FN", "PRODID"]) {
        out.push_str(&line);
        out.push_str("\r\n");
    }
    out.push_str("END:VCARD\r\n");
    out
}

/// A vCard split as Proton keeps it: (signed in the clear, encrypted).
pub fn split_vcard(vcard: &str) -> (String, String) {
    let lines: Vec<String> = inside(vcard, "VCARD")
        .into_iter()
        .filter(|l| property(l) != "VERSION")
        .collect();
    let card = |keep: &dyn Fn(&str) -> bool| {
        let mut out = String::from("BEGIN:VCARD\r\nVERSION:4.0\r\n");
        for line in lines.iter().filter(|l| keep(&property(l))) {
            out.push_str(line);
            out.push_str("\r\n");
        }
        out.push_str("END:VCARD\r\n");
        out
    };
    let signed = card(&|name| CARD_SIGNED.contains(&name));
    // Its UID in both, as Proton's own cards have it.
    let encrypted = card(&|name| !CARD_SIGNED.contains(&name) || name == "UID");
    (signed, encrypted)
}

impl Session {
    /// A call to Proton's API with the session's sign-in, which the library
    /// renews (once) when Proton refuses it. Proton's answer, checked.
    pub(super) fn pim(
        &self,
        method: reqwest::Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
    ) -> Result<Value> {
        let client = &self.ctx.client;
        // Calendar paths under Proton Calendar's own API host, as its web
        // app calls them; the rest under the account's (mail's).
        let base = if path.starts_with("/calendar/") {
            super::spec::CALENDAR_API_BASE_URL.to_owned()
        } else {
            client
                .config()
                .api_base_url
                .trim_end_matches('/')
                .to_owned()
        };
        let (http, base, relayed) = pim_client(&base, &client.base_url())?;
        let url = format!("{base}{path}");
        for attempt in 0..2 {
            let tokens = block_on(client.tokens());
            let mut request = http
                .request(method.clone(), &url)
                .header("x-pm-appversion", client.config().app_version_header())
                .header("x-pm-uid", &tokens.uid)
                .header(reqwest::header::USER_AGENT, crate::sync::USER_AGENT)
                .bearer_auth(&tokens.access_token)
                .query(query);
            if let Some(host) = &relayed {
                request = request.header("x-pm-doh-host", host);
            }
            if let Some(body) = body {
                request = request.json(body);
            }
            let response = request.send().map_err(|e| {
                let why = format!("{e:#}");
                anyhow::Error::new(crate::sync::retry::Unreachable(
                    super::routing::mismatch_said(&why)
                        .unwrap_or_else(|| t!("sync-proton-couldnt-reach-proton", why = why)),
                ))
            })?;
            let status = response.status();
            // Read up to a bound: calendars and contacts answer in pages of
            // a few megabytes at most, and an answer without end was read
            // whole into memory.
            let bytes = crate::sync::public_net::bounded_text(response, 64 * 1024 * 1024)
                .unwrap_or_default();
            let bytes = bytes.as_bytes();
            if status.as_u16() == 401 && attempt == 0 {
                block_on(client.refresh()).explained()?;
                continue;
            }
            let v: Value = serde_json::from_slice(bytes).unwrap_or(Value::Null);
            let code = v["Code"].as_i64().unwrap_or_default();
            if status.is_success() && (code == 1000 || code == 1001) {
                return Ok(v);
            }
            if status.as_u16() == 401 {
                return Err(anyhow!(t!("sync-proton-proton-ended-this-session-sign-in"))
                    .context(crate::manage::status::AccessFailure::Authentication));
            }
            bail!(t!(
                "sync-proton-pim-proton-answered",
                status = status.as_u16(),
                code = code,
                message = text(&v["Error"])
            ));
        }
        unreachable!("the loop returns on its second turn")
    }
    pub(super) fn pim_get(&self, path: &str, query: &[(&str, String)]) -> Result<Value> {
        self.pim(reqwest::Method::GET, path, query, None)
    }

    // ---- Contacts ------------------------------------------------------

    /// Every contact, decrypted and verified. A contact whose version
    /// (`ModifyTime`) is the one in `known` (by `href`) is taken from there,
    /// not read again.
    pub fn contacts(&self, known: &[Card]) -> Result<Vec<Card>> {
        let api = &self.ctx.client;
        let size = limits::CONTACT_SYNC_PAGE_SIZE;
        let listed = block_on(pcontacts::paginate(size, |page| {
            pcontacts::list_contacts(api, page, size, None)
        }))
        .explained()?;
        let mut out = Vec::new();
        let mut uid_of: HashMap<String, String> = HashMap::new();
        for c in listed {
            let href = format!("proton:{}", c.id);
            let version = c.modify_time.to_string();
            if let Some(k) = known.iter().find(|k| k.href == href && k.etag == version) {
                uid_of.insert(c.id.clone(), k.uid.clone());
                out.push(k.clone());
                continue;
            }
            match block_on(pcontacts::get_contact(api, &c.id)) {
                Ok(full) => {
                    let card = self.card_of(&full);
                    uid_of.insert(c.id.clone(), card.uid.clone());
                    out.push(card);
                }
                // Deleted meanwhile (422, code 2501).
                Err(e) if protected_email_bridge::mobile::is_not_found(&e) => {}
                Err(e) => return Err(e).explained(),
            }
        }
        let groups = self.contact_groups()?;
        if !groups.is_empty() {
            let emails = self.contact_emails()?;
            out.extend(group_cards(&groups, &emails, &uid_of));
        }
        Ok(out)
    }

    /// The account's contact groups.
    fn contact_groups(&self) -> Result<Vec<pcontacts::ContactGroup>> {
        let v = self.pim_get("/core/v4/labels", &[("Type", "2".to_owned())])?;
        let list: pcontacts::GroupList =
            serde_json::from_value(v["Labels"].clone()).unwrap_or(pcontacts::GroupList(Vec::new()));
        Ok(list.0.into_iter().take(MAX_GROUPS).collect())
    }

    /// Every address of every contact, with the groups it's in.
    fn contact_emails(&self) -> Result<Vec<pcontacts::ContactEmail>> {
        let mut out = Vec::new();
        for page in 0..MAX_EMAIL_PAGES {
            let v = self.pim_get(
                "/contacts/v4/contacts/emails",
                &[
                    ("Page", page.to_string()),
                    ("PageSize", EMAILS_PAGE.to_string()),
                ],
            )?;
            let found: Vec<pcontacts::ContactEmail> = v["ContactEmails"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .take(EMAILS_PAGE)
                        .filter_map(|e| serde_json::from_value(e.clone()).ok())
                        .collect()
                })
                .unwrap_or_default();
            let more = found.len() == EMAILS_PAGE;
            out.extend(found);
            if !more {
                break;
            }
        }
        Ok(out)
    }

    /// Names (or makes) contact group `card` and makes its members the
    /// contacts its card lists (by UID). Returns it as saved.
    fn save_group(&self, card: &Card) -> Result<Card> {
        ensure!(
            !card.href.starts_with("proton:"),
            t!("sync-proton-group-not-a-contact")
        );
        let name = group_name(&card.name)?;
        let groups = self.contact_groups()?;
        let id = match card
            .href
            .strip_prefix(GROUP_PREFIX)
            .filter(|i| !i.is_empty())
        {
            Some(id) => {
                ensure!(safe_label(id), t!("sync-proton-calendar-not-a-proton-id"));
                let kept = groups
                    .iter()
                    .find(|g| g.id == id)
                    .with_context(|| t!("sync-proton-group-gone"))?;
                if kept.name != name {
                    self.pim(
                        reqwest::Method::PUT,
                        &format!("/core/v4/labels/{id}"),
                        &[],
                        Some(&json!({"Name": name, "Color": kept.color})),
                    )?;
                }
                id.to_owned()
            }
            None => {
                ensure!(
                    !groups.iter().any(|g| g.name.eq_ignore_ascii_case(&name)),
                    t!("sync-proton-group-exists", name = name.clone())
                );
                let made = self.pim(
                    reqwest::Method::POST,
                    "/core/v4/labels",
                    &[],
                    Some(&json!({"Type": 2, "Name": name, "Color": group_color(&name)})),
                )?;
                let id = text(&made["Label"]["ID"]);
                ensure!(safe_label(&id), t!("sync-proton-calendar-not-a-proton-id"));
                id
            }
        };
        // Members: each card's contact at Proton, by its UID.
        let api = &self.ctx.client;
        let size = limits::CONTACT_SYNC_PAGE_SIZE;
        let listed = block_on(pcontacts::paginate(size, |page| {
            pcontacts::list_contacts(api, page, size, None)
        }))
        .explained()?;
        let emails = self.contact_emails()?;
        let mut wanted = HashSet::new();
        for uid in &card.members {
            // A member by address (`mailto:`): the contact with it.
            let by_address = mailto_contact(uid, &emails);
            let contact = match by_address {
                Some(id) => id.to_owned(),
                None => listed
                    .iter()
                    .find(|c| {
                        (!c.uid.is_empty() && c.uid == *uid) || format!("proton-{}", c.id) == *uid
                    })
                    .map(|c| c.id.clone())
                    .with_context(|| t!("sync-proton-group-only-proton-contacts"))?,
            };
            wanted.insert(contact);
        }
        let (add, remove) = membership_changes(&id, &emails, &wanted);
        for (path, ids) in [
            ("/contacts/v4/contacts/emails/label", &add),
            ("/contacts/v4/contacts/emails/unlabel", &remove),
        ] {
            for chunk in ids.chunks(LABEL_CHUNK) {
                let v = self.pim(
                    reqwest::Method::PUT,
                    path,
                    &[],
                    Some(&json!({"LabelID": id, "ContactEmailIDs": chunk})),
                )?;
                let refused = v["Responses"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|r| r["Response"]["Code"].as_i64().is_some_and(|c| c != 1000));
                if let Some(r) = refused {
                    bail!(t!(
                        "sync-proton-group-not-changed",
                        message = text(&r["Response"]["Error"])
                    ));
                }
            }
        }
        let mut members: Vec<String> = card.members.clone();
        members.sort();
        members.dedup();
        Ok(Card {
            uid: format!("proton-group-{id}"),
            name,
            group: true,
            members,
            href: format!("{GROUP_PREFIX}{id}"),
            ..Default::default()
        })
    }

    /// A contact as Proton keeps it, as a card here. One with a part that
    /// can't be read or verified keeps only its name and addresses, and an
    /// empty `vcard`, which `save_contact` refuses to write back.
    fn card_of(&self, contact: &pcontacts::ContactFull) -> Card {
        let ring = self.ctx.user_ring();
        let parts: Option<Vec<String>> = contact
            .cards
            .iter()
            .map(|c| pcards::read(c, &ring).ok().map(|t| t.text))
            .collect();
        let read = parts.and_then(|parts| {
            let vcard = merged_vcard(&parts);
            let card = carddav::parse_vcards(&vcard).into_iter().next()?;
            Some(Card { vcard, ..card })
        });
        let mut card = read.unwrap_or_else(|| Card {
            name: contact.basic.name.clone(),
            emails: contact
                .contact_emails
                .iter()
                .map(|e| e.email.clone())
                .filter(|e| !e.is_empty())
                .collect(),
            ..Default::default()
        });
        card.href = format!("proton:{}", contact.basic.id);
        card.etag = contact.basic.modify_time.to_string();
        if card.uid.is_empty() {
            card.uid = if contact.basic.uid.is_empty() {
                format!("proton-{}", contact.basic.id)
            } else {
                contact.basic.uid.clone()
            };
        }
        card
    }

    /// The parts Proton keeps of a vCard: signed in the clear, and
    /// encrypted and signed, with the account's key.
    fn contact_cards(&self, vcard: &str) -> Result<Value> {
        let ring = self.ctx.user_ring();
        let (signed, encrypted) = split_vcard(vcard);
        let cards = [
            pcards::signed(&signed, &ring).explained()?,
            pcards::encrypted_signed(&encrypted, &ring).explained()?,
        ];
        Ok(serde_json::to_value(cards)?)
    }

    /// Adds a contact, or changes one read from Proton; returns it as saved.
    /// A group is saved as Proton's contact group.
    pub fn save_contact(&self, card: &Card) -> Result<Card> {
        if card.href.starts_with(GROUP_PREFIX) || (card.group && card.href.is_empty()) {
            return self.save_group(card);
        }
        ensure!(!card.group, t!("sync-proton-group-not-a-contact"));
        let existing = card.href.strip_prefix("proton:").filter(|i| !i.is_empty());
        ensure!(
            existing.is_none() || !card.vcard.is_empty(),
            t!("sync-proton-pim-this-contact-couldnt-be-read-whole")
        );
        let vcard = carddav::to_vcard4(&carddav::write_vcard(card));
        let cards = self.contact_cards(&vcard)?;
        let saved = match existing {
            Some(id) => self.pim(
                reqwest::Method::PUT,
                &format!("/contacts/v4/contacts/{id}"),
                &[],
                Some(&json!({"Cards": cards})),
            )?["Contact"]
                .clone(),
            None => {
                let v = self.pim(
                    reqwest::Method::POST,
                    "/contacts/v4/contacts",
                    &[],
                    Some(&json!({"Contacts": [{"Cards": cards}], "Overwrite": 0, "Labels": 0})),
                )?;
                let answer = &v["Responses"][0]["Response"];
                ensure!(
                    answer["Code"].as_i64() == Some(1000),
                    t!(
                        "sync-proton-pim-proton-didnt-take-the-contact",
                        message = text(&answer["Error"])
                    )
                );
                answer["Contact"].clone()
            }
        };
        let mut out = carddav::parse_vcards(&vcard)
            .into_iter()
            .next()
            .unwrap_or_else(|| card.clone());
        out.href = format!("proton:{}", text(&saved["ID"]));
        out.etag = saved["ModifyTime"].as_i64().unwrap_or_default().to_string();
        out.vcard = vcard;
        Ok(out)
    }

    pub fn delete_contact(&self, card: &Card) -> Result<()> {
        if let Some(id) = card.href.strip_prefix(GROUP_PREFIX) {
            ensure!(safe_label(id), t!("sync-proton-calendar-not-a-proton-id"));
            return self
                .pim(
                    reqwest::Method::DELETE,
                    &format!("/core/v4/labels/{id}"),
                    &[],
                    None,
                )
                .map(drop);
        }
        let Some(id) = card.href.strip_prefix("proton:").filter(|i| !i.is_empty()) else {
            return Ok(());
        };
        let failed = block_on(pcontacts::delete_contacts(
            &self.ctx.client,
            &[id.to_owned()],
        ))
        .explained()?;
        ensure!(
            failed.is_empty(),
            t!("sync-proton-pim-proton-didnt-delete-the-contact")
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A contact's parts make one vCard; written, it is split again with
    /// its name and addresses in the clear and the rest secret.
    #[test]
    fn contact_cards_split_and_join_as_proton_keeps_them() {
        let signed = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Ana Lind\r\nUID:proton-web-1\r\nitem1.EMAIL;PREF=1:ana@example.org\r\nEND:VCARD\r\n".to_owned();
        let secret = "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:proton-web-1\r\nTEL;TYPE=cell:+46 8 123\r\nNOTE:Met at the\r\n  conference\r\nEND:VCARD\r\n".to_owned();
        let one = merged_vcard(&[signed, secret]);
        assert_eq!(one.matches("UID:").count(), 1);
        let card = carddav::parse_vcards(&one).into_iter().next().unwrap();
        assert_eq!(card.name, "Ana Lind");
        assert_eq!(card.emails, ["ana@example.org"]);
        assert_eq!(card.phones, ["+46 8 123"]);
        assert_eq!(card.note, "Met at the conference");
        let (clear, hidden) = split_vcard(&one);
        assert!(
            clear.contains("FN:Ana Lind") && clear.contains("item1.EMAIL;PREF=1:ana@example.org"),
            "{clear}"
        );
        assert!(!clear.contains("TEL") && !clear.contains("NOTE"), "{clear}");
        assert!(
            hidden.contains("TEL;TYPE=cell") && hidden.contains("UID:proton-web-1"),
            "{hidden}"
        );
        assert!(
            !hidden.contains("FN:") && !hidden.contains("EMAIL"),
            "{hidden}"
        );
    }

    /// Sending preferences and pinned keys go in the signed card, where
    /// Proton reads them; a label of Apple's stays secret.
    #[test]
    fn sending_preferences_are_signed_in_the_clear() {
        let card = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Bo\r\nUID:b1\r\nitem1.EMAIL:bo@example.org\r\nitem1.X-PM-ENCRYPT:true\r\nitem1.X-PM-SIGN:true\r\nitem1.X-PM-SCHEME:pgp-mime\r\nitem1.KEY;PREF=1:data:application/pgp-keys;base64,AQID\r\nitem1.X-ABLabel:Home\r\nTEL:+1 555\r\nEND:VCARD\r\n";
        let (clear, hidden) = split_vcard(card);
        for line in ["X-PM-ENCRYPT", "X-PM-SIGN", "X-PM-SCHEME", "KEY;PREF=1"] {
            assert!(clear.contains(line), "{line}: {clear}");
            assert!(!hidden.contains(line), "{line}: {hidden}");
        }
        assert!(
            hidden.contains("X-ABLabel") && hidden.contains("TEL"),
            "{hidden}"
        );
        let prefs = pcontacts::prefs::from_vcard(&clear, "bo@example.org");
        assert_eq!((prefs.encrypt, prefs.sign), (Some(true), Some(true)));
        assert_eq!(prefs.scheme.as_deref(), Some("pgp-mime"));
    }

    fn email(id: &str, contact: &str, labels: &[&str]) -> pcontacts::ContactEmail {
        pcontacts::ContactEmail {
            id: id.into(),
            contact_id: contact.into(),
            label_ids: labels.iter().map(|l| (*l).to_owned()).collect(),
            ..Default::default()
        }
    }

    /// A group's members are the contacts with an address in it, by
    /// their cards' UIDs, each once.
    #[test]
    fn groups_are_cards_of_their_members() {
        let groups = [
            pcontacts::ContactGroup {
                id: "g1".into(),
                name: "Family".into(),
                color: "#8080FF".into(),
                ..Default::default()
            },
            pcontacts::ContactGroup {
                id: "../x".into(),
                name: "Bad".into(),
                ..Default::default()
            },
        ];
        let emails = [
            email("e1", "c1", &["g1"]),
            email("e2", "c1", &["g1"]),
            email("e3", "c2", &[]),
            email("e4", "c3", &["g1"]),
        ];
        let uid_of = HashMap::from([
            ("c1".to_owned(), "ana".to_owned()),
            ("c2".to_owned(), "bo".to_owned()),
            ("c3".to_owned(), "cy".to_owned()),
        ]);
        let cards = group_cards(&groups, &emails, &uid_of);
        assert_eq!(cards.len(), 1);
        let g = &cards[0];
        assert!(g.group);
        assert_eq!(g.name, "Family");
        assert_eq!(g.href, "proton-group:g1");
        assert_eq!(g.members, ["ana", "cy"]);
        assert!(!g.etag.is_empty());
        // Its version changes with its members.
        let fewer = group_cards(&groups, &emails[..3], &uid_of);
        assert_ne!(fewer[0].etag, g.etag);
    }

    #[test]
    fn members_by_address_are_the_contacts_with_it() {
        let mut ana = email("e1", "c1", &[]);
        ana.email = "Ana@Example.org".into();
        let emails = [ana, email("e2", "c2", &[])];
        assert_eq!(
            mailto_contact("mailto:ana@example.org", &emails),
            Some("c1")
        );
        assert_eq!(
            mailto_contact("MAILTO: ana@example.org", &emails),
            Some("c1")
        );
        assert_eq!(mailto_contact("mailto:bo@example.org", &emails), None);
        assert_eq!(
            mailto_contact("c1", &emails),
            None,
            "a UID isn't an address"
        );
        assert_eq!(mailto_contact("mailto:", &emails), None);
    }

    /// Every address of a member goes in; addresses of contacts no longer
    /// in it come out; the rest stay as they are.
    #[test]
    fn membership_changes_by_address() {
        let emails = [
            email("e1", "c1", &["g1"]),
            email("e2", "c1", &[]),
            email("e3", "c2", &["g1", "g2"]),
            email("e4", "c3", &["g2"]),
        ];
        let wanted = HashSet::from(["c1".to_owned(), "c3".to_owned()]);
        let (add, remove) = membership_changes("g1", &emails, &wanted);
        assert_eq!(add, ["e2", "e4"]);
        assert_eq!(remove, ["e3"]);
    }

    #[test]
    fn group_names_are_checked() {
        assert_eq!(group_name("  Book\nclub ").unwrap(), "Book club");
        assert!(group_name(" ").is_err());
        assert!(group_name(&"x".repeat(MAX_GROUP_NAME + 1)).is_err());
        assert_eq!(group_color("Family"), group_color("Family"));
        assert!(super::super::spec::ACCENT_COLORS.contains(&group_color("Work")));
    }
}
