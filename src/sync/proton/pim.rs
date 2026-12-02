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
use super::{Explained, Session, block_on};
use crate::sync::carddav::{self, Card};
use anyhow::{Result, anyhow, bail, ensure};
use protected_email_bridge::config::limits::mobile as limits;
use protected_email_bridge::mobile::contacts::{self as pcontacts, cards as pcards};
use serde_json::{Value, json};

/// The properties of a vCard Proton keeps signed in the clear.
const CARD_SIGNED: &[&str] = &["FN", "UID", "EMAIL"];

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
        use std::sync::OnceLock;
        static HTTP: OnceLock<reqwest::blocking::Client> = OnceLock::new();
        let http = match HTTP.get() {
            Some(h) => h,
            None => {
                let built = crate::sync::proxy::http_client()
                    .timeout(std::time::Duration::from_secs(90))
                    .connect_timeout(std::time::Duration::from_secs(30))
                    .redirect(reqwest::redirect::Policy::none())
                    .https_only(true)
                    .build()?;
                HTTP.get_or_init(|| built)
            }
        };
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
        let url = format!("{base}{path}");
        for attempt in 0..2 {
            let tokens = block_on(client.tokens());
            let agent = block_on(client.user_agent());
            let mut request = http
                .request(method.clone(), &url)
                .header("x-pm-appversion", client.config().app_version_header())
                .header("x-pm-uid", &tokens.uid)
                .header(reqwest::header::USER_AGENT, agent)
                .bearer_auth(&tokens.access_token)
                .query(query);
            if let Some(body) = body {
                request = request.json(body);
            }
            let response = request.send().map_err(|e| {
                anyhow::Error::new(crate::sync::retry::Unreachable(t!(
                    "sync-proton-couldnt-reach-proton",
                    why = e.to_string()
                )))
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
        for c in listed {
            let href = format!("proton:{}", c.id);
            let version = c.modify_time.to_string();
            if let Some(k) = known.iter().find(|k| k.href == href && k.etag == version) {
                out.push(k.clone());
                continue;
            }
            match block_on(pcontacts::get_contact(api, &c.id)) {
                Ok(full) => out.push(self.card_of(&full)),
                // Deleted meanwhile (422, code 2501).
                Err(e) if protected_email_bridge::mobile::is_not_found(&e) => {}
                Err(e) => return Err(e).explained(),
            }
        }
        Ok(out)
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
    pub fn save_contact(&self, card: &Card) -> Result<Card> {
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
}
