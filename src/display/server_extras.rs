//! What some mail servers add, in an account's Settings and the reader:
//! notes on folders (IMAP METADATA, RFC 5464), the person's notes on
//! single messages (every account's, kept by `message_notes`: on the IMAP
//! server itself where it has ANNOTATE, RFC 5257), the filter run on mail
//! moved to Junk (IMAPSIEVE,
//! RFC 6785), saved searches kept on the server (FILTERS, RFC 5466):
//! copied there for other apps, listed and removed in Settings, and run
//! on the open folder from the list's filter menu; the list sorted by
//! sender or recipient in the server's order (SORT=DISPLAY, RFC 5957),
//! mail waiting at a relay for a domain (ETRN, RFC 1985; ODMR, RFC 2645),
//! and the health of the account's own domain: SPF, DKIM, DMARC, MX,
//! MTA-STS, DANE, TLS-RPT, BIMI and WKD, checked when asked
//! (`diagnostics::checks::check_domain`). Each shows only where the server
//! offers it, the domain's only for accounts at a domain of their own.
use super::*;
use crate::manage::backend::{KeptSearch, LiveEvent, LiveQuery};
use crate::manage::model::{Folder, Service};
use std::time::Duration;
use web_time::Instant;

/// The most quota roots an account's Settings lists (servers have one or
/// two).
const MAX_SHOWN_ROOTS: usize = 8;
/// The largest storage limit that can be typed, in MB: 1 PB, past any
/// mailbox.
const MAX_LIMIT_MB: u64 = 1 << 30;

/// The most searches kept on the server the filter menu offers.
const MENU_KEPT_SEARCHES: usize = 30;
/// The most listed in an account's Settings.
const SHOWN_KEPT_SEARCHES: usize = 200;
/// The most characters of what a search is for shown beside its name.
const KEPT_SEARCH_ABOUT: usize = 160;
/// How long after the server ordered the list it's asked again for
/// mail it didn't place (new mail), at the soonest.
const ORDER_REFRESH: Duration = Duration::from_secs(30);
/// How long after the server couldn't be asked for its order it's asked
/// again, at the soonest; meanwhile the list is ordered here.
const ORDER_RETRY: Duration = Duration::from_secs(120);

/// What the server's order by name is for: one account's mailbox, one
/// field and direction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OrderKey {
    pub account: String,
    pub mailbox: Mailbox,
    pub sort: list_sort::ListSort,
}

/// The server's order for the open list, sorted by sender or recipient
/// (SORT=DISPLAY, RFC 5957), as last asked.
pub(super) struct ServerOrder {
    pub key: OrderKey,
    /// The order, once the server gave it.
    pub ranks: Option<list_sort::ServerRanks>,
    /// Whether it placed every message of the mailbox.
    pub complete: bool,
    /// Being asked now.
    pub running: bool,
    /// The last ask failed.
    pub failed: bool,
    /// When it was last asked, or answered.
    pub asked: Instant,
}

/// A list kept current by its server (`MailApp::keep_list_live`): one
/// account's folder, in the server's order or as a server search found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LiveKey {
    pub account: String,
    pub mailbox: Mailbox,
    pub query: LiveQuery,
}

/// What a live list told, made ready off the window's thread.
enum LiveNews {
    Ranks(list_sort::ServerRanks),
    Matches,
    Unsupported,
}

/// What the reader knows of a message's note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NoteState {
    /// Read: the note, if it has one.
    Loaded(Option<String>),
    /// The server keeps no notes.
    Unsupported,
}

/// What an account's Settings page has asked its server.
#[derive(Clone, Debug, Default)]
pub(super) struct AccountExtras {
    /// Folders with notes, once shown: (folder, note), or why not.
    pub folder_notes: Option<Result<Vec<(String, String)>, String>>,
    /// The filter run on Junk, once read.
    pub junk_filter: Option<Option<String>>,
    /// The account's domain's health, once checked, or why it couldn't
    /// be.
    pub domain_health: Option<Result<crate::manage::diagnostics::checks::DomainCheck, String>>,
    /// It is being checked.
    pub domain_checking: bool,
    /// When it was last checked (Unix seconds).
    pub domain_checked_at: i64,
    /// The searches kept on the server (FILTERS), once read, or why they
    /// couldn't be.
    pub kept_searches: Option<Result<Vec<KeptSearch>, String>>,
    /// They're being read.
    pub kept_loading: bool,
    /// Every link the server authorized was revoked (RESETKEY).
    pub links_revoked: bool,
    /// The inbox's quota roots and their limits, once shown, or why they
    /// couldn't be.
    pub quota_roots: Option<Result<Vec<crate::sync::transport::QuotaRoot>, String>>,
    /// Work running for the account.
    pub busy: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ExtraAction {
    /// Lists the account's folders' notes.
    ShowFolderNotes(String),
    /// Saves the filter run on Junk as typed, or removes it.
    SaveJunkFilter(String),
    RemoveJunkFilter(String),
    /// Copies the saved searches to the account's server.
    CopySearches(String),
    /// Reads the searches kept on the account's server again.
    ShowKeptSearches(String),
    /// Removes a search kept on the account's server: (account, name).
    RemoveKeptSearch(String, String),
    /// Runs a search kept on the account's server on the open folder:
    /// (account, name).
    RunKeptSearch(String, String),
    /// Keeps the relay domains as typed; asks the relay to send their
    /// mail on (ETRN), or takes it (ODMR).
    SaveRelayDomains(String),
    AskRelay(String),
    TakeRelayed(String),
    /// Checks the account's own domain's health.
    CheckDomainHealth(String),
    /// Revokes every link the account's server authorized (URLAUTH).
    RevokeLinks(String),
    /// Reads the account's storage limits (its quota roots).
    ShowStorageLimits(String),
    /// Sets a quota root's storage limit as typed, or lifts it (empty):
    /// (account, root).
    SetStorageLimit(String, String),
    /// The open message's note: edit, save as typed, remove, cancel.
    EditNote(String),
    SaveNote,
    RemoveNote,
    CancelNote,
}

/// A storage limit typed in MB as KiB for SETQUOTA: `None` (lifted) when
/// empty, refused unless a whole number from 1 to `MAX_LIMIT_MB`.
fn storage_limit_kib(typed: &str) -> Result<Option<u64>, ()> {
    if typed.is_empty() {
        return Ok(None);
    }
    let mb: u64 = typed.parse().map_err(|_| ())?;
    if !(1..=MAX_LIMIT_MB).contains(&mb) {
        return Err(());
    }
    Ok(Some(mb * 1024))
}

/// A note's text as kept: trimmed, none when empty.
fn note_text(text: &str) -> Option<String> {
    let t = text.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

impl MailApp {
    /// Checks account `id`'s own domain on a thread of its own (it waits
    /// on DNS and the web for many seconds; the background executor's few
    /// threads are left to the rest), going the account's network way.
    fn check_domain_health(&mut self, id: &str, cx: &mut Context<Self>) {
        use crate::manage::diagnostics::checks;
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let Some(domain) = checks::email_domain(&a.email) else {
            self.notice(t!("manage-extras-this-account-has-no-domain"), true, cx);
            return;
        };
        let extras = self.account_extras.entry(a.id.clone()).or_default();
        if extras.domain_checking {
            return;
        }
        extras.domain_checking = true;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        let backend = self.backend.clone();
        let account = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-domain-health".into())
            .spawn(move || {
                let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _route = crate::sync::proxy::scope(&account.id);
                    let selectors = backend.dkim_selectors(&account, &domain);
                    let outgoing =
                        checks::outgoing_hosts(&crate::manage::diagnostics::endpoints(&account));
                    checks::check_domain(&domain, &account.email, &selectors, &outgoing)
                }));
                let _ = tx.send(checked.ok());
            });
        let key = a.id.clone();
        if let Err(e) = spawned {
            self.account_extras.entry(key).or_default().domain_checking = false;
            self.notice(format!("{e:#}"), true, cx);
            return;
        }
        cx.spawn(async move |this, cx| {
            let checked = rx.await.ok().flatten();
            let _ = this.update(cx, |this, cx| {
                let extras = this.account_extras.entry(key).or_default();
                extras.domain_checking = false;
                extras.domain_checked_at = chrono::Utc::now().timestamp();
                extras.domain_health = Some(
                    checked
                        .ok_or_else(|| t!("ui-something-went-wrong-while-doing-this").to_owned()),
                );
                cx.notify();
            });
        })
        .detach();
    }

    /// After the account's server notes arrived: what its page shows that
    /// needs asking, asked (the filter on Junk).
    pub(super) fn load_server_extras(&mut self, a: &Account, cx: &mut Context<Self>) {
        if self
            .server_notes
            .get(&a.id)
            .is_some_and(|n| n.server_searches)
        {
            self.load_kept_searches(&a.id, false, cx);
        }
        let offers = self
            .server_notes
            .get(&a.id)
            .is_some_and(|n| n.folder_filters);
        let extras = self.account_extras.entry(a.id.clone()).or_default();
        if !offers || extras.junk_filter.is_some() {
            return;
        }
        extras.junk_filter = Some(None);
        let (account, id) = (a.clone(), a.id.clone());
        self.task(
            cx,
            move |b| b.folder_filter(&account, Folder::Junk),
            move |this, result, cx| {
                if let Ok(found) = result {
                    this.account_extras.entry(id).or_default().junk_filter = Some(found);
                    cx.notify();
                }
            },
        );
    }

    /// Reads the searches kept on account `id`'s server (FILTERS), unless
    /// read already (or being read); `fresh` reads them again. The server
    /// is asked what it offers first where that isn't known yet.
    pub(super) fn load_kept_searches(&mut self, id: &str, fresh: bool, cx: &mut Context<Self>) {
        let Some(a) = self
            .accounts
            .iter()
            .find(|a| a.id == id && a.imap() && !a.incoming_host.is_empty())
            .cloned()
        else {
            return;
        };
        if self.account_blocked(id)
            || self
                .server_notes
                .get(id)
                .is_some_and(|n| !n.server_searches)
        {
            return;
        }
        let extras = self.account_extras.entry(id.to_owned()).or_default();
        if extras.kept_loading || (!fresh && extras.kept_searches.is_some()) {
            return;
        }
        extras.kept_loading = true;
        let known = self.server_notes.get(id).cloned();
        let key = id.to_owned();
        self.task(
            cx,
            move |b| {
                let notes = match known {
                    Some(n) => n,
                    None => b.server_notes(&a)?,
                };
                let kept = if notes.server_searches {
                    b.kept_searches(&a)?
                } else {
                    Vec::new()
                };
                Ok((notes, kept))
            },
            move |this, result, cx| {
                let extras = this.account_extras.entry(key.clone()).or_default();
                extras.kept_loading = false;
                match result {
                    Ok((notes, kept)) => {
                        extras.kept_searches = Some(Ok(kept));
                        this.server_notes.entry(key).or_insert(notes);
                    }
                    Err(e) => extras.kept_searches = Some(Err(format!("{e:#}"))),
                }
                cx.notify();
            },
        );
    }

    /// The searches kept on the open account's server that can be run on
    /// the open folder now, as read (at most `MENU_KEPT_SEARCHES`): the
    /// account, and each search.
    pub(super) fn kept_search_choices(&self) -> Option<(String, &[KeptSearch])> {
        let a = self.server_searchable().filter(|a| a.imap())?;
        if self.local_results.is_some() {
            return None;
        }
        let Some(Ok(kept)) = self
            .account_extras
            .get(&a.id)
            .and_then(|e| e.kept_searches.as_ref())
        else {
            return None;
        };
        let kept = &kept[..kept.len().min(MENU_KEPT_SEARCHES)];
        (!kept.is_empty()).then_some((a.id, kept))
    }

    /// A search kept on the server, as the menu and the palette name it.
    pub(super) fn kept_search_label(k: &KeptSearch) -> String {
        if k.shared {
            t!("server-extras-shared-search-in-menu", name = k.name.clone())
        } else {
            t!("server-extras-kept-search-in-menu", name = k.name.clone())
        }
    }

    /// What a search kept on the server is for (its description, else its
    /// criteria), short enough to show: a server's value can be 64 KB.
    pub(super) fn kept_search_about(k: &KeptSearch) -> String {
        let about = k.description.as_deref().unwrap_or(&k.criteria);
        let mut short: String = about.chars().take(KEPT_SEARCH_ABOUT).collect();
        if short.len() < about.len() {
            short.push('…');
        }
        short
    }

    /// The filter menu's searches kept on the open account's server, to
    /// run on the open folder; the one shown checked.
    pub(super) fn kept_search_entries(&self) -> Vec<Entry> {
        let Some((account, kept)) = self.kept_search_choices() else {
            return Vec::new();
        };
        let shown = self.current_kept_search().and_then(|s| s.filter.as_deref());
        let mut entries = vec![Entry::Separator];
        entries.extend(kept.iter().map(|k| Entry::Item {
            label: Self::kept_search_label(k).into(),
            icon: "cloud",
            action: Action::ServerExtras(ExtraAction::RunKeptSearch(
                account.clone(),
                k.name.clone(),
            )),
            checked: shown == Some(k.name.as_str()),
            danger: false,
            swatch: None,
        }));
        entries
    }

    // The server's order.

    /// What the open list's server order would be for, where the list is
    /// sorted as the server can sort (`ListSort::server_sort`) and shows
    /// one folder of an IMAP or JMAP account not known to lack it. By subject or
    /// size, which are ordered as well here, only while rows aren't
    /// listed yet (or the server's order is in use already, so the list
    /// doesn't change order as the last ones are filled).
    pub(super) fn server_order_key(&self) -> Option<OrderKey> {
        let by = self.list_sort.server_sort()?;
        if self.local_results.is_some() || self.waiting_open || self.summary_open {
            return None;
        }
        let mailbox = self.mailbox();
        if mailbox.folder().is_virtual() {
            return None;
        }
        let a = self.server_searchable()?;
        // IMAP's SORT, or a JMAP server's Email/query `sort`.
        let sorts = (a.imap() && !a.incoming_host.is_empty())
            || a.provider == crate::manage::model::Provider::Jmap;
        if !sorts
            || self
                .server_order_unsupported
                .contains(&(a.id.clone(), by.needs_display()))
            || self.account_blocked(&a.id)
        {
            return None;
        }
        let key = OrderKey {
            account: a.id,
            mailbox,
            sort: self.list_sort,
        };
        let wanted = by.needs_display()
            || self.server_order_pending
            || self.server_order.as_ref().is_some_and(|o| o.key == key);
        wanted.then_some(key)
    }

    /// Whether the list shows the server's order now.
    pub(super) fn server_ordered(&self) -> bool {
        self.server_order_key().is_some_and(|key| {
            self.server_order
                .as_ref()
                .is_some_and(|o| o.key == key && o.ranks.is_some())
        })
    }

    /// After the list changed (`server_order_check`): asks the server for
    /// its order where the list wants one it hasn't got, or has mail the
    /// order didn't place, not more often than `ORDER_REFRESH`.
    pub(super) fn fetch_server_order(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.server_order_check) {
            return;
        }
        let Some(key) = self.server_order_key() else {
            return;
        };
        if let Some(o) = self.server_order.as_ref().filter(|o| o.key == key) {
            if o.running {
                return;
            }
            let since = o.asked.elapsed();
            if o.failed {
                // Asked again with the list's next change past then.
                if since < ORDER_RETRY {
                    return;
                }
            } else {
                let Some(ranks) = &o.ranks else {
                    return;
                };
                let misses = o.complete
                    && self
                        .visible
                        .iter()
                        .filter_map(|&i| self.messages.entry(i))
                        .any(|m| ranks.misses(m));
                if !misses {
                    return;
                }
                if since < ORDER_REFRESH {
                    self.wake_server_order(ORDER_REFRESH - since, cx);
                    return;
                }
            }
        }
        self.ask_server_order(key, cx);
    }

    /// Looks at the server's order again after `delay`.
    fn wake_server_order(&mut self, delay: Duration, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.server_order_wake, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |this, cx| {
                this.server_order_wake = false;
                this.server_order_check = true;
                cx.notify();
            });
        })
        .detach();
    }

    /// Asks the server for the order `key` names; the list is ordered here
    /// meanwhile (or by the order it gave before).
    fn ask_server_order(&mut self, key: OrderKey, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == key.account).cloned() else {
            return;
        };
        match self.server_order.as_mut().filter(|o| o.key == key) {
            Some(o) => o.running = true,
            None => {
                self.server_order = Some(ServerOrder {
                    key: key.clone(),
                    ranks: None,
                    complete: false,
                    running: true,
                    failed: false,
                    asked: Instant::now(),
                });
            }
        }
        let Some(by) = key.sort.server_sort() else {
            return;
        };
        let descending = key.sort.descending;
        let mailbox = key.mailbox.clone();
        self.task(
            cx,
            move |b| {
                // The lookup table is made here, off the window's thread.
                Ok(b.server_order(&a, &mailbox, by, descending)?.map(|order| {
                    let ranks = list_sort::ServerRanks::new(
                        &a.id,
                        order.prefix,
                        order.remote,
                        &order.uids,
                        &order.ids,
                    );
                    (ranks, order.complete)
                }))
            },
            move |this, result, cx| {
                let Some(o) = this.server_order.as_mut().filter(|o| o.key == key) else {
                    return;
                };
                o.running = false;
                o.asked = Instant::now();
                match result {
                    Ok(Some((ranks, complete))) => {
                        o.ranks = Some(ranks);
                        o.complete = complete;
                        o.failed = false;
                    }
                    // Not asked again this session: the list is ordered here.
                    Ok(None) => {
                        this.server_order_unsupported
                            .insert((key.account.clone(), by.needs_display()));
                        this.server_order = None;
                    }
                    // An order given before stays until asked again.
                    Err(_) => o.failed = true,
                }
                this.filter(cx);
                cx.notify();
            },
        );
    }

    /// The list the open view wants kept current by its server, if any:
    /// a server search of one IMAP folder shown (also while it's asked
    /// again), else the server's order the list shows.
    fn wanted_live(&self, cx: &Context<Self>) -> Option<LiveKey> {
        if self.retired {
            return None;
        }
        if let Some(s) = self.server_search.as_ref().filter(|s| {
            s.error.is_none()
                && Some(&s.account) == self.account.as_ref()
                && s.mailbox == self.mailbox()
                && !s.mailbox.folder().is_virtual()
                && s.mailbox.folder() != Folder::Drafts
                && !self.live_unsupported.contains(&(s.account.clone(), true))
                && !self.account_blocked(&s.account)
        }) {
            let shown = match &s.filter {
                Some(_) => self.search_open,
                None => s.query == Self::value(&self.search, cx).trim(),
            };
            let imap = self
                .accounts
                .iter()
                .any(|a| a.id == s.account && a.imap() && !a.incoming_host.is_empty());
            if shown && imap {
                return Some(LiveKey {
                    account: s.account.clone(),
                    mailbox: s.mailbox.clone(),
                    query: LiveQuery::Search {
                        query: s.query.clone(),
                        filter: s.filter.clone(),
                    },
                });
            }
        }
        let key = self.server_order_key()?;
        let by = key.sort.server_sort()?;
        let ordered = self
            .server_order
            .as_ref()
            .is_some_and(|o| o.key == key && o.ranks.is_some() && !o.failed);
        if !ordered
            || self
                .live_unsupported
                .contains(&(key.account.clone(), false))
        {
            return None;
        }
        Some(LiveKey {
            account: key.account,
            mailbox: key.mailbox,
            query: LiveQuery::Order {
                by,
                descending: key.sort.descending,
            },
        })
    }

    /// Keeps the list shown current through its server where it can
    /// (CONTEXT=SORT and CONTEXT=SEARCH, RFC 5267: `Backend::keep_live`),
    /// on a connection of its own, ending it when another list shows.
    /// Looked at as the window draws: it compares, and asks the backend
    /// only when the list changed.
    pub(super) fn keep_list_live(&mut self, cx: &mut Context<Self>) {
        let wanted = self.wanted_live(cx);
        let current = self.live_list.as_ref().map(|(key, _)| key);
        if wanted.as_ref() == current && (wanted.is_none() || self.backend.keeps_live()) {
            return;
        }
        // Ended first, so the new one never meets the old one's.
        self.backend.stop_live();
        self.live_list = None;
        let Some(key) = wanted else {
            return;
        };
        let Some(a) = self.accounts.iter().find(|a| a.id == key.account).cloned() else {
            return;
        };
        self.live_lists += 1;
        let number = self.live_lists;
        let (news, mut heard) = futures::channel::mpsc::unbounded::<LiveNews>();
        let account = a.id.clone();
        self.backend
            .keep_live(&a, key.mailbox.clone(), key.query.clone(), move |event| {
                // The lookup table is made here, off the window's thread.
                let told = match event {
                    LiveEvent::Order(o) => LiveNews::Ranks(list_sort::ServerRanks::new(
                        &account, o.prefix, o.remote, &o.uids, &o.ids,
                    )),
                    LiveEvent::Matches => LiveNews::Matches,
                    LiveEvent::Unsupported => LiveNews::Unsupported,
                };
                drop(news.unbounded_send(told));
            });
        self.live_list = Some((key, number));
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some(told) = heard.next().await {
                if this
                    .update(cx, |this, cx| this.live_news(number, told, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    /// What the live list numbered `number` told.
    fn live_news(&mut self, number: u64, told: LiveNews, cx: &mut Context<Self>) {
        let Some((key, _)) = self.live_list.as_ref().filter(|(_, n)| *n == number) else {
            return;
        };
        let key = key.clone();
        match told {
            LiveNews::Ranks(ranks) => {
                let LiveQuery::Order { by, descending } = key.query else {
                    return;
                };
                let Some(o) = self.server_order.as_mut().filter(|o| {
                    o.key.account == key.account
                        && o.key.mailbox == key.mailbox
                        && o.key.sort.server_sort() == Some(by)
                        && o.key.sort.descending == descending
                }) else {
                    return;
                };
                o.ranks = Some(ranks);
                o.complete = true;
                o.failed = false;
                o.asked = Instant::now();
                self.filter(cx);
                cx.notify();
            }
            LiveNews::Matches => {
                let Some(s) = self.server_search.as_ref().filter(|s| !s.running) else {
                    return;
                };
                match s.filter.clone() {
                    Some(name) => self.rerun_kept_search(s.account.clone(), name, cx),
                    None => self.search_server(cx),
                }
            }
            LiveNews::Unsupported => {
                let search = matches!(key.query, LiveQuery::Search { .. });
                self.live_unsupported.insert((key.account, search));
                self.live_list = None;
                self.backend.stop_live();
                cx.notify();
            }
        }
    }

    /// Fills the store's record of when senders were first heard from
    /// (for RRVS, RFC 7293) from the mail kept before it was, in the
    /// background, a batch at a time, with pauses for other work.
    pub(super) fn fill_first_heard(&mut self, cx: &mut Context<Self>) {
        let store = self.backend.store.clone();
        cx.spawn(async move |this, cx| {
            loop {
                let store = store.clone();
                let done = cx
                    .background_executor()
                    .spawn(async move { store.fill_first_heard(2_000) })
                    .await;
                let gone = this.update(cx, |this, _| this.retired).unwrap_or(true);
                match done {
                    Ok(n) if n > 0 && !gone => {}
                    Ok(_) => return,
                    Err(e) => {
                        eprintln!(
                            "Picacho: couldn't note when senders were first heard from: {e:#}"
                        );
                        return;
                    }
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(100))
                    .await;
            }
        })
        .detach();
    }

    /// The rows an account's Settings page has for what its servers add.
    pub(super) fn server_extras_rows(&self, a: &Account, cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        let notes = self.server_notes.get(&a.id).cloned().unwrap_or_default();
        let extras = self.account_extras.get(&a.id).cloned().unwrap_or_default();
        let act = |action: ExtraAction| Action::ServerExtras(action);
        let mut rows = Vec::new();
        if notes.folder_notes {
            let caption = match &extras.folder_notes {
                None => t!("server-extras-folder-notes-caption").to_owned(),
                Some(Ok(list)) if list.is_empty() => {
                    t!("server-extras-no-folder-has-a-note").to_owned()
                }
                Some(Ok(_)) => String::new(),
                Some(Err(e)) => e.clone(),
            };
            let mut row = div().flex().flex_col().gap_2().child(self.setting_row(
                t!("server-extras-folder-notes"),
                &caption,
                self.button(
                    format!("folder-notes-{}", a.id),
                    t!("server-extras-show"),
                    "list",
                    act(ExtraAction::ShowFolderNotes(a.id.clone())),
                    false,
                    cx,
                ),
            ));
            if let Some(Ok(list)) = &extras.folder_notes {
                row = row.children(
                    list.iter()
                        .take(200)
                        .enumerate()
                        .map(|(i, (folder, note))| {
                            div()
                                .id(SharedString::from(format!("folder-note-{i}")))
                                .flex()
                                .gap_2()
                                .text_size(c.ts(12.))
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(crate::sync::transport::decode_name(folder)),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_color(rgb(c.muted))
                                        .whitespace_normal()
                                        .child(note.clone()),
                                )
                        }),
                );
            }
            rows.push(row.into_any_element());
        }
        if notes.folder_filters {
            let caption = match &extras.junk_filter {
                Some(Some(script)) => t!("server-extras-junk-filter-now", script = script.clone()),
                _ => t!("server-extras-junk-filter-caption").to_owned(),
            };
            rows.push(
                self.setting(
                    t!("server-extras-junk-filter"),
                    &caption,
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("junk-filter-name")
                                .debug_selector(|| "junk-filter-name".into())
                                .w(px(200.))
                                .max_w_full()
                                .child(field(
                                    Input::new(self.junk_filter_input.shown(cx)),
                                    c,
                                    extras.busy,
                                )),
                        )
                        .child(self.button(
                            format!("junk-filter-save-{}", a.id),
                            t!("server-extras-save"),
                            "check",
                            act(ExtraAction::SaveJunkFilter(a.id.clone())),
                            false,
                            cx,
                        ))
                        .when(matches!(extras.junk_filter, Some(Some(_))), |d| {
                            d.child(self.button(
                                format!("junk-filter-remove-{}", a.id),
                                t!("server-extras-remove"),
                                "close",
                                act(ExtraAction::RemoveJunkFilter(a.id.clone())),
                                false,
                                cx,
                            ))
                        }),
                )
                .into_any_element(),
            );
        }
        if notes.server_searches {
            rows.push(self.kept_searches_row(a, &extras, cx));
        }
        if notes.url_keys {
            let caption = if extras.links_revoked {
                t!("server-extras-links-revoked")
            } else {
                t!("server-extras-links-caption")
            };
            rows.push(
                self.setting_row(
                    t!("server-extras-links-to-your-mail"),
                    caption,
                    self.button(
                        format!("revoke-links-{}", a.id),
                        t!("server-extras-revoke-links"),
                        "close",
                        act(ExtraAction::RevokeLinks(a.id.clone())),
                        false,
                        cx,
                    ),
                )
                .into_any_element(),
            );
        }
        if notes.storage_limits {
            rows.push(self.storage_limits_row(a, &extras, cx));
        }
        let (etrn, atrn) = self.backend.relay_offer(&a.id);
        let domains = self.backend.relay_domains(&a.id);
        if etrn || atrn || !domains.is_empty() {
            let caption = if domains.is_empty() {
                t!("server-extras-relay-caption").to_owned()
            } else {
                t!(
                    "server-extras-relay-domains-now",
                    domains = domains.join(", ")
                )
            };
            rows.push(
                self.setting(
                    t!("server-extras-mail-waiting-at-a-relay"),
                    &caption,
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("relay-domains")
                                .debug_selector(|| "relay-domains".into())
                                .w(px(220.))
                                .max_w_full()
                                .child(field(
                                    Input::new(self.relay_domains_input.shown(cx)),
                                    c,
                                    extras.busy,
                                )),
                        )
                        .child(self.button(
                            format!("relay-save-{}", a.id),
                            t!("server-extras-save"),
                            "check",
                            act(ExtraAction::SaveRelayDomains(a.id.clone())),
                            false,
                            cx,
                        ))
                        .when(etrn && !domains.is_empty(), |d| {
                            d.child(self.button(
                                format!("relay-ask-{}", a.id),
                                t!("server-extras-ask-to-send-it"),
                                "send",
                                act(ExtraAction::AskRelay(a.id.clone())),
                                false,
                                cx,
                            ))
                        })
                        .when(atrn && a.imap() && !domains.is_empty(), |d| {
                            d.child(self.button(
                                format!("relay-take-{}", a.id),
                                t!("server-extras-take-it-now"),
                                "download",
                                act(ExtraAction::TakeRelayed(a.id.clone())),
                                false,
                                cx,
                            ))
                        }),
                )
                .into_any_element(),
            );
        }
        // Your own domain's: what servers delivering to it, and checking
        // mail from it, find.
        if a.service == Service::Other
            && let Some(domain) = crate::manage::diagnostics::checks::email_domain(&a.email)
        {
            rows.push(self.domain_health_row(a, &domain, &extras, cx));
        }
        rows
    }

    /// Settings' row for the storage limits the sign-in may set (QUOTASET):
    /// a Show button, then each quota root with what it holds and allows,
    /// a field for a new limit in MB (empty lifts it) and a Set button.
    fn storage_limits_row(
        &self,
        a: &Account,
        extras: &AccountExtras,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let act = |action: ExtraAction| Action::ServerExtras(action);
        let caption = match &extras.quota_roots {
            Some(Ok(roots)) if roots.is_empty() => t!("server-extras-no-storage-limits"),
            Some(Err(e)) => e.as_str(),
            _ => t!("server-extras-storage-limits-caption"),
        };
        let mut row = div().flex().flex_col().gap_2().child(self.setting_row(
            t!("server-extras-storage-limits"),
            caption,
            self.button(
                format!("storage-limits-{}", a.id),
                t!("server-extras-show"),
                "list",
                act(ExtraAction::ShowStorageLimits(a.id.clone())),
                false,
                cx,
            ),
        ));
        if let Some(Ok(roots)) = &extras.quota_roots
            && !roots.is_empty()
        {
            row = row.child(
                div()
                    .id("storage-limit-mb")
                    .debug_selector(|| "storage-limit-mb".into())
                    .w(px(140.))
                    .max_w_full()
                    .child(field(
                        Input::new(self.storage_limit_input.shown(cx)),
                        c,
                        extras.busy,
                    )),
            );
            row = row.children(
                roots
                    .iter()
                    .take(MAX_SHOWN_ROOTS)
                    .enumerate()
                    .map(|(i, root)| {
                        let name = if root.name.is_empty() {
                            t!("server-extras-whole-account").to_owned()
                        } else {
                            root.name.clone()
                        };
                        let now = match root.quota.filter(|q| q.limit_kib > 0) {
                            Some(q) => t!(
                                "server-extras-storage-limit-now",
                                used = super::storage::size_text(q.used_kib.saturating_mul(1024)),
                                limit = super::storage::size_text(q.limit_kib.saturating_mul(1024))
                            ),
                            None => t!("server-extras-no-storage-limit").to_owned(),
                        };
                        div()
                            .id(SharedString::from(format!("quota-root-{i}")))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(12.))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(name),
                            )
                            .child(div().min_w_0().text_color(rgb(c.muted)).child(now))
                            .child(self.button(
                                format!("storage-limit-set-{}-{i}", a.id),
                                t!("server-extras-set-limit"),
                                "check",
                                act(ExtraAction::SetStorageLimit(
                                    a.id.clone(),
                                    root.name.clone(),
                                )),
                                false,
                                cx,
                            ))
                    }),
            );
        }
        row.into_any_element()
    }

    /// Settings' row for the account's domain's health: a Check button,
    /// then a table of each check, how it came out, and what was found.
    fn domain_health_row(
        &self,
        a: &Account,
        domain: &str,
        extras: &AccountExtras,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let caption = match &extras.domain_health {
            Some(Err(e)) => e.clone(),
            Some(Ok(_)) => t!(
                "diagnostics-checked-at",
                when = {
                    use crate::i18n::dates::Local as _;
                    chrono::DateTime::from_timestamp(extras.domain_checked_at, 0)
                        .map(|t| t.with_timezone(&chrono::Local).local(t!("dates-full")))
                        .unwrap_or_default()
                }
            ),
            None => t!("server-extras-domain-health-caption").to_owned(),
        };
        let mut row = div()
            .id(SharedString::from(format!("domain-health-{}", a.id)))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                self.setting_row(
                    &t!(
                        "server-extras-domain-health-for",
                        domain = domain.to_owned()
                    ),
                    &caption,
                    self.button(
                        format!("domain-health-check-{}", a.id),
                        if extras.domain_checking {
                            t!("diagnostics-checking")
                        } else {
                            t!("server-extras-check")
                        },
                        "shield",
                        Action::ServerExtras(ExtraAction::CheckDomainHealth(a.id.clone())),
                        false,
                        cx,
                    )
                    .when(extras.domain_checking, |d| d.opacity(0.6)),
                ),
            );
        if let Some(Ok(found)) = &extras.domain_health {
            let grade_word = |g: crate::manage::diagnostics::checks::Grade| {
                use crate::manage::diagnostics::checks::Grade;
                match g {
                    Grade::Good => t!("server-extras-health-good"),
                    Grade::Weak => t!("server-extras-health-weak"),
                    Grade::Bad => t!("server-extras-health-bad"),
                    Grade::Absent => t!("server-extras-health-absent"),
                    Grade::Unknown => t!("server-extras-health-unknown"),
                }
            };
            let header = div()
                .flex()
                .gap_2()
                .text_size(c.ts(11.))
                .text_color(rgb(c.muted))
                .font_weight(FontWeight::MEDIUM)
                .border_b_1()
                .border_color(rgb(c.border))
                .pb_1()
                .child(
                    div()
                        .w(px(72.))
                        .flex_shrink_0()
                        .child(t!("server-extras-health-check")),
                )
                .child(
                    div()
                        .w(px(120.))
                        .flex_shrink_0()
                        .child(t!("server-extras-health-result")),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(t!("server-extras-health-details")),
                );
            let table = div()
                .id(SharedString::from(format!("domain-health-table-{}", a.id)))
                .debug_selector(|| "domain-health-table".into())
                .role(Role::Table)
                .aria_label(t!(
                    "server-extras-domain-health-for",
                    domain = domain.to_owned()
                ))
                .flex()
                .flex_col()
                .gap_1()
                .child(header)
                .children(
                    crate::manage::diagnostics::checks::health(found)
                        .into_iter()
                        .enumerate()
                        .map(|(i, r)| {
                            let tone = self.grade_tone(r.grade);
                            div()
                                .id(SharedString::from(format!("domain-health-{i}")))
                                .role(Role::Row)
                                .aria_label(SharedString::from(format!(
                                    "{}: {}. {}",
                                    r.name,
                                    grade_word(r.grade),
                                    r.details.join(". ")
                                )))
                                .flex()
                                .gap_2()
                                .text_size(c.ts(12.))
                                .child(
                                    div()
                                        .w(px(72.))
                                        .flex_shrink_0()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(r.name),
                                )
                                .child(
                                    div()
                                        .w(px(120.))
                                        .flex_shrink_0()
                                        .text_color(rgb(tone))
                                        .child(grade_word(r.grade)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .text_color(rgb(c.muted))
                                        .children(
                                            r.details
                                                .into_iter()
                                                .map(|line| div().whitespace_normal().child(line)),
                                        ),
                                )
                        }),
                );
            row = row.child(table);
        }
        row.into_any_element()
    }

    /// Settings' row for the searches kept on the account's server: copy
    /// the saved searches there, read what's there, remove one.
    fn kept_searches_row(
        &self,
        a: &Account,
        extras: &AccountExtras,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let act = |action: ExtraAction| Action::ServerExtras(action);
        let copyable = self
            .org
            .saved_searches
            .iter()
            .any(|s| !s.scoped() && !s.query.is_empty());
        let caption = match &extras.kept_searches {
            Some(Ok(kept)) if kept.is_empty() => {
                t!("server-extras-no-searches-are-kept-on-the-server").to_owned()
            }
            Some(Err(e)) => e.clone(),
            _ => t!("server-extras-saved-searches-caption").to_owned(),
        };
        let buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .when(copyable, |d| {
                d.child(self.button(
                    format!("copy-searches-{}", a.id),
                    t!("server-extras-copy-to-server"),
                    "upload",
                    act(ExtraAction::CopySearches(a.id.clone())),
                    false,
                    cx,
                ))
            })
            .child(self.button(
                format!("kept-searches-show-{}", a.id),
                if extras.kept_searches.is_some() {
                    t!("server-extras-read-again")
                } else {
                    t!("server-extras-show")
                },
                "list",
                act(ExtraAction::ShowKeptSearches(a.id.clone())),
                false,
                cx,
            ))
            .when(extras.kept_loading, |d| d.child(spinner(12., c.accent)));
        let mut row = div().flex().flex_col().gap_2().child(self.setting(
            t!("server-extras-saved-searches-on-the-server"),
            &caption,
            buttons,
        ));
        if let Some(Ok(kept)) = &extras.kept_searches {
            row = row.children(
                kept.iter()
                    .take(SHOWN_KEPT_SEARCHES)
                    .enumerate()
                    .map(|(i, k)| {
                        let about = Self::kept_search_about(k);
                        div()
                            .id(SharedString::from(format!("kept-search-{i}")))
                            .debug_selector(move || format!("kept-search-{i}"))
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(12.))
                            .child(icon_el("cloud", 12., c.muted))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .max_w(px(200.))
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(k.name.clone()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(rgb(c.muted))
                                    .child(about),
                            )
                            // Shared with everyone: the administrators' to remove.
                            .when(k.shared, |d| {
                                d.child(
                                    div()
                                        .flex_shrink_0()
                                        .text_color(rgb(c.muted))
                                        .child(t!("server-extras-shared-with-everyone")),
                                )
                            })
                            .when(!k.shared, |d| {
                                d.child(self.button(
                                    format!("kept-search-remove-{i}"),
                                    t!("server-extras-remove"),
                                    "close",
                                    act(ExtraAction::RemoveKeptSearch(
                                        a.id.clone(),
                                        k.name.clone(),
                                    )),
                                    false,
                                    cx,
                                ))
                            })
                    }),
            );
        }
        row.into_any_element()
    }

    /// Reads the open message's note: at once as kept here (shared with
    /// the account's other computers, or on this computer alone), then, on
    /// an IMAP server that keeps notes on messages itself (ANNOTATE), as
    /// that server has it.
    pub(super) fn check_message_note(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if self.message_notes.contains_key(&m.id) {
            return;
        }
        if self.message_notes.len() > 2_000 {
            self.message_notes.clear();
        }
        // A row not listed yet: nothing to note on.
        if m.pending || m.id.is_empty() {
            self.message_notes
                .insert(m.id.clone(), NoteState::Unsupported);
            return;
        }
        let here = self.backend.message_note_here(&m.account, m);
        self.message_notes
            .insert(m.id.clone(), NoteState::Loaded(here));
        // Its server may keep it itself.
        let a = self.account_of(m).filter(|a| {
            a.imap()
                && m.uid != 0
                && !m.remote_folder.is_empty()
                && !self.account_blocked(&a.id)
                && self.server_notes.get(&a.id).is_none_or(|n| n.message_notes)
        });
        let Some(a) = a else {
            return;
        };
        let (id, mail) = (m.id.clone(), m.clone());
        self.task(
            cx,
            move |b| b.message_note(&a, &mail),
            move |this, result, cx| {
                // Not read: what's kept here stays shown.
                if let Ok(note) = result
                    && this.note_editing.as_deref() != Some(id.as_str())
                {
                    let changed =
                        this.message_notes.get(&id) != Some(&NoteState::Loaded(note.clone()));
                    this.message_notes.insert(id, NoteState::Loaded(note));
                    if changed {
                        this.note_keys.borrow_mut().clear();
                        cx.notify();
                    }
                }
            },
        );
    }

    /// Forgets the notes the reader has read, to read them again (another
    /// computer changed some).
    pub(super) fn reread_message_notes(&mut self) {
        let editing = self.note_editing.clone();
        self.message_notes
            .retain(|id, _| editing.as_deref() == Some(id.as_str()));
        self.note_keys.borrow_mut().clear();
    }

    /// Whether message `m` has a note, for its row in the list: the keys
    /// of each account's notes read once, until notes change.
    pub(super) fn has_message_note(&self, m: &Mail) -> bool {
        if m.pending || m.id.is_empty() {
            return false;
        }
        // A memo another mail app keeps on it (RFC 9979 §5).
        if m.keywords()
            .contains(crate::manage::keywords::Keywords::HAS_MEMO)
        {
            return true;
        }
        let mut cache = self.note_keys.borrow_mut();
        // Bounded: one set per account (and Local Folders' folders) shown.
        if cache.len() > 64 {
            cache.clear();
        }
        let keys = cache
            .entry(m.account.to_string())
            .or_insert_with(|| self.backend.message_note_keys(&m.account));
        !keys.is_empty() && keys.contains(&crate::manage::backend::message_notes::note_key(m))
    }

    /// The reader's line with the message's note, and its editor.
    pub(super) fn message_note_line(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        let NoteState::Loaded(note) = self.message_notes.get(&m.id)? else {
            return None;
        };
        let c = self.colors();
        let act = |action: ExtraAction| Action::ServerExtras(action);
        if self.note_editing.as_deref() == Some(m.id.as_str()) {
            return Some(
                div()
                    .id("message-note-editor")
                    .mt_3()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("message-note-text")
                            .debug_selector(|| "message-note-text".into())
                            .flex_1()
                            .min_w(px(200.))
                            .h(px(90.))
                            .child(
                                textarea_field(Textarea::new(&self.message_note_input), c, false)
                                    .h_full(),
                            ),
                    )
                    .child(self.button(
                        "message-note-save",
                        t!("server-extras-save"),
                        "check",
                        act(ExtraAction::SaveNote),
                        true,
                        cx,
                    ))
                    .when(note.is_some(), |d| {
                        d.child(self.button(
                            "message-note-remove",
                            t!("server-extras-remove"),
                            "trash",
                            act(ExtraAction::RemoveNote),
                            false,
                            cx,
                        ))
                    })
                    .child(self.button(
                        "message-note-cancel",
                        t!("server-extras-cancel"),
                        "",
                        act(ExtraAction::CancelNote),
                        false,
                        cx,
                    ))
                    .into_any_element(),
            );
        }
        Some(match note {
            Some(text) => div()
                .id("message-note")
                .debug_selector(|| "message-note".into())
                .mt_3()
                .px_3()
                .py_2()
                .rounded(px(radius_sm()))
                .bg(rgb(c.raised))
                .flex()
                .items_start()
                .gap_2()
                .text_size(c.ts(12.))
                .child(icon_el("text", 13., c.muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_normal()
                        .child(text.clone()),
                )
                .child(self.button(
                    "message-note-edit",
                    t!("server-extras-edit"),
                    "",
                    act(ExtraAction::EditNote(m.id.clone())),
                    false,
                    cx,
                ))
                .into_any_element(),
            None => div()
                .mt_3()
                .flex()
                .child(self.button(
                    "message-note-add",
                    t!("server-extras-add-note"),
                    "text",
                    act(ExtraAction::EditNote(m.id.clone())),
                    false,
                    cx,
                ))
                .into_any_element(),
        })
    }

    /// Runs `job` for account `id`, marked busy meanwhile; `done` with its
    /// result, an error as a notice.
    fn extras_job<T: Send + 'static>(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let extras = self.account_extras.entry(a.id.clone()).or_default();
        if extras.busy {
            return;
        }
        extras.busy = true;
        let id = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.account_extras.entry(id).or_default().busy = false;
                match result {
                    Ok(v) => done(this, v, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Handles what the servers add.
    pub(super) fn server_extra_action(
        &mut self,
        action: ExtraAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action.clone() {
            ExtraAction::ShowFolderNotes(id) => {
                let key = id.clone();
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.folder_comments(&a),
                    move |this, result, cx| {
                        this.account_extras.entry(key).or_default().folder_notes =
                            Some(result.map_err(|e| format!("{e:#}")));
                        cx.notify();
                    },
                );
            }
            ExtraAction::SaveJunkFilter(id) | ExtraAction::RemoveJunkFilter(id) => {
                let script = match &action {
                    ExtraAction::SaveJunkFilter(_) => {
                        let typed = Self::value(&self.junk_filter_input, cx).trim().to_owned();
                        if typed.is_empty() {
                            self.notice(t!("server-extras-write-the-filters-name"), true, cx);
                            return;
                        }
                        Some(typed)
                    }
                    _ => None,
                };
                Self::set(&self.junk_filter_input, "", w, cx);
                let key = id.clone();
                self.extras_job(
                    &id,
                    cx,
                    {
                        let script = script.clone();
                        move |b, a| b.set_folder_filter(&a, Folder::Junk, script.as_deref())
                    },
                    move |this, (), cx| {
                        this.account_extras.entry(key).or_default().junk_filter =
                            Some(script.clone());
                        this.notice(
                            if script.is_some() {
                                t!("server-extras-junk-filter-saved")
                            } else {
                                t!("server-extras-junk-filter-removed")
                            },
                            false,
                            cx,
                        );
                    },
                );
            }
            ExtraAction::CopySearches(id) => {
                // A virtual folder's folders are this device's to know: a
                // server's search would look in every one of its folders.
                let searches: Vec<_> = self
                    .org
                    .saved_searches
                    .iter()
                    .filter(|s| !s.scoped() && !s.query.is_empty())
                    .cloned()
                    .collect();
                let reload = id.clone();
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| {
                        let mut kept = 0;
                        for s in &searches {
                            // A name the server can take: words joined.
                            let name: String = s
                                .name
                                .split(|c: char| {
                                    c.is_whitespace() || "/\"*%".contains(c) || c.is_control()
                                })
                                .filter(|w| !w.is_empty())
                                .collect::<Vec<_>>()
                                .join("-");
                            if !name.is_empty()
                                && b.save_server_search(&a, &name, Some(&s.query))?
                            {
                                kept += 1;
                            }
                        }
                        Ok(kept)
                    },
                    move |this, kept: usize, cx| {
                        this.notice(t!("server-extras-copied-searches", n = kept), false, cx);
                        this.load_kept_searches(&reload, true, cx);
                    },
                );
            }
            ExtraAction::ShowKeptSearches(id) => self.load_kept_searches(&id, true, cx),
            ExtraAction::RemoveKeptSearch(id, name) => {
                // Only the person's own: SETMETADATA on `/private` would
                // leave a shared one as it is.
                let shared = self
                    .account_extras
                    .get(&id)
                    .and_then(|e| e.kept_searches.as_ref())
                    .and_then(|k| k.as_ref().ok())
                    .is_some_and(|k| k.iter().any(|k| k.name == name && k.shared));
                if shared {
                    return;
                }
                let key = id.clone();
                let asked = name.clone();
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| b.save_server_search(&a, &asked, None),
                    move |this, removed: bool, cx| {
                        if !removed {
                            this.notice(t!("server-extras-the-server-kept-the-search"), true, cx);
                            return;
                        }
                        if let Some(Ok(kept)) = this
                            .account_extras
                            .entry(key.clone())
                            .or_default()
                            .kept_searches
                            .as_mut()
                        {
                            kept.retain(|k| k.name != name);
                        }
                        // What it found goes with it.
                        if this.server_search.as_ref().is_some_and(|s| {
                            s.account == key && s.filter.as_deref() == Some(name.as_str())
                        }) {
                            this.server_search = None;
                            this.apply_filter(cx);
                        }
                        this.notice(
                            t!("server-extras-search-removed-from-the-server", name = name),
                            false,
                            cx,
                        );
                    },
                );
            }
            ExtraAction::RunKeptSearch(id, name) => self.run_kept_search(id, name, w, cx),
            ExtraAction::SaveRelayDomains(id) => {
                let domains: Vec<String> = Self::value(&self.relay_domains_input, cx)
                    .split([',', ' ', ';'])
                    .map(|d| d.trim().trim_end_matches('.').to_ascii_lowercase())
                    .filter(|d| !d.is_empty())
                    .collect();
                match self.backend.set_relay_domains(&id, &domains) {
                    Ok(()) => {
                        Self::set(&self.relay_domains_input, "", w, cx);
                        self.notice(t!("server-extras-relay-domains-saved"), false, cx);
                    }
                    Err(e) => self.notice(format!("{e:#}"), true, cx),
                }
            }
            ExtraAction::AskRelay(id) => {
                let domains = self.backend.relay_domains(&id);
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| {
                        for d in &domains {
                            b.request_queue_run(&a, d)?;
                        }
                        Ok(())
                    },
                    |this, (), cx| {
                        this.notice(t!("server-extras-the-relay-is-sending-it"), false, cx);
                    },
                );
            }
            ExtraAction::TakeRelayed(id) => {
                let domains = self.backend.relay_domains(&id);
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| b.retrieve_relayed(&a, &domains),
                    |this, n: usize, cx| {
                        this.notice(t!("server-extras-took-relayed-mail", n = n), false, cx);
                    },
                );
            }
            ExtraAction::CheckDomainHealth(id) => self.check_domain_health(&id, cx),
            ExtraAction::RevokeLinks(id) => {
                let key = id.clone();
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| b.reset_url_keys(&a),
                    move |this, (), cx| {
                        this.account_extras.entry(key).or_default().links_revoked = true;
                        this.notice(t!("server-extras-links-revoked"), false, cx);
                    },
                );
            }
            ExtraAction::ShowStorageLimits(id) => {
                let key = id.clone();
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.quota_roots(&a),
                    move |this, result, cx| {
                        this.account_extras.entry(key).or_default().quota_roots =
                            Some(result.map_err(|e| format!("{e:#}")));
                        cx.notify();
                    },
                );
            }
            ExtraAction::SetStorageLimit(id, root) => {
                let typed = Self::value(&self.storage_limit_input, cx).trim().to_owned();
                let kib = match storage_limit_kib(&typed) {
                    Ok(kib) => kib,
                    Err(()) => {
                        self.notice(t!("server-extras-write-a-limit-in-mb"), true, cx);
                        return;
                    }
                };
                Self::set(&self.storage_limit_input, "", w, cx);
                let key = id.clone();
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| b.set_storage_limit(&a, &root, kib),
                    move |this, root, cx| {
                        let extras = this.account_extras.entry(key).or_default();
                        if let Some(Ok(roots)) = &mut extras.quota_roots
                            && let Some(r) = roots.iter_mut().find(|r| r.name == root.name)
                        {
                            *r = root;
                        }
                        this.notice(t!("server-extras-storage-limit-set"), false, cx);
                    },
                );
            }
            ExtraAction::EditNote(id) => {
                let text = match self.message_notes.get(&id) {
                    Some(NoteState::Loaded(n)) => n.clone().unwrap_or_default(),
                    _ => return,
                };
                Self::set(&self.message_note_input, text, w, cx);
                self.note_editing = Some(id);
            }
            ExtraAction::CancelNote => self.note_editing = None,
            ExtraAction::SaveNote | ExtraAction::RemoveNote => {
                let Some(id) = self.note_editing.take() else {
                    return;
                };
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                let account = self.account_of(&m);
                let note = match action {
                    ExtraAction::SaveNote => note_text(&Self::value(&self.message_note_input, cx)),
                    _ => None,
                };
                let shown = note.clone();
                self.task(
                    cx,
                    move |b| match account {
                        Some(a) => {
                            let kept = b.set_message_note(&a, &m, note.as_deref())?;
                            if kept {
                                // On the account's other computers soon.
                                let _ = b.share_message_notes(&a, true);
                            }
                            Ok(kept)
                        }
                        // Local Folders: on this computer.
                        None => b
                            .set_message_note_here(&m.account, &m, note.as_deref())
                            .map(|()| true),
                    },
                    move |this, result, cx| match result {
                        Ok(true) => {
                            let shown = shown.and_then(|n| {
                                crate::manage::backend::message_notes::clean_note(&n)
                                    .ok()
                                    .flatten()
                            });
                            this.message_notes.insert(id, NoteState::Loaded(shown));
                            this.note_keys.borrow_mut().clear();
                            cx.notify();
                        }
                        Ok(false) => {
                            this.notice(t!("server-extras-the-server-kept-no-note"), true, cx)
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    /// Each row shows where the server offers it; a message's note shows
    /// in the reader, and opens for editing.
    #[gpui::test]
    fn server_extras_show_where_offered(cx: &mut gpui::TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        let page = |cx: &mut gpui::VisualTestContext| {
            act(&view, Action::Settings, cx);
            act(&view, Action::SettingsPage(Page::Account(id.clone())), cx);
            frame(cx);
        };
        page(cx);
        let folder_notes: &'static str = format!("folder-notes-{id}").leak();
        let ask: &'static str = format!("relay-ask-{id}").leak();
        assert!(cx.debug_bounds(folder_notes).is_none(), "not offered");
        view.update(cx, |this, cx| {
            this.server_notes.insert(
                id.clone(),
                crate::manage::backend::ServerNotes {
                    folder_notes: true,
                    folder_filters: true,
                    ..Default::default()
                },
            );
            this.account_extras.insert(
                id.clone(),
                AccountExtras {
                    folder_notes: Some(Ok(vec![("Spam".into(), "Checked weekly".into())])),
                    junk_filter: Some(Some("report-spam".into())),
                    ..Default::default()
                },
            );
            this.backend
                .set_relay_domains(&id, &["example.org".into()])
                .unwrap();
            cx.notify();
        });
        page(cx);
        assert!(cx.debug_bounds(folder_notes).is_some());
        assert!(cx.debug_bounds("junk-filter-name").is_some());
        // Domains kept, but the server wasn't seen relaying: nothing to ask.
        assert!(cx.debug_bounds("relay-domains").is_some());
        assert!(cx.debug_bounds(ask).is_none());
        assert!(
            view.read_with(cx, |this, _| this
                .backend
                .set_relay_domains(&id, &["not a domain".into()]))
                .is_err()
        );
        act(&view, Action::Close, cx);
        // The reader: a message's note, and editing it.
        let m = view.read_with(cx, |this, _| this.messages[0].id.clone());
        view.update(cx, |this, cx| {
            this.message_notes
                .insert(m.clone(), NoteState::Loaded(Some("Call Bo".into())));
            cx.notify();
        });
        act(&view, Action::Select(m.clone()), cx);
        frame(cx);
        assert!(cx.debug_bounds("message-note").is_some());
        act(
            &view,
            Action::ServerExtras(ExtraAction::EditNote(m.clone())),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("message-note-save").is_some());
        view.read_with(cx, |this, cx| {
            assert_eq!(MailApp::value(&this.message_note_input, cx), "Call Bo");
        });
        act(&view, Action::ServerExtras(ExtraAction::CancelNote), cx);
        frame(cx);
        assert!(cx.debug_bounds("message-note-save").is_none());
    }

    /// An account at a domain of its own offers a domain health check;
    /// once checked, its table shows each check.
    #[gpui::test]
    fn domain_health_shows_as_a_table(cx: &mut gpui::TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Account(id.clone())), cx);
        frame(cx);
        let check: &'static str = format!("domain-health-check-{id}").leak();
        assert!(cx.debug_bounds(check).is_some());
        assert!(cx.debug_bounds("domain-health-table").is_none());
        view.update(cx, |this, cx| {
            this.account_extras.insert(
                id.clone(),
                AccountExtras {
                    domain_health: Some(Ok(
                        crate::manage::diagnostics::checks::sample_domain_check(),
                    )),
                    domain_checked_at: 1_700_000_000,
                    ..Default::default()
                },
            );
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("domain-health-table").is_some());
    }

    /// Searches kept on the server: listed in Settings, offered in the
    /// filter menu, run on the open folder and shown in the search bar,
    /// put away with it. Sorted by sender, the server's order is used for
    /// the mail it placed.
    #[gpui::test]
    fn kept_searches_and_the_servers_order_by_name(cx: &mut gpui::TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        let kept = vec![KeptSearch {
            name: "work".into(),
            criteria: "FROM boss".into(),
            description: Some("From the boss".into()),
            shared: false,
        }];
        view.update(cx, |this, cx| {
            this.server_notes.insert(
                id.clone(),
                crate::manage::backend::ServerNotes {
                    server_searches: true,
                    ..Default::default()
                },
            );
            this.account_extras.insert(
                id.clone(),
                AccountExtras {
                    kept_searches: Some(Ok(kept.clone())),
                    ..Default::default()
                },
            );
            cx.notify();
        });
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Account(id.clone())), cx);
        frame(cx);
        assert!(cx.debug_bounds("kept-search-0").is_some());
        act(&view, Action::Close, cx);
        act(
            &view,
            Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
            cx,
        );
        frame(cx);
        let menu = |cx: &mut gpui::VisualTestContext| {
            view.read_with(cx, |this, _| {
                this.filter_entries()
                    .into_iter()
                    .filter_map(|e| match e {
                        Entry::Item {
                            label,
                            checked,
                            action: Action::ServerExtras(ExtraAction::RunKeptSearch(..)),
                            ..
                        } => Some((label.to_string(), checked)),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(menu(cx), [("On the Server: work".to_owned(), false)]);
        // Run: shown in the search bar as running, then (here) as found.
        act(
            &view,
            Action::ServerExtras(ExtraAction::RunKeptSearch(id.clone(), "work".into())),
            cx,
        );
        let found = view.update(cx, |this, cx| {
            assert!(this.search_open);
            let found = this
                .messages
                .iter()
                .find(|m| m.account == id && !m.pending)
                .map(|m| m.id.clone())
                .unwrap();
            let s = this.server_search.as_mut().unwrap();
            assert_eq!(s.filter.as_deref(), Some("work"));
            s.running = false;
            s.error = None;
            s.ids = [found.clone()].into_iter().collect();
            s.total = 1;
            this.apply_filter(cx);
            cx.notify();
            found
        });
        frame(cx);
        assert!(cx.debug_bounds("kept-search").is_some());
        view.read_with(cx, |this, _| {
            let shown: Vec<&str> = this
                .visible
                .iter()
                .map(|&i| this.messages[i].id.as_str())
                .collect();
            assert_eq!(shown, [found.as_str()]);
        });
        assert_eq!(menu(cx), [("On the Server: work".to_owned(), true)]);
        // A tab keeps it, by name, to run again.
        view.read_with(cx, |this, cx| {
            let tab = this.tab_snapshot(cx, false);
            assert_eq!(tab.kept.as_deref(), Some("work"));
            assert!(tab.query.is_empty() && !tab.server);
            let saved = serde_json::to_string(&tab).unwrap();
            assert!(saved.contains("\"kept\":\"work\""), "{saved}");
        });
        // Closing the search bar puts it away.
        act(&view, Action::CloseSearch, cx);
        view.read_with(cx, |this, _| {
            assert!(this.server_search.is_none());
            assert!(this.visible.len() > 1);
        });

        view.read_with(cx, |this, cx| {
            assert_eq!(this.tab_snapshot(cx, false).kept, None);
        });
        // All Mail offers them too: they look in the account's folders.
        act(
            &view,
            Action::OpenMailbox(id.clone(), Folder::All.into()),
            cx,
        );
        assert_eq!(menu(cx).len(), 1);
        act(
            &view,
            Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
            cx,
        );

        // By sender, A to Z: the server's order for what it placed.
        act(
            &view,
            Action::SortList(list_sort::ListSort::by(list_sort::SortField::Sender)),
            cx,
        );
        view.update(cx, |this, cx| {
            // Without a server, the list is ordered here.
            assert!(this.server_order_key().is_none());
            // One that refuses at once, should anything ask it.
            this.accounts[0].incoming_host = "127.0.0.1".into();
            this.accounts[0].incoming_port = 1;
            this.account_issues.clear();
            this.retrying.clear();
            let key = this.server_order_key().expect("one IMAP folder by sender");
            let mut inbox: Vec<Mail> = this
                .visible
                .iter()
                .map(|&i| this.messages[i].clone())
                .filter(|m| m.account == id && !m.pending)
                .map(MailRow::into_mail)
                .collect();
            assert!(inbox.len() >= 2);
            // Every listed message is placed, in the reverse of the list's
            // own order, as one generation of one mailbox.
            for (n, m) in (1u32..).zip(inbox.iter_mut()) {
                m.uid = n;
            }
            let uids: Vec<u32> = inbox.iter().rev().map(|m| m.uid).collect();
            for m in &inbox {
                if let Some(mut listed) = this.messages.find_mut(&m.id) {
                    listed.uid = m.uid;
                    listed.remote_folder = "INBOX".into();
                    listed.id = format!("{id}:INBOX:9:{}", m.uid);
                }
            }
            this.server_order = Some(ServerOrder {
                key,
                ranks: Some(list_sort::ServerRanks::new(
                    &id,
                    format!("{id}:INBOX:9:"),
                    "INBOX".into(),
                    &uids,
                    &[],
                )),
                complete: true,
                running: false,
                failed: false,
                asked: Instant::now(),
            });
            this.apply_filter(cx);
            let listed: Vec<u32> = this
                .visible
                .iter()
                .map(|&i| &this.messages[i])
                .filter(|m| m.account == id && !m.pending)
                .map(|m| m.uid)
                .collect();
            assert_eq!(listed, uids);
            assert!(this.server_ordered());
            // Kept current by the server where it can (CONTEXT=SORT); not
            // once it said it can't.
            let live = this.wanted_live(cx).expect("an order to keep current");
            assert_eq!(live.account, id);
            assert_eq!(live.mailbox, Mailbox::from(Folder::Inbox));
            assert_eq!(
                live.query,
                LiveQuery::Order {
                    by: crate::sync::transport::SortBy::Sender,
                    descending: false
                }
            );
            this.live_unsupported.insert((id.clone(), false));
            assert!(this.wanted_live(cx).is_none());
            this.live_unsupported.clear();
            // Nothing missing: the server isn't asked again.
            assert!(this.server_order_check);
            this.fetch_server_order(cx);
            assert!(!this.server_order_check);
            assert!(this.server_order.as_ref().is_some_and(|o| !o.running));
            // A message it didn't place, asked just now: asked again later.
            let new = this.visible[0];
            this.messages.edit(new).uid = 999;
            this.messages.edit(new).id = format!("{id}:INBOX:9:999");
            this.server_order_check = true;
            this.fetch_server_order(cx);
            assert!(this.server_order.as_ref().is_some_and(|o| !o.running));
            assert!(this.server_order_wake);
        });
        // By size, the server is asked only while rows aren't listed yet,
        // which only its order can place.
        act(
            &view,
            Action::SortList(list_sort::ListSort::by(list_sort::SortField::Size)),
            cx,
        );
        view.update(cx, |this, cx| {
            assert!(this.server_order_key().is_none());
            let first = this.visible[0];
            this.messages.edit(first).pending = true;
            this.apply_filter(cx);
            assert!(this.server_order_pending);
            let key = this.server_order_key().expect("a row not listed yet");
            assert_eq!(key.sort.field, list_sort::SortField::Size);
            // A server without SORT: never asked again by size, still by name.
            this.server_order_unsupported.insert((id.clone(), false));
            assert!(this.server_order_key().is_none());
            this.messages.edit(first).pending = false;
            this.apply_filter(cx);
        });
        // Another order: the server's goes.
        act(&view, Action::SortList(list_sort::ListSort::default()), cx);
        view.read_with(cx, |this, _| {
            assert!(this.server_order.is_none());
            assert!(!this.server_ordered());
        });
    }

    #[test]
    fn what_a_kept_search_is_for_is_shown_short() {
        let mut k = KeptSearch {
            name: "work".into(),
            criteria: "FROM boss".into(),
            description: None,
            shared: false,
        };
        assert_eq!(MailApp::kept_search_about(&k), "FROM boss");
        k.description = Some("é".repeat(10_000));
        let about = MailApp::kept_search_about(&k);
        assert_eq!(about.chars().count(), KEPT_SEARCH_ABOUT + 1);
        assert!(about.ends_with('…'));
        assert_eq!(MailApp::kept_search_label(&k), "On the Server: work");
        k.shared = true;
        assert_eq!(MailApp::kept_search_label(&k), "Shared on the Server: work");
    }

    #[test]
    fn storage_limits_are_typed_in_whole_mb() {
        assert_eq!(storage_limit_kib(""), Ok(None));
        assert_eq!(storage_limit_kib("2048"), Ok(Some(2048 * 1024)));
        for bad in ["0", "-1", "1.5", "2 GB", "99999999999999999999"] {
            assert_eq!(storage_limit_kib(bad), Err(()), "{bad}");
        }
        assert_eq!(
            storage_limit_kib(&MAX_LIMIT_MB.to_string()),
            Ok(Some(MAX_LIMIT_MB * 1024))
        );
        assert_eq!(storage_limit_kib(&(MAX_LIMIT_MB + 1).to_string()), Err(()));
    }

    #[test]
    fn notes_are_kept_trimmed() {
        assert_eq!(note_text("  Call Bo \n"), Some("Call Bo".into()));
        assert_eq!(note_text(" \n "), None);
    }
}
