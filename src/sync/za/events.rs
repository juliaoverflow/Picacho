//! What changes in a zero-access account, as Pinal Mail announces it
//! (Picacho Server's `src/jmap/za_events.rs`): an event stream
//! (`GET /v1/mail/za/events`) followed while Picacho runs, and Web Push
//! subscriptions (`/v1/mail/za/push`) for a device's push service.
//!
//! Both only say which mailboxes, calendars and address books moved on, by
//! id: what changed is read through the ciphertext routes as always.
use crate::sync::event_stream::{self, Watched};
use crate::sync::za::api::{Api, valid_id};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::BufReader;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// How often the server is asked to ping (seconds). A stream silent for
/// three of these is dead.
const PING_SECONDS: u32 = 30;
/// How long one stream is followed before it's opened again with a fresh
/// token.
const STREAM: Duration = Duration::from_secs(10 * 60);
/// The most mailboxes and collections one change names.
const MOST_NAMED: usize = 20_000;
/// The most bytes of the account's subscriptions as listed.
const MOST_LISTED: u64 = 1024 * 1024;

/// What is followed: mail always, calendars and address books where the
/// sign-in reads them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Types {
    pub calendars: bool,
    pub contacts: bool,
}
impl Types {
    pub fn names(self) -> Vec<&'static str> {
        let mut out = vec!["mail"];
        if self.calendars {
            out.push("calendars");
        }
        if self.contacts {
            out.push("contacts");
        }
        out
    }
}

/// A `ZaStateChange`: ids alone, never what changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    /// Mailboxes (`m3`) to their mod-sequence, collections (`c12`) to
    /// their sync token.
    pub changed: BTreeMap<String, i64>,
    pub destroyed: Vec<String>,
    pub mailboxes_changed: bool,
    pub collections_changed: bool,
    /// Too much changed to say what: anything may have.
    pub truncated: bool,
}
impl Change {
    /// Whether any mailbox (or their list) changed.
    pub fn mail(&self) -> bool {
        self.truncated || self.mailboxes_changed || self.names('m')
    }
    /// Whether any calendar or address book (or their list) changed.
    pub fn collections(&self) -> bool {
        self.truncated || self.collections_changed || self.names('c')
    }
    fn names(&self, prefix: char) -> bool {
        self.changed
            .keys()
            .chain(&self.destroyed)
            .any(|id| id.starts_with(prefix))
    }
}

/// What an event or a push says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// The code that proves this device reads the endpoint's pushes.
    Verification {
        subscription: String,
        code: String,
    },
    Change(Change),
}

#[derive(Deserialize)]
struct Raw {
    #[serde(rename = "@type", default)]
    kind: String,
    #[serde(default)]
    changed: BTreeMap<String, i64>,
    #[serde(default)]
    destroyed: Vec<String>,
    #[serde(rename = "mailboxesChanged", default)]
    mailboxes_changed: bool,
    #[serde(rename = "collectionsChanged", default)]
    collections_changed: bool,
    #[serde(default)]
    truncated: bool,
    #[serde(rename = "pushSubscriptionId", default)]
    subscription: String,
    #[serde(rename = "verificationCode", default)]
    code: String,
}

/// Reads an event's data or a decrypted push. Ids that aren't the
/// server's own form are left out.
pub fn read(body: &[u8]) -> Result<Said> {
    let raw: Raw =
        serde_json::from_slice(body).with_context(|| t!("zero-access-unexpected-answer"))?;
    match raw.kind.as_str() {
        "PushVerification" => {
            ensure!(
                valid_subscription(&raw.subscription)
                    && !raw.code.is_empty()
                    && raw.code.len() <= 128,
                t!("zero-access-unexpected-answer")
            );
            Ok(Said::Verification {
                subscription: raw.subscription,
                code: raw.code,
            })
        }
        "ZaStateChange" => {
            let known = |id: &String| valid_id(id, 'm') || valid_id(id, 'c');
            let too_many = raw.changed.len() + raw.destroyed.len() > MOST_NAMED;
            Ok(Said::Change(Change {
                changed: raw
                    .changed
                    .into_iter()
                    .filter(|(id, _)| known(id))
                    .take(MOST_NAMED)
                    .collect(),
                destroyed: raw
                    .destroyed
                    .into_iter()
                    .filter(known)
                    .take(MOST_NAMED)
                    .collect(),
                mailboxes_changed: raw.mailboxes_changed,
                collections_changed: raw.collections_changed,
                truncated: raw.truncated || too_many,
            }))
        }
        _ => Err(anyhow::anyhow!(t!("zero-access-unexpected-answer"))),
    }
}

/// `zp<number>`, a push subscription's id.
fn valid_subscription(id: &str) -> bool {
    id.strip_prefix('z').is_some_and(|rest| valid_id(rest, 'p'))
}

/// A push subscription as the server lists it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Subscription {
    pub id: String,
    #[serde(rename = "deviceClientId", default)]
    pub device: String,
    #[serde(default)]
    pub expires: String,
}
impl Subscription {
    /// When it expires (Unix seconds); 0 where the server didn't say.
    pub fn until(&self) -> i64 {
        chrono::DateTime::parse_from_rfc3339(&self.expires)
            .map(|d| d.timestamp())
            .unwrap_or(0)
    }
}

fn rfc3339(at: i64) -> String {
    chrono::DateTime::from_timestamp(at, 0)
        .unwrap_or_default()
        .to_rfc3339()
}

impl Api {
    /// Follows the account's changes until `stop`, the stream's end or its
    /// time (`STREAM`), calling `heard` for each. `last` is the last state
    /// seen, so a later stream says only what's newer. Whether anything at
    /// all came through: a proxy that holds a stream back lets nothing by,
    /// not even the server's opening line.
    pub fn follow(
        &self,
        types: Types,
        last: &Mutex<String>,
        stop: &AtomicBool,
        heard: &mut dyn FnMut(Change) -> Result<()>,
    ) -> Result<bool> {
        let since = last.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mut request = self
            .request(
                reqwest::Method::GET,
                &format!(
                    "/v1/mail/za/events?types={}&ping={PING_SECONDS}",
                    types.names().join(",")
                ),
            )?
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .timeout(STREAM);
        if !since.is_empty() {
            request = request.header("Last-Event-ID", since);
        }
        let response = self.send(request)?;
        let reader = Watched::new(
            response,
            stop,
            Duration::from_secs(u64::from(PING_SECONDS) * 3),
        );
        let mut alive = false;
        event_stream::read(BufReader::new(reader), stop, last, &mut |event, data| {
            alive = true;
            if event == "state"
                && let Said::Change(change) = read(data.as_bytes())?
            {
                heard(change)?;
            }
            Ok(true)
        })?;
        Ok(alive)
    }

    /// Subscribes push endpoint `url` (its messages encrypted to the keys
    /// given), in place of this device's earlier subscription. The server
    /// pushes a verification code to it before anything else.
    pub fn push_subscribe(
        &self,
        device: &str,
        url: &str,
        (p256dh, auth): (&str, &str),
        types: Types,
        expires: i64,
    ) -> Result<Subscription> {
        let made: Subscription = serde_json::from_value(self.with_body(
            reqwest::Method::POST,
            "/v1/mail/za/push",
            &json!({
                "deviceClientId": device,
                "url": url,
                "keys": {"p256dh": p256dh, "auth": auth},
                "expires": rfc3339(expires),
                "types": types.names(),
            }),
        )?)?;
        ensure!(
            valid_subscription(&made.id),
            t!("zero-access-unexpected-answer")
        );
        Ok(made)
    }
    pub fn push_verify(&self, id: &str, code: &str) -> Result<()> {
        self.push_patch(id, &json!({"verificationCode": code}))
            .map(|_| ())
    }
    /// Keeps subscription `id` until `expires`; when it does expire.
    pub fn push_extend(&self, id: &str, expires: i64) -> Result<i64> {
        let answer = self.push_patch(id, &json!({"expires": rfc3339(expires)}))?;
        let kept: Subscription = serde_json::from_value(answer)?;
        Ok(kept.until())
    }
    fn push_patch(&self, id: &str, patch: &Value) -> Result<Value> {
        ensure!(valid_subscription(id), t!("zero-access-unexpected-answer"));
        self.with_body(
            reqwest::Method::PATCH,
            &format!("/v1/mail/za/push/{id}"),
            patch,
        )
    }
    pub fn push_unsubscribe(&self, id: &str) -> Result<()> {
        ensure!(valid_subscription(id), t!("zero-access-unexpected-answer"));
        match self.send(self.request(reqwest::Method::DELETE, &format!("/v1/mail/za/push/{id}"))?) {
            Ok(_) => Ok(()),
            Err(e) if crate::sync::rest::not_found(&e) => Ok(()),
            Err(e) => Err(e),
        }
    }
    /// Whether the server still has subscription `id`: it drops one whose
    /// endpoint said it was gone.
    pub fn push_kept(&self, id: &str) -> Result<bool> {
        let answer = self.get("/v1/mail/za/push", MOST_LISTED)?;
        Ok(answer["subscriptions"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|s| s["id"].as_str() == Some(id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::rest::test_server::start_raw;
    use std::sync::Arc;

    #[test]
    fn events_and_pushes_are_read_by_id_alone() {
        let said = read(
            br#"{"@type":"ZaStateChange","accountId":"a5","state":"s1","changed":{"m3":88,"c12":4711,"../x":1},
            "destroyed":["m9","e1"],"mailboxesChanged":false,"collectionsChanged":true}"#,
        )
        .unwrap();
        let Said::Change(c) = said else {
            panic!("a change")
        };
        assert_eq!(
            c.changed,
            BTreeMap::from([("m3".to_owned(), 88), ("c12".to_owned(), 4711)])
        );
        assert_eq!(c.destroyed, ["m9"]);
        assert!(c.mail() && c.collections());
        assert!(!Change::default().mail() && !Change::default().collections());
        let all = Change {
            truncated: true,
            ..Default::default()
        };
        assert!(all.mail() && all.collections());
        assert_eq!(
            read(br#"{"@type":"PushVerification","pushSubscriptionId":"zp4","verificationCode":"k"}"#)
                .unwrap(),
            Said::Verification {
                subscription: "zp4".into(),
                code: "k".into()
            }
        );
        for bad in [
            &br#"{"@type":"PushVerification","pushSubscriptionId":"../4","verificationCode":"k"}"#
                [..],
            br#"{"@type":"StateChange","changed":{}}"#,
            b"not json",
        ] {
            assert!(read(bad).is_err());
        }
    }

    #[test]
    fn a_stream_is_followed_from_the_last_state_seen() {
        let server = start_raw(|r| {
            assert!(
                r.path
                    .starts_with("/v1/mail/za/events?types=mail,calendars&ping=")
            );
            let body = if r.header("last-event-id").is_empty() {
                "retry: 5000\n: picacho\n\nid: s1\nevent: state\ndata: {\"@type\":\"ZaStateChange\",\"changed\":{\"m1\":4}}\n\nevent: ping\ndata: {}\n\n"
            } else {
                assert_eq!(r.header("last-event-id"), "s1");
                "retry: 5000\n: picacho\n\n"
            };
            (200, "text/event-stream".into(), body.into(), vec![])
        });
        let api = Api::new(
            &server.base,
            "token",
            native_tls::TlsConnector::new().unwrap(),
        )
        .unwrap();
        let types = Types {
            calendars: true,
            contacts: false,
        };
        let last = Mutex::new(String::new());
        let stop = Arc::new(AtomicBool::new(false));
        let mut heard = Vec::new();
        let mut follow = || {
            api.follow(types, &last, &stop, &mut |c| {
                heard.push(c);
                Ok(())
            })
            .unwrap()
        };
        assert!(follow());
        assert!(follow(), "the opening line alone says it's let through");
        assert_eq!(heard.len(), 1);
        assert_eq!(heard[0].changed["m1"], 4);
        assert_eq!(*last.lock().unwrap(), "s1");
    }
}
