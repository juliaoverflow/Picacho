//! CalDAV and CardDAV sources' changes pushed through the platform's push
//! distributor (WebDAV Push, draft-bitfire-webdav-push; `sync::dav::push`),
//! where the server offers it: each source is one distributor instance
//! (named by a random token, as JMAP's accounts are), whose endpoint each
//! of its calendars and address books is registered with, encrypted to
//! this installation's Web Push keys (`Backend::push_keys`) and signed
//! with the server's VAPID key where it has one.
//!
//! A push names a collection's topic: its source is noted as pushed
//! (`PUSHED`, kept in the store so a push handled by another process
//! counts too) and read again with the window's next tick
//! (`Backend::refresh_pushed_pim`). Registrations last `LIFETIME`, renewed
//! once less than `RENEW` is left, when every instance is registered again
//! (`dav_push_register`, from `push_register`).
use super::Backend;
use super::jmap_push;
use super::pim_sources::Pim;
use crate::manage::model::Account;
use crate::sync::{caldav, carddav, dav};
use anyhow::{Context, Result};

/// Every source's instance and registrations (`Kept`).
const PREFERENCE: &str = "dav_push";
/// The sources pushes said changed, not yet read again.
const PUSHED: &str = "dav_push_pushed";
/// How long a registration is asked to last, and when it is renewed.
const LIFETIME: i64 = 7 * 86_400;
const RENEW: i64 = 2 * 86_400;
/// How long a source whose server offers no push is left before it is
/// asked again.
const RECHECK: i64 = 86_400;
/// The most events (or cards) a source may keep to be read in iOS's
/// notification extension, and the time it has there for its requests
/// (of the 24 seconds the extension gives itself).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
const MOST_IN_EXTENSION: usize = 2000;
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
const EXTENSION_TIME: std::time::Duration = std::time::Duration::from_secs(15);
/// The most collections registered per source, and sources kept.
const MOST_COLLECTIONS: usize = 100;
const MOST_SOURCES: usize = 32;

/// What is kept of the sources' push.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Kept {
    #[serde(default)]
    sources: Vec<Source>,
}

/// One source's instance.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Source {
    /// `calendar` or `contacts`, and the source's id (`""` the first).
    kind: String,
    id: String,
    /// The distributor's name for it (a random UUID).
    token: String,
    /// The endpoint the distributor gave; empty until it did.
    #[serde(default)]
    endpoint: String,
    /// The server's VAPID key it was registered with.
    #[serde(default)]
    vapid: String,
    /// When its server was last asked (Unix seconds), and whether any
    /// collection offered push then.
    #[serde(default)]
    checked: i64,
    #[serde(default)]
    offered: bool,
    #[serde(default)]
    registered: Vec<Registered>,
}

/// A collection subscribed to.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Registered {
    collection: String,
    topic: String,
    /// The registration's URL on the server, and when it expires.
    url: String,
    expires: i64,
    /// The endpoint it was made for.
    endpoint: String,
}

fn kind_name(kind: Pim) -> &'static str {
    match kind {
        Pim::Calendar => "calendar",
        Pim::Contacts => "contacts",
    }
}
fn kind_of(name: &str) -> Pim {
    if name == "contacts" {
        Pim::Contacts
    } else {
        Pim::Calendar
    }
}

/// A source pushed, as kept in `PUSHED`.
fn pushed_key(kind: Pim, id: &str) -> String {
    format!("{}:{id}", kind_name(kind))
}

impl Backend {
    fn dav_push_kept(&self) -> Kept {
        self.store
            .preference(PREFERENCE)
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    fn keep_dav_push(&self, kept: &Kept) -> Result<()> {
        let json = serde_json::to_string(kept)?;
        if self.store.preference(PREFERENCE).as_deref() != Some(json.as_str()) {
            self.store.set_preference(PREFERENCE, &json)?;
        }
        Ok(())
    }
    /// Whether `token` is a CalDAV or CardDAV source's.
    pub(crate) fn dav_push_known(&self, token: &str) -> bool {
        !token.is_empty()
            && self
                .dav_push_kept()
                .sources
                .iter()
                .any(|s| s.token == token)
    }
    /// Every source's token given the distributor.
    pub(crate) fn dav_push_tokens(&self) -> Vec<String> {
        self.dav_push_kept()
            .sources
            .into_iter()
            .map(|s| s.token)
            .filter(|t| !t.is_empty())
            .collect()
    }

    /// The CalDAV and CardDAV sources: their kind and id.
    fn dav_push_sources(&self) -> Vec<(Pim, String)> {
        let calendars = self
            .calendar_source_ids()
            .into_iter()
            .filter(|id| {
                self.in_calendar_source(id, || self.calendar_server().is_some_and(|s| s.dav()))
            })
            .map(|id| (Pim::Calendar, id));
        let books = self
            .contacts_source_ids()
            .into_iter()
            .filter(|id| {
                self.in_contacts_source(id, || {
                    self.contacts_server()
                        .is_some_and(|s| super::calendar::dav_invitations::dav_contacts(&s))
                })
            })
            .map(|id| (Pim::Contacts, id));
        calendars.chain(books).take(MOST_SOURCES).collect()
    }

    /// The source's DAV client and its collections' URLs.
    fn dav_push_client(&self, kind: Pim, id: &str) -> Result<(dav::Client, Vec<url::Url>)> {
        match kind {
            Pim::Calendar => self.in_calendar_source(id, || {
                let server = self
                    .calendar_server()
                    .filter(|s| s.dav())
                    .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
                let client = caldav::dav_client(
                    &server,
                    &self.calendar_password()?,
                    self.calendar_tls(&server)?,
                )?;
                let collections = self
                    .calendars()
                    .iter()
                    .filter(|c| c.delegated_by.is_empty())
                    .filter_map(|c| url::Url::parse(&c.href).ok())
                    .take(MOST_COLLECTIONS)
                    .collect();
                Ok((client, collections))
            }),
            Pim::Contacts => self.in_contacts_source(id, || {
                let server = self
                    .contacts_server()
                    .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
                let client = carddav::dav_client(
                    &server,
                    &self.contacts_password()?,
                    self.contacts_tls(&server)?,
                )?;
                let mut collections: Vec<url::Url> = Vec::new();
                for href in server.books.keys().chain(server.states.keys()) {
                    if let Ok(u) = url::Url::parse(href)
                        && matches!(u.scheme(), "https" | "http")
                        && !collections.contains(&u)
                        && collections.len() < MOST_COLLECTIONS
                    {
                        collections.push(u);
                    }
                }
                Ok((client, collections))
            }),
        }
    }

    /// Registers every CalDAV and CardDAV source whose server offers Web
    /// Push with the distributor (with the server's VAPID key), renews
    /// registrations close to expiring and lets go of the instances of
    /// sources gone. Does nothing without a distributor.
    pub fn dav_push_register(&self) {
        let Some(d) = jmap_push::distributor() else {
            return;
        };
        let mut kept = self.dav_push_kept();
        let wanted = self.dav_push_sources();
        let now = chrono::Utc::now().timestamp();
        // Sources gone: their instances go. Their registrations expire on
        // the server (its sign-in may be gone too).
        let (stay, gone): (Vec<Source>, Vec<Source>) = kept.sources.into_iter().partition(|s| {
            wanted
                .iter()
                .any(|(k, id)| kind_name(*k) == s.kind && *id == s.id)
        });
        for s in gone.iter().filter(|s| !s.token.is_empty()) {
            d.unregister(&s.token);
        }
        kept.sources = stay;
        for (kind, id) in wanted {
            let at = match kept
                .sources
                .iter()
                .position(|s| s.kind == kind_name(kind) && s.id == id)
            {
                Some(at) => at,
                None => {
                    kept.sources.push(Source {
                        kind: kind_name(kind).to_owned(),
                        id: id.clone(),
                        ..Default::default()
                    });
                    kept.sources.len() - 1
                }
            };
            let source = &mut kept.sources[at];
            if !source.offered && source.checked > 0 && now - source.checked < RECHECK {
                continue;
            }
            // Whether its server offers push, and with which key: asked
            // before it has an endpoint, and daily where it offered none.
            if source.endpoint.is_empty() || !source.offered {
                match self.dav_push_offer(kind, &id) {
                    Ok(offer) => {
                        source.checked = now;
                        source.offered = offer.is_some();
                        if let Some(vapid) = offer {
                            if !source.endpoint.is_empty() && source.vapid != vapid {
                                // RFC 9749 §5: a new key, a new endpoint.
                                if !source.token.is_empty() {
                                    d.unregister(&source.token);
                                }
                                source.token.clear();
                                source.endpoint.clear();
                            }
                            source.vapid = vapid;
                        }
                    }
                    Err(e) => {
                        eprintln!("Picacho: WebDAV push: {e:#}");
                        continue;
                    }
                }
                if !source.offered {
                    continue;
                }
            }
            if source.token.is_empty() {
                source.token = uuid::Uuid::new_v4().to_string();
            }
            let (token, vapid, has_endpoint) = (
                source.token.clone(),
                source.vapid.clone(),
                !source.endpoint.is_empty(),
            );
            if let Err(e) = self.keep_dav_push(&kept) {
                eprintln!("Picacho: WebDAV push: {e:#}");
                return;
            }
            if has_endpoint && let Err(e) = self.dav_push_subscribe(&token) {
                eprintln!("Picacho: WebDAV push: {e:#}");
            }
            // UnifiedPush: registering again keeps both ends in step; a
            // new endpoint comes back to `dav_push_endpoint`.
            d.register(&token, Some(vapid.as_str()).filter(|v| !v.is_empty()));
            kept = self.dav_push_kept();
        }
        if let Err(e) = self.keep_dav_push(&kept) {
            eprintln!("Picacho: WebDAV push: {e:#}");
        }
    }

    /// Whether a source's server offers Web Push on any of its
    /// collections: `Some` with its VAPID key (empty for none).
    fn dav_push_offer(&self, kind: Pim, id: &str) -> Result<Option<String>> {
        let (client, collections) = self.dav_push_client(kind, id)?;
        for c in collections {
            if let Ok(Some(support)) = client.push_support(&c) {
                return Ok(Some(support.vapid.unwrap_or_default()));
            }
        }
        Ok(None)
    }

    /// The distributor gave the source `token` names an endpoint: each of
    /// its collections that offers push is registered with it.
    pub(crate) fn dav_push_endpoint(&self, token: &str, endpoint: &str) -> Result<()> {
        let mut kept = self.dav_push_kept();
        let source = kept
            .sources
            .iter_mut()
            .find(|s| !token.is_empty() && s.token == token)
            .with_context(|| t!("manage-jmap-push-no-such-account"))?;
        if source.endpoint != endpoint {
            source.endpoint = endpoint.to_owned();
            self.keep_dav_push(&kept)?;
        }
        self.dav_push_subscribe(token)
    }

    /// Registers the collections of the source `token` names with its
    /// endpoint: those not registered, registered for another endpoint, or
    /// expiring within `RENEW`. Registrations of collections gone, or
    /// that no longer offer push, are removed.
    fn dav_push_subscribe(&self, token: &str) -> Result<()> {
        let Some(source) = self
            .dav_push_kept()
            .sources
            .into_iter()
            .find(|s| s.token == token)
        else {
            return Ok(());
        };
        if source.endpoint.is_empty() {
            return Ok(());
        }
        let kind = kind_of(&source.kind);
        let (client, collections) = self.dav_push_client(kind, &source.id)?;
        let keys = self.push_keys()?;
        let (p256dh, auth) = (keys.p256dh()?, keys.auth());
        let subscriber = dav::push::Subscriber {
            endpoint: &source.endpoint,
            p256dh: &p256dh,
            auth: &auth,
        };
        let now = chrono::Utc::now().timestamp();
        let mut registered: Vec<Registered> = Vec::new();
        for r in &source.registered {
            let gone = !collections.iter().any(|c| c.as_str() == r.collection);
            if gone || r.endpoint != source.endpoint {
                if let Ok(c) = url::Url::parse(&r.collection) {
                    let _ = client.push_unregister(&r.url, &c);
                }
            } else {
                registered.push(r.clone());
            }
        }
        for c in &collections {
            let had = registered.iter().position(|r| r.collection == c.as_str());
            if let Some(i) = had
                && registered[i].expires - now > RENEW
            {
                continue;
            }
            let support = match client.push_support(c) {
                Ok(Some(s)) => s,
                Ok(None) => {
                    if let Some(i) = had {
                        let r = registered.remove(i);
                        let _ = client.push_unregister(&r.url, c);
                    }
                    continue;
                }
                Err(e) => {
                    eprintln!("Picacho: WebDAV push: {e:#}");
                    continue;
                }
            };
            match client.push_register(c, &subscriber, now + LIFETIME) {
                Ok(made) => {
                    let r = Registered {
                        collection: c.to_string(),
                        topic: support.topic,
                        url: made.url,
                        expires: if made.expires > now {
                            made.expires
                        } else {
                            now + LIFETIME
                        },
                        endpoint: source.endpoint.clone(),
                    };
                    match had {
                        Some(i) => registered[i] = r,
                        None => registered.push(r),
                    }
                }
                Err(e) => eprintln!("Picacho: WebDAV push: {e:#}"),
            }
        }
        // Kept again: another thread may have changed the others.
        let mut kept = self.dav_push_kept();
        if let Some(s) = kept.sources.iter_mut().find(|s| s.token == token) {
            s.registered = registered;
            self.keep_dav_push(&kept)?;
        }
        Ok(())
    }

    /// A push for the source `token` names (encrypted, RFC 8291): the
    /// source is noted to be read again where it names one of its
    /// collections. No mail account is checked for it.
    pub(crate) fn dav_push_message(&self, token: &str, body: &[u8]) -> Result<Option<Account>> {
        anyhow::ensure!(
            body.len() <= jmap_push::MOST_PUSH,
            t!("sync-webpush-the-push-message-is-malformed")
        );
        let source = self
            .dav_push_kept()
            .sources
            .into_iter()
            .find(|s| !token.is_empty() && s.token == token)
            .with_context(|| t!("manage-jmap-push-no-such-account"))?;
        let plain = self.push_keys()?.decrypt(body)?;
        let message = dav::push::read_message(&plain)?;
        if source.registered.iter().any(|r| r.topic == message.topic) {
            self.note_dav_pushed(kind_of(&source.kind), &source.id);
        }
        Ok(None)
    }

    /// A push without its message (too large to carry) for the source
    /// `token` names: the source is read again.
    pub(crate) fn dav_push_unread(&self, token: &str) -> bool {
        let Some(source) = self
            .dav_push_kept()
            .sources
            .into_iter()
            .find(|s| !token.is_empty() && s.token == token)
        else {
            return false;
        };
        self.note_dav_pushed(kind_of(&source.kind), &source.id);
        true
    }

    fn note_dav_pushed(&self, kind: Pim, id: &str) {
        let mut pushed: Vec<String> = self
            .store
            .preference(PUSHED)
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default();
        let key = pushed_key(kind, id);
        if pushed.contains(&key) || pushed.len() >= MOST_SOURCES * 2 {
            return;
        }
        pushed.push(key);
        if let Ok(json) = serde_json::to_string(&pushed) {
            let _ = self.store.set_preference(PUSHED, &json);
        }
    }

    /// The sources pushes said changed since last asked (each once).
    pub(crate) fn take_dav_pushed(&self) -> Vec<(Pim, String)> {
        let Some(text) = self
            .store
            .preference(PUSHED)
            .filter(|v| v != "[]" && !v.is_empty())
        else {
            return Vec::new();
        };
        let _ = self.store.set_preference(PUSHED, "[]");
        let pushed: Vec<String> = serde_json::from_str(&text).unwrap_or_default();
        pushed
            .into_iter()
            .filter_map(|k| {
                let (kind, id) = k.split_once(':')?;
                Some((kind_of(kind), id.to_owned()))
            })
            .collect()
    }

    /// Reads now the sources pushes named that keep at most
    /// `MOST_IN_EXTENSION` items, every request done within
    /// `EXTENSION_TIME`: for iOS's notification extension, which has
    /// seconds and little memory, so the calendar is current before the
    /// app next runs. Larger sources, those that couldn't be read in time,
    /// and all of them once `cancel` is set, wait for the app. Returns how
    /// many were read.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub(crate) fn read_small_pushed(&self, cancel: &std::sync::atomic::AtomicBool) -> usize {
        let until = web_time::Instant::now() + EXTENSION_TIME;
        let mut read = crate::sync::jmap::Heard::default();
        let mut done = 0;
        for (kind, id) in self.take_dav_pushed() {
            let size = match kind {
                Pim::Calendar => self.kept_event_count(&id),
                Pim::Contacts => self.kept_card_count(&id),
            };
            let now = !cancel.load(std::sync::atomic::Ordering::Relaxed)
                && size <= MOST_IN_EXTENSION
                && dav::by_deadline(until, || self.read_pushed_source(kind, &id, &mut read))
                    .is_ok();
            if now {
                done += 1;
            } else {
                self.dav_pushed_again(kind, &id);
            }
        }
        done
    }

    /// Notes again sources whose reading failed, for the next tick.
    pub(crate) fn dav_pushed_again(&self, kind: Pim, id: &str) {
        self.note_dav_pushed(kind, id);
    }

    /// The distributor dropped the endpoint of the source `token` names:
    /// its registrations go, and its token (a new one is used next).
    pub(crate) fn dav_push_unregistered(&self, token: &str) -> Result<()> {
        let mut kept = self.dav_push_kept();
        let Some(at) = kept.sources.iter().position(|s| s.token == token) else {
            return Ok(());
        };
        let source = kept.sources.remove(at);
        self.dav_push_remove_registrations(&source);
        self.keep_dav_push(&kept)
    }

    /// The distributor couldn't register the source `token` names: the
    /// next registration uses a new token. Ignored once it had an endpoint.
    pub(crate) fn dav_push_registration_failed(&self, token: &str) -> Result<()> {
        let mut kept = self.dav_push_kept();
        if let Some(s) = kept
            .sources
            .iter_mut()
            .find(|s| s.token == token && s.endpoint.is_empty())
        {
            s.token.clear();
            self.keep_dav_push(&kept)?;
        }
        Ok(())
    }

    /// Removes a source's registrations from its server, best effort.
    fn dav_push_remove_registrations(&self, source: &Source) {
        if source.registered.is_empty() {
            return;
        }
        let Ok((client, _)) = self.dav_push_client(kind_of(&source.kind), &source.id) else {
            return;
        };
        for r in &source.registered {
            if let Ok(c) = url::Url::parse(&r.collection) {
                let _ = client.push_unregister(&r.url, &c);
            }
        }
    }

    /// Instant notifications were turned off: every source's registrations
    /// go from their servers, their instances from the distributor.
    pub(crate) fn dav_push_disable_all(&self) {
        let kept = self.dav_push_kept();
        for s in &kept.sources {
            self.dav_push_remove_registrations(s);
            if let Some(d) = jmap_push::distributor()
                && !s.token.is_empty()
            {
                d.unregister(&s.token);
            }
        }
        let _ = self.store.remove_preference(PREFERENCE);
    }

    /// Whether the source of `kind` and `id` is told of its changes by
    /// push: its server took a registration for each collection that
    /// offered one, and they last a while yet. For Settings.
    pub fn dav_push_live(&self, kind: Pim, id: &str) -> bool {
        let now = chrono::Utc::now().timestamp();
        self.dav_push_kept().sources.iter().any(|s| {
            s.kind == kind_name(kind)
                && s.id == id
                && !s.endpoint.is_empty()
                && !s.registered.is_empty()
                && s.registered.iter().all(|r| r.expires > now)
        })
    }

    // A Web Push instance is a JMAP account's, a zero-access Pinal
    // account's or a DAV source's: what comes for one goes to whichever has
    // its token.

    /// Registers them all with the distributor, subscriptions renewed.
    pub fn web_push_register(&self) {
        self.jmap_push_register();
        self.za_push_register();
        self.dav_push_register();
    }
    /// Every one's subscription goes.
    pub(crate) fn web_push_disable_all(&self) {
        self.jmap_push_disable_all();
        self.za_push_disable_all();
        self.dav_push_disable_all();
    }
    /// The mail account `token` names.
    pub(crate) fn web_push_account(&self, token: &str) -> Result<Account> {
        self.za_push_account(token)
            .or_else(|_| self.push_account(token))
    }
    pub(crate) fn web_push_known(&self, token: &str) -> bool {
        self.dav_push_known(token) || self.web_push_account(token).is_ok()
    }
    /// The distributor dropped `token`'s endpoint.
    #[cfg_attr(
        not(any(target_os = "android", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub(crate) fn web_push_unregistered(&self, token: &str) -> Result<()> {
        if self.dav_push_known(token) {
            return self.dav_push_unregistered(token);
        }
        if self.za_push_account(token).is_ok() {
            return self.za_push_unregistered(token);
        }
        self.jmap_push_unregistered(token)
    }

    /// The distributor (or the relay) gave `token` an endpoint.
    pub(crate) fn web_push_endpoint(&self, token: &str, endpoint: &str) -> Result<()> {
        if self.dav_push_known(token) {
            return self.dav_push_endpoint(token, endpoint);
        }
        if self.za_push_account(token).is_ok() {
            return self.za_push_endpoint(token, endpoint);
        }
        self.jmap_push_endpoint(token, endpoint)
    }
    /// A push for `token`: a mail account to check, if any.
    pub(crate) fn web_push_message(&self, token: &str, body: &[u8]) -> Result<Option<Account>> {
        if self.dav_push_known(token) {
            return self.dav_push_message(token, body);
        }
        if self.za_push_account(token).is_ok() {
            return self.za_push_message(token, body);
        }
        self.jmap_push_message(token, body)
    }
    /// `token` couldn't be registered.
    pub(crate) fn web_push_registration_failed(&self, token: &str) -> Result<()> {
        if self.dav_push_known(token) {
            return self.dav_push_registration_failed(token);
        }
        if self.za_push_account(token).is_ok() {
            return self.za_push_registration_failed(token);
        }
        self.jmap_push_registration_failed(token)
    }
}

#[cfg(test)]
#[path = "dav_push_tests.rs"]
mod tests;
