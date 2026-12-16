//! Sharing a Google account's calendars and contacts.
//!
//! A calendar is shared through its access control list (Calendar API
//! `acl`): each rule gives a scope (a person, a group, a domain, or anyone
//! with `default`) a role: `freeBusyReader`, `reader`, `writer` or
//! `owner`. Those are free/busy, read, and read & write here; an owner is
//! read & write too, and is kept as one while that's what is chosen.
//!
//! Contacts are shared, in Google Workspace, by delegating them (the Admin
//! SDK's Contact Delegation API): a delegate reads and changes all of the
//! person's contacts, so it is read & write only. Google lets only what
//! the organization's administrators allow use it; elsewhere it refuses
//! (403), which is said as such.
use super::{CALENDAR, Session, text};
use crate::sync::caldav::Share;
use crate::sync::dav::{Access, plain_address};
use crate::sync::rest::{Rest, escape, not_found, refused_status};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};

/// The Admin SDK, where contacts are delegated.
pub const ADMIN_BASE: &str = "https://admin.googleapis.com";
/// The most rules or delegates read: Google allows far fewer.
const MOST: usize = 5000;
/// The longest text searched for, or principal named.
const MOST_TEXT: usize = 320;

/// The access a rule's role gives, if any.
fn access_of(role: &str) -> Option<Access> {
    match role {
        "freeBusyReader" => Some(Access::FreeBusy),
        "reader" => Some(Access::Read),
        "writer" | "owner" => Some(Access::ReadWrite),
        _ => None,
    }
}
/// The role `access` is given as.
fn role_of(access: Access) -> &'static str {
    match access {
        Access::FreeBusy => "freeBusyReader",
        Access::Read => "reader",
        // Offered for Tuta alone: never more here than read and write.
        Access::ReadWrite | Access::Share => "writer",
    }
}

/// A rule's scope as Picacho names it: `user:bo@example.se`,
/// `group:team@example.org`, `domain:example.org`, or `default` (anyone).
pub fn principal_of(rule: &Value) -> String {
    let kind = text(&rule["scope"]["type"]);
    let value = text(&rule["scope"]["value"]);
    if kind == "default" || value.is_empty() {
        kind
    } else {
        format!("{kind}:{value}")
    }
}

/// Whether `rule` is the one `principal` names: by its id, or its scope.
fn names(rule: &Value, principal: &str) -> bool {
    text(&rule["id"]) == principal || principal_of(rule).eq_ignore_ascii_case(principal)
}

/// The scope a new rule for `principal` gives, checked: a person's,
/// group's or domain's (by an address or domain name alone), or anyone's.
fn scope_of(principal: &str) -> Result<Value> {
    ensure!(
        principal.len() <= MOST_TEXT,
        t!("sync-google-share-not-someone-to-share-with")
    );
    if principal == "default" {
        return Ok(json!({"type": "default"}));
    }
    let Some((kind, value)) = principal.split_once(':') else {
        bail!(t!("sync-google-share-not-someone-to-share-with"));
    };
    let value = match kind {
        "user" | "group" => plain_address(value),
        "domain" => plain_address(&format!("x@{value}")).map(|_| value.to_owned()),
        _ => None,
    };
    let Some(value) = value else {
        bail!(t!("sync-google-share-not-someone-to-share-with"));
    };
    Ok(json!({"type": kind, "value": value}))
}

/// Someone a calendar's rule shares it with, as listed: the account's own
/// rules (its owner's) aren't shares.
fn share_of(rule: &Value, me: &str, calendar: &str) -> Option<Share> {
    let access = access_of(rule["role"].as_str().unwrap_or_default())?;
    let kind = text(&rule["scope"]["type"]);
    let value = text(&rule["scope"]["value"]);
    if kind == "user"
        && rule["role"].as_str() == Some("owner")
        && (value.eq_ignore_ascii_case(me) || value.eq_ignore_ascii_case(calendar))
    {
        return None;
    }
    let (name, addresses) = match kind.as_str() {
        "default" => (t!("sync-google-share-anyone").to_owned(), Vec::new()),
        "domain" => (
            t!("sync-google-share-everyone-at", domain = value.clone()),
            Vec::new(),
        ),
        "user" | "group" if !value.is_empty() => (String::new(), vec![value]),
        _ => return None,
    };
    Some(Share {
        principal: principal_of(rule),
        name,
        addresses,
        access,
    })
}

impl Session {
    fn acl_path(calendar: &str) -> String {
        format!("{CALENDAR}/calendars/{}/acl", escape(calendar))
    }
    /// Every rule of `calendar`'s access control list.
    fn rules(&self, calendar: &str) -> Result<Vec<Value>> {
        let mut rules = Self::pages(
            &self.calendar,
            &format!("{}?maxResults=250", Self::acl_path(calendar)),
            "items",
        )?;
        rules.truncate(MOST);
        Ok(rules)
    }

    /// Who `calendar` (its id) is shared with; `me`, the account's address,
    /// as its owner isn't.
    pub fn calendar_shares(&self, calendar: &str, me: &str) -> Result<Vec<Share>> {
        Ok(self
            .rules(calendar)?
            .iter()
            .filter_map(|r| share_of(r, me, calendar))
            .collect())
    }

    /// Shares `calendar` with `principal` (`user:…`, as found or listed),
    /// with `access`; `None` stops sharing it with them. Google emails
    /// someone newly shared with.
    pub fn share_calendar(
        &self,
        calendar: &str,
        principal: &str,
        access: Option<Access>,
        me: &str,
    ) -> Result<()> {
        // The owner's own rule isn't a share, to change or remove.
        ensure!(
            !principal
                .strip_prefix("user:")
                .is_some_and(|p| p.eq_ignore_ascii_case(me)),
            t!("sync-google-share-its-yours-already")
        );
        let rules = self.rules(calendar)?;
        let found = rules.iter().find(|r| names(r, principal));
        match (found, access) {
            (Some(rule), Some(access)) => {
                if access_of(rule["role"].as_str().unwrap_or_default()) == Some(access) {
                    return Ok(());
                }
                self.calendar.patch(
                    &format!(
                        "{}/{}?sendNotifications=false",
                        Self::acl_path(calendar),
                        escape(&text(&rule["id"]))
                    ),
                    &json!({"role": role_of(access)}),
                )?;
            }
            (Some(rule), None) => {
                match self.calendar.delete(&format!(
                    "{}/{}",
                    Self::acl_path(calendar),
                    escape(&text(&rule["id"]))
                )) {
                    Err(e) if not_found(&e) => {}
                    other => other?,
                }
            }
            (None, Some(access)) => {
                let scope = scope_of(principal)?;
                self.calendar.post(
                    &format!("{}?sendNotifications=true", Self::acl_path(calendar)),
                    &json!({"role": role_of(access), "scope": scope}),
                )?;
            }
            (None, None) => {}
        }
        Ok(())
    }

    /// The person's contacts whose name or address has `text` (People
    /// API `searchContacts`), at most `most`: (name, address) pairs, an
    /// address each.
    pub fn search_contacts(&self, text_: &str, most: usize) -> Result<Vec<(String, String)>> {
        let query = text_.trim();
        if query.is_empty() || query.len() > MOST_TEXT {
            return Ok(Vec::new());
        }
        let ask = |q: &str| {
            self.people.get(&format!(
                "/v1/people:searchContacts?query={}&readMask=names,emailAddresses&pageSize={}",
                escape(q),
                most.clamp(1, 30)
            ))
        };
        // Google asks for an empty search first, which brings its cache
        // up to date for the real one.
        let _ = ask("");
        let answer = ask(query)?;
        let mut out: Vec<(String, String)> = Vec::new();
        for result in answer["results"].as_array().into_iter().flatten() {
            let person = &result["person"];
            let name = person["names"]
                .as_array()
                .and_then(|n| n.first())
                .map(|n| text(&n["displayName"]))
                .unwrap_or_default();
            for email in person["emailAddresses"].as_array().into_iter().flatten() {
                let Some(address) = plain_address(&text(&email["value"])) else {
                    continue;
                };
                if !out.iter().any(|(_, a)| a.eq_ignore_ascii_case(&address)) {
                    out.push((name.clone(), address));
                }
            }
        }
        out.truncate(most);
        Ok(out)
    }
}

/// A Google Workspace user's contact delegates (the Admin SDK's Contact
/// Delegation API).
pub struct Delegation {
    rest: Rest,
    user: String,
}

impl Delegation {
    pub fn open(
        base: &str,
        token: &str,
        user: &str,
        tls: native_tls::TlsConnector,
    ) -> Result<Self> {
        ensure!(
            plain_address(user).is_some(),
            t!("sync-google-share-not-someone-to-share-with")
        );
        Ok(Self {
            rest: Rest::new(base, token, "Google Workspace", tls)?,
            user: user.to_owned(),
        })
    }
    fn path(&self) -> String {
        format!("/admin/contacts/v1/users/{}/delegates", escape(&self.user))
    }
    /// What Google's refusal means here: delegation isn't allowed this
    /// account (not Workspace, or not by its administrators).
    fn explained(e: anyhow::Error) -> anyhow::Error {
        if refused_status(&e) == Some(403) {
            e.context(t!("sync-google-share-contacts-arent-delegated"))
        } else {
            e
        }
    }
    /// The addresses the contacts are delegated to.
    pub fn delegates(&self) -> Result<Vec<String>> {
        let mut out = Vec::new();
        let mut token = String::new();
        for _ in 0..50 {
            let path = if token.is_empty() {
                self.path()
            } else {
                format!("{}?pageToken={}", self.path(), escape(&token))
            };
            let page = self.rest.get(&path).map_err(Self::explained)?;
            out.extend(
                page["delegates"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|d| plain_address(&text(&d["email"]))),
            );
            token = text(&page["nextPageToken"]);
            if token.is_empty() || out.len() >= MOST {
                break;
            }
        }
        out.truncate(MOST);
        Ok(out)
    }
    /// Delegates the contacts to `address`.
    pub fn add(&self, address: &str) -> Result<()> {
        let Some(address) = plain_address(address) else {
            bail!(t!("sync-google-share-not-someone-to-share-with"));
        };
        ensure!(
            !address.eq_ignore_ascii_case(&self.user),
            t!("sync-google-share-its-yours-already")
        );
        self.rest
            .post(&self.path(), &json!({"email": address}))
            .map_err(Self::explained)?;
        Ok(())
    }
    /// Stops delegating them to `address`.
    pub fn remove(&self, address: &str) -> Result<()> {
        let Some(address) = plain_address(address) else {
            bail!(t!("sync-google-share-not-someone-to-share-with"));
        };
        match self
            .rest
            .delete(&format!("{}/{}", self.path(), escape(&address)))
        {
            Err(e) if not_found(&e) => Ok(()),
            other => other.map_err(Self::explained),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::rest::test_server::{json as answer, start};
    use std::sync::{Arc, Mutex};

    fn tls() -> native_tls::TlsConnector {
        native_tls::TlsConnector::new().unwrap()
    }

    #[test]
    fn rules_are_shares_but_the_owners_own() {
        let me = "ana@example.org";
        let rule = |id: &str, kind: &str, value: &str, role: &str| json!({"id": id, "role": role, "scope": {"type": kind, "value": value}});
        let list: Vec<Share> = [
            rule("user:ana@example.org", "user", "ana@example.org", "owner"),
            rule("user:bo@example.se", "user", "bo@example.se", "reader"),
            rule(
                "group:team@example.org",
                "group",
                "team@example.org",
                "writer",
            ),
            rule(
                "domain:example.org",
                "domain",
                "example.org",
                "freeBusyReader",
            ),
            json!({"id": "default", "role": "freeBusyReader", "scope": {"type": "default"}}),
            rule("user:cy@example.net", "user", "cy@example.net", "none"),
        ]
        .iter()
        .filter_map(|r| share_of(r, me, me))
        .collect();
        let got: Vec<(&str, Access)> = list
            .iter()
            .map(|s| (s.principal.as_str(), s.access))
            .collect();
        assert_eq!(
            got,
            [
                ("user:bo@example.se", Access::Read),
                ("group:team@example.org", Access::ReadWrite),
                ("domain:example.org", Access::FreeBusy),
                ("default", Access::FreeBusy),
            ]
        );
        assert_eq!(list[0].addresses, ["bo@example.se"]);
        assert!(!list[2].name.is_empty() && !list[3].name.is_empty());
    }

    #[test]
    fn new_rules_name_only_people_groups_domains_or_anyone() {
        assert_eq!(
            scope_of("user:bo@example.se").unwrap(),
            json!({"type": "user", "value": "bo@example.se"})
        );
        assert_eq!(
            scope_of("domain:example.org").unwrap(),
            json!({"type": "domain", "value": "example.org"})
        );
        assert_eq!(scope_of("default").unwrap(), json!({"type": "default"}));
        for bad in [
            "bo@example.se",
            "user:",
            "user:bo",
            "user:bo @example.se",
            "owner:bo@example.se",
            "domain:",
            "domain:a/b",
            "user:<bo@example.se>",
        ] {
            assert!(scope_of(bad).is_err(), "{bad}");
        }
        assert!(scope_of(&format!("user:{}@example.se", "b".repeat(400))).is_err());
    }

    /// A calendar's ACL at a loopback Calendar API: listed, a rule added,
    /// changed, left alone when already so, and removed.
    #[test]
    fn a_calendars_acl_is_read_and_changed() {
        let rules = Arc::new(Mutex::new(vec![
            json!({"id": "user:ana@example.org", "role": "owner", "scope": {"type": "user", "value": "ana@example.org"}}),
            json!({"id": "user:bo@example.se", "role": "reader", "scope": {"type": "user", "value": "bo@example.se"}}),
        ]));
        let kept = rules.clone();
        let server = start(move |r| {
            let path = r.path.split('?').next().unwrap_or_default().to_owned();
            let mut rules = kept.lock().unwrap();
            let base = "/calendar/v3/calendars/ana%40example.org/acl";
            match (r.method.as_str(), path.as_str()) {
                ("GET", p) if p == base => answer(200, json!({"items": *rules})),
                ("POST", p) if p == base => {
                    assert!(r.path.contains("sendNotifications=true"));
                    let mut v = r.json();
                    v["id"] = format!(
                        "{}:{}",
                        v["scope"]["type"].as_str().unwrap(),
                        v["scope"]["value"].as_str().unwrap()
                    )
                    .into();
                    rules.push(v.clone());
                    answer(200, v)
                }
                ("PATCH", p) if p.starts_with(base) => {
                    let id = urlish(&p[base.len() + 1..]);
                    let role = r.json()["role"].clone();
                    let rule = rules.iter_mut().find(|x| x["id"] == id.as_str()).unwrap();
                    rule["role"] = role;
                    answer(200, rule.clone())
                }
                ("DELETE", p) if p.starts_with(base) => {
                    let id = urlish(&p[base.len() + 1..]);
                    rules.retain(|x| x["id"] != id.as_str());
                    (204, String::new(), Vec::new())
                }
                _ => answer(404, json!({"error": {"code": 404, "message": "no"}})),
            }
        });
        let s = Session::open(&server.base, &server.base, "token", tls()).unwrap();
        let me = "ana@example.org";
        let cal = "ana@example.org";
        let list = s.calendar_shares(cal, me).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(
            (list[0].principal.as_str(), list[0].access),
            ("user:bo@example.se", Access::Read)
        );
        s.share_calendar(cal, "user:cy@example.net", Some(Access::FreeBusy), me)
            .unwrap();
        s.share_calendar(cal, "user:bo@example.se", Some(Access::ReadWrite), me)
            .unwrap();
        let before = server.seen.lock().unwrap().len();
        // Already so: nothing is written.
        s.share_calendar(cal, "user:BO@example.se", Some(Access::ReadWrite), me)
            .unwrap();
        assert!(
            server.seen.lock().unwrap()[before..]
                .iter()
                .all(|r| r.method == "GET")
        );
        let list = s.calendar_shares(cal, me).unwrap();
        let got: Vec<(&str, Access)> = list
            .iter()
            .map(|s| (s.principal.as_str(), s.access))
            .collect();
        assert_eq!(
            got,
            [
                ("user:bo@example.se", Access::ReadWrite),
                ("user:cy@example.net", Access::FreeBusy)
            ]
        );
        s.share_calendar(cal, "user:bo@example.se", None, me)
            .unwrap();
        // Stopping where it isn't shared does nothing.
        s.share_calendar(cal, "user:dee@example.net", None, me)
            .unwrap();
        assert_eq!(s.calendar_shares(cal, me).unwrap().len(), 1);
        // Never with yourself, nor with something that isn't someone.
        assert!(
            s.share_calendar(cal, "user:ana@example.org", Some(Access::Read), me)
                .is_err(),
            "the owner's own rule stays"
        );
        assert!(
            s.share_calendar(cal, "user:Ana@example.org", None, me)
                .is_err()
        );
        assert!(
            s.share_calendar(cal, "user:x\"}@example.org", Some(Access::Read), me)
                .is_err()
        );
        assert_eq!(rules.lock().unwrap().len(), 2);
    }

    /// Percent-decoding enough for the rule ids the fake is given.
    fn urlish(s: &str) -> String {
        percent_encoding::percent_decode_str(s)
            .decode_utf8_lossy()
            .into_owned()
    }

    #[test]
    fn contacts_are_found_and_delegated() {
        let delegates = Arc::new(Mutex::new(vec!["bo@example.org".to_owned()]));
        let kept = delegates.clone();
        let server = start(move |r| {
            let path = r.path.split('?').next().unwrap_or_default().to_owned();
            let mut list = kept.lock().unwrap();
            let base = "/admin/contacts/v1/users/ana%40example.org/delegates";
            match (r.method.as_str(), path.as_str()) {
                ("GET", "/v1/people:searchContacts") => {
                    if r.path.contains("query=&") {
                        return answer(200, json!({}));
                    }
                    assert!(r.path.contains("query=cy"), "{}", r.path);
                    answer(
                        200,
                        json!({"results": [{"person": {
                            "names": [{"displayName": "Cy Twombly"}],
                            "emailAddresses": [{"value": "cy@example.org"}, {"value": "not an address"}],
                        }}]}),
                    )
                }
                ("GET", p) if p == base => answer(
                    200,
                    json!({"delegates": list.iter().map(|d| json!({"email": d})).collect::<Vec<_>>()}),
                ),
                ("POST", p) if p == base => {
                    if r.json()["email"] == "nope@example.org" {
                        return answer(
                            403,
                            json!({"error": {"code": 403, "message": "Not Authorized to access this resource/api"}}),
                        );
                    }
                    list.push(r.json()["email"].as_str().unwrap().to_owned());
                    answer(200, r.json())
                }
                ("DELETE", p) if p.starts_with(base) => {
                    let who = urlish(&p[base.len() + 1..]);
                    list.retain(|d| *d != who);
                    answer(200, json!({}))
                }
                _ => answer(404, json!({"error": {"code": 404, "message": "no"}})),
            }
        });
        let s = Session::open(&server.base, &server.base, "token", tls()).unwrap();
        let people = s.search_contacts("cy", 10).unwrap();
        assert_eq!(people, [("Cy Twombly".into(), "cy@example.org".into())]);
        let d = Delegation::open(&server.base, "token", "ana@example.org", tls()).unwrap();
        assert_eq!(d.delegates().unwrap(), ["bo@example.org"]);
        d.add("cy@example.org").unwrap();
        d.remove("bo@example.org").unwrap();
        assert_eq!(d.delegates().unwrap(), ["cy@example.org"]);
        assert!(d.add("ana@example.org").is_err(), "not to yourself");
        assert!(d.add("cy@example.org\r\nX: y").is_err());
        let refused = d.add("nope@example.org").unwrap_err();
        assert_eq!(refused_status(&refused), Some(403));
        assert!(
            format!("{refused:#}").contains(t!("sync-google-share-contacts-arent-delegated")),
            "{refused:#}"
        );
    }
}
