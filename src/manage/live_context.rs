//! Lists the server keeps current (CONTEXT=SORT and CONTEXT=SEARCH, RFC
//! 5267 §4): the open folder's server order (a list sorted by sender,
//! recipient, subject or size), and a server search of one folder.
//!
//! One connection of its own, for the list the window shows: it opens the
//! folder read-only, asks for the order or search with `RETURN (ALL
//! UPDATE)`, and waits in IDLE. The server's ADDTO and REMOVEFROM update
//! the order here (each change sent to the window whole), or say the
//! search's matches changed; a change that can't be placed has the result
//! asked for again. Updates can come during any command, which the pooled
//! connections' typed replies can't take, so they never carry a context.
//! A context opened again (after a change that couldn't be placed) has
//! the old one cancelled first (CANCELUPDATE); stopping (another list
//! shown) closes the connection, which ends its context (§4.3).
use super::*;
use crate::sync::transport::imap_context::{self, Applied};
use std::{net::TcpStream, sync::atomic::Ordering, time::Duration};

/// Renewed as the inbox watcher's IDLE is (`watch::RENEW_IDLE`).
const RENEW_IDLE: Duration = Duration::from_secs(9 * 60);
/// Waits after a failure, doubling up to the longest; past `MOST_FAILURES`
/// in a row the list is left to be asked for as before.
const FIRST_RETRY: Duration = Duration::from_secs(30);
const LONGEST_RETRY: Duration = Duration::from_secs(10 * 60);
const MOST_FAILURES: u32 = 5;
/// The most times in a row a result is asked for whole again because a
/// change couldn't be placed, before updates are given up on.
const MOST_RELOADS: u32 = 8;

/// What a live list is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveQuery {
    /// The folder's messages in the server's order (`server_order`).
    Order { by: SortBy, descending: bool },
    /// The folder's messages matching a search as typed, or a search kept
    /// on the server (`filter`, FILTERS, RFC 5466).
    Search {
        query: String,
        filter: Option<String>,
    },
}

/// What a live list tells the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveEvent {
    /// The server's order, whole, as it is now.
    Order(MailboxOrder),
    /// The search's matches changed: read them again.
    Matches,
    /// The server can't keep this list current (or stopped): it's asked
    /// for as before.
    Unsupported,
}

/// A live list's connection and thread.
pub(super) struct Live {
    account: String,
    mailbox: Mailbox,
    query: LiveQuery,
    stop: Arc<AtomicBool>,
    /// The connection's socket, to end its IDLE at once.
    socket: Arc<Mutex<Option<TcpStream>>>,
    thread: Option<std::thread::Thread>,
}

impl Live {
    fn stop(&self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = &self.thread {
            thread.unpark();
        }
        if let Some(socket) = self.socket.lock().unwrap().take() {
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// Why a live list ended.
enum Ended {
    Stopped,
    Unsupported,
}

impl Backend {
    /// Keeps `account`'s `mailbox` listed as `query` current, telling
    /// `tell` as it changes, until `stop_live` or another `keep_live`. One
    /// at a time: the window shows one list. Asking for the one kept
    /// already does nothing. Returns at once.
    pub fn keep_live(
        self: &Arc<Self>,
        a: &Account,
        mailbox: Mailbox,
        query: LiveQuery,
        tell: impl Fn(LiveEvent) + Send + Sync + 'static,
    ) {
        let mut live = self.live.lock().unwrap();
        if let Some(current) = live.as_ref()
            && current.account == a.id
            && current.mailbox == mailbox
            && current.query == query
            && !current.stop.load(Ordering::Acquire)
        {
            return;
        }
        if let Some(old) = live.take() {
            old.stop();
        }
        if !a.imap() || mailbox.folder().is_virtual() || mailbox.folder() == Folder::Drafts {
            tell(LiveEvent::Unsupported);
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let socket = Arc::new(Mutex::new(None));
        let backend = self.clone();
        let account = a.clone();
        let (thread_stop, thread_socket) = (stop.clone(), socket.clone());
        let (thread_mailbox, thread_query) = (mailbox.clone(), query.clone());
        let spawned = std::thread::Builder::new()
            .name(format!("live-{}-{}", a.id, mailbox.key()))
            .spawn(move || {
                let mut failures = 0;
                let mut retry = FIRST_RETRY;
                while !thread_stop.load(Ordering::Acquire) {
                    let mut worked = false;
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.live(
                            &account,
                            &thread_mailbox,
                            &thread_query,
                            &thread_stop,
                            &thread_socket,
                            &tell,
                            &mut worked,
                        )
                    }))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!(t!("manage-watch-idle-failed"))));
                    match outcome {
                        Ok(Ended::Stopped) => break,
                        Ok(Ended::Unsupported) => {
                            tell(LiveEvent::Unsupported);
                            break;
                        }
                        Err(_) if thread_stop.load(Ordering::Acquire) => break,
                        Err(error) => {
                            if worked {
                                failures = 0;
                                retry = FIRST_RETRY;
                            }
                            failures += 1;
                            if failures >= MOST_FAILURES
                                || error.downcast_ref::<AccessFailure>().is_some()
                            {
                                tell(LiveEvent::Unsupported);
                                break;
                            }
                            pause(&thread_stop, retry);
                            retry = (retry * 2).min(LONGEST_RETRY);
                        }
                    }
                }
            });
        // Kept even without its thread, so the window doesn't ask again
        // each time it draws.
        let thread = spawned.ok().map(|handle| handle.thread().clone());
        *live = Some(Live {
            account: a.id.clone(),
            mailbox,
            query,
            stop,
            socket,
            thread,
        });
    }

    /// Whether a live list was asked for and not stopped since (it may
    /// have ended on its own, having told the window why).
    pub fn keeps_live(&self) -> bool {
        self.live.lock().unwrap().is_some()
    }

    /// Ends the live list, if any; its connection closes.
    pub fn stop_live(&self) {
        if let Some(live) = self.live.lock().unwrap().take() {
            live.stop();
        }
    }

    /// Ends the live list of `account` (removed, or signing in anew).
    pub(super) fn stop_live_of(&self, account: &str) {
        let mut live = self.live.lock().unwrap();
        if live.as_ref().is_some_and(|l| l.account == account)
            && let Some(old) = live.take()
        {
            old.stop();
        }
    }

    /// One connection's life for a live list: signs in, opens the folder
    /// read-only, opens the context and follows it in IDLE.
    #[allow(clippy::too_many_arguments)]
    fn live(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        query: &LiveQuery,
        stop: &AtomicBool,
        socket: &Mutex<Option<TcpStream>>,
        tell: &(dyn Fn(LiveEvent) + Send + Sync),
        worked: &mut bool,
    ) -> Result<Ended> {
        let _route = crate::sync::proxy::scope(&a.id);
        let secret = self.credentials(a)?;
        let (session, interrupter, tap) =
            imap_login_interruptible(a, &secret, &self.tls_connector()?)?;
        *socket.lock().unwrap() = Some(interrupter);
        // Tapped: a search's text may go as literals, which the tap sends.
        let mut c = Connection::open_tapped(session, Some(tap.clone()))?;
        if stop.load(Ordering::Acquire) {
            let _ = c.session.logout();
            return Ok(Ended::Stopped);
        }
        let ext = c.extensions()?;
        let utf8 = c.enabled.utf8;
        let order = match query {
            LiveQuery::Order { by, descending } => {
                if !ext.context_sort || (by.needs_display() && !ext.sort_display) {
                    let _ = c.session.logout();
                    return Ok(Ended::Unsupported);
                }
                Some(sort_order(*by, *descending))
            }
            LiveQuery::Search { .. } if !ext.context_search => {
                let _ = c.session.logout();
                return Ok(Ended::Unsupported);
            }
            LiveQuery::Search { .. } => None,
        };
        if !ext.idle {
            let _ = c.session.logout();
            return Ok(Ended::Unsupported);
        }
        let names = c.names(false)?.to_vec();
        let remote = remote_name(&names, a, mailbox)?;
        let (criteria, charset) = match query {
            LiveQuery::Order { .. } => ("ALL".to_owned(), "US-ASCII".to_owned()),
            LiveQuery::Search { query, filter } => {
                let criteria = match filter {
                    Some(name) => filter_criteria(name)?,
                    None => super::remote_search::imap_search_for(&ext, utf8, a, mailbox, query)?.0,
                };
                let charset = search_charset(&criteria, utf8).to_owned();
                (criteria, charset)
            }
        };
        let charset = match (&order, utf8 || !criteria.is_ascii()) {
            (Some(_), true) => "UTF-8".to_owned(),
            (Some(_), false) => "US-ASCII".to_owned(),
            (None, _) => charset,
        };
        let wire = c.wire(&remote);
        let examined = c.session.examine(&wire)?;
        let validity = examined.uid_validity.unwrap_or_default();
        let prefix = format!("{}:{remote}:{validity}:", a.id);
        let open = |c: &mut Connection| {
            let literals = c.literals();
            imap_context::open(
                &mut c.session,
                literals.as_ref(),
                order.as_deref(),
                &charset,
                &criteria,
            )
        };
        let mut context = match open(&mut c) {
            Ok(context) => context,
            Err(e) if refused(&e) => {
                let _ = c.session.logout();
                return Ok(Ended::Unsupported);
            }
            Err(e) => return Err(e),
        };
        let ordered = |context: &imap_context::Context| {
            LiveEvent::Order(MailboxOrder {
                prefix: prefix.clone(),
                remote: remote.clone(),
                uids: context.uids.clone(),
                ids: Vec::new(),
                complete: true,
            })
        };
        if order.is_some() {
            tell(ordered(&context));
        }
        if context.refused {
            let _ = c.session.logout();
            return Ok(Ended::Unsupported);
        }
        *worked = true;
        let mut reloads = 0;
        while !stop.load(Ordering::Acquire) {
            tap.start();
            let outcome = {
                let handle = c.session.idle()?;
                handle.wait_with_timeout(RENEW_IDLE)?
            };
            let heard = tap.take();
            while c.session.unsolicited_responses.try_recv().is_ok() {}
            if stop.load(Ordering::Acquire) {
                break;
            }
            if outcome != imap::extensions::idle::WaitOutcome::MailboxChanged {
                continue;
            }
            // A copy cut short at its limit may have lost updates.
            let applied = match heard
                .as_deref()
                .filter(|h| h.len() < crate::sync::stream::Tap::LIMIT)
            {
                Some(heard) => match imap_context::changes(heard, &context.tag) {
                    Ok(changes) => context.apply(&changes),
                    Err(_) => Applied::Lost,
                },
                None => Applied::Lost,
            };
            match applied {
                Applied::Same => continue,
                Applied::Changed => reloads = 0,
                Applied::Lost => {
                    reloads += 1;
                    if reloads > MOST_RELOADS {
                        let _ = imap_context::cancel(&mut c.session, &context.tag);
                        let _ = c.session.logout();
                        return Ok(Ended::Unsupported);
                    }
                    let _ = imap_context::cancel(&mut c.session, &context.tag);
                    context = match open(&mut c) {
                        Ok(context) => context,
                        Err(e) if refused(&e) => {
                            let _ = c.session.logout();
                            return Ok(Ended::Unsupported);
                        }
                        Err(e) => return Err(e),
                    };
                    if context.refused {
                        let _ = c.session.logout();
                        return Ok(Ended::Unsupported);
                    }
                }
            }
            tell(if order.is_some() {
                ordered(&context)
            } else {
                LiveEvent::Matches
            });
        }
        let _ = imap_context::cancel(&mut c.session, &context.tag);
        let _ = c.session.logout();
        Ok(Ended::Stopped)
    }
}

/// Whether opening a context failed for what the server said (NO, BAD, a
/// reply that can't be used, one too large) rather than the connection:
/// asking again wouldn't help.
fn refused(error: &anyhow::Error) -> bool {
    match error.downcast_ref::<imap::error::Error>() {
        Some(imap::error::Error::No(_) | imap::error::Error::Bad(_)) => true,
        Some(_) => false,
        None => error.downcast_ref::<std::io::Error>().is_none(),
    }
}

/// Waits `wait`, or less once `stop` is set (`Live::stop` wakes it).
fn pause(stop: &AtomicBool, wait: Duration) {
    let until = std::time::Instant::now() + wait;
    while !stop.load(Ordering::Acquire) {
        let now = std::time::Instant::now();
        if now >= until {
            return;
        }
        std::thread::park_timeout(until - now);
    }
}
