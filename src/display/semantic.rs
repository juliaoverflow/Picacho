//! Searching by meaning in the window (`manage::semantic`): Settings →
//! Local AI → Search by meaning (its switch, which downloads the search
//! model or deletes it with every vector), the background pass making
//! each message's vector (`index_vectors`, a batch at a time, as the
//! full-text index is filled in), and the search's side: once typing
//! pauses, what is found by meaning is added to what the words found
//! (`search_by_meaning_soon`, after `look_up_texts`).
use super::*;
use crate::manage::local_ai;
use crate::manage::semantic;
use std::sync::atomic::{AtomicBool, AtomicU64};

/// The pause between batches, so other work gets the cache and the cores.
const PAUSE: Duration = Duration::from_millis(60);
/// How long typing must pause before a search by meaning (each reads
/// every vector): one per word typed, not per key.
const TYPING_PAUSE: Duration = Duration::from_millis(250);

/// Searching by meaning's state in the app.
#[derive(Default)]
pub(super) struct Semantic {
    /// Settings' switch (under Local AI's).
    pub(super) on: bool,
    /// The search model is downloading.
    pub(super) busy: bool,
    /// Bytes of it downloaded so far.
    pub(super) progress: Arc<AtomicU64>,
    /// Why the model couldn't be installed or loaded.
    pub(super) error: Option<String>,
    /// The pass making vectors, while one runs: raising it stops it.
    indexing: Option<Arc<AtomicBool>>,
    /// More mail came while a pass ran: another follows it.
    again: bool,
    /// Messages with a vector, and messages, as the last batch counted.
    pub(super) counts: Option<(usize, usize)>,
    /// Raised for each search by meaning asked: an answer to an earlier
    /// one is dropped, and one still waiting for typing to pause isn't run.
    asked: u64,
    /// The ids of the mail listed, as the last search asked them, with the
    /// list they were taken from (`Listed`): taken again only once the list
    /// changes, not on every key typed.
    listed: std::cell::RefCell<Option<(Listed, Arc<HashSet<String>>)>>,
}

impl Semantic {
    pub(super) fn new(store: &Store) -> Self {
        Self {
            on: local_ai::semantic_enabled(store),
            ..Default::default()
        }
    }

    /// Stops the pass making vectors, if one runs.
    fn stop(&mut self) {
        if let Some(cancel) = self.indexing.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.again = false;
    }
}

/// Which list the ids were taken from: its load, its length, and its
/// first and last message (mail arriving or going changes one).
#[derive(Clone, PartialEq, Eq)]
struct Listed {
    generation: u64,
    len: usize,
    ends: Option<(String, String)>,
}

/// What a search by meaning asks (`MailApp::semantic_ask`): the search's
/// words, and the mail listed it may find.
pub(super) struct Ask {
    words: String,
    listed: Arc<HashSet<String>>,
}

impl Ask {
    /// The messages close in meaning to the words (none where the model
    /// can't say), off the window's thread.
    pub(super) fn similar(self, b: &Backend) -> Vec<String> {
        let scope = semantic::Scope {
            listed: Some(self.listed),
            ..Default::default()
        };
        match semantic::search_with_model(&b.store, &self.words, scope) {
            Ok(found) => found.ids,
            Err(e) => {
                eprintln!("Picacho: searching by meaning failed: {e:#}");
                Vec::new()
            }
        }
    }
}

impl MailApp {
    /// Whether mail can be searched by meaning now: on, its model here and
    /// not downloading.
    pub(super) fn semantic_ready(&self) -> bool {
        self.semantic.on
            && !self.semantic.busy
            && local_ai::on_disk(&self.backend.store).has(&local_ai::SEARCH)
    }

    /// What `search` asks of the search by meaning, where it's ready and
    /// the search has words of its own (not only operators): looked for
    /// among the mail listed.
    pub(super) fn semantic_ask(&self, search: &crate::manage::search::Search) -> Option<Ask> {
        if !self.semantic_ready() {
            return None;
        }
        let words = search.text_terms().0.join(" ");
        if words.chars().filter(|c| c.is_alphanumeric()).count() < 3 {
            return None;
        }
        let now = Listed {
            generation: self.load_generation,
            len: self.messages.len(),
            ends: self
                .messages
                .entries()
                .first()
                .zip(self.messages.entries().last())
                .map(|(a, b)| (a.id.to_string(), b.id.to_string())),
        };
        let mut kept = self.semantic.listed.borrow_mut();
        let listed = match kept.as_ref() {
            Some((seen, ids)) if *seen == now => ids.clone(),
            _ => {
                let ids: Arc<HashSet<String>> = Arc::new(
                    self.messages
                        .entries()
                        .iter()
                        .map(|m| m.id.to_string())
                        .collect(),
                );
                *kept = Some((now, ids.clone()));
                ids
            }
        };
        Some(Ask { words, listed })
    }

    /// Searches by meaning for `typed` (the search field, as the words
    /// were just looked up for it) once typing pauses, off the window's
    /// thread, and adds what it finds to what the words found, while the
    /// search is still `typed`.
    pub(super) fn search_by_meaning_soon(&mut self, typed: String, cx: &mut Context<Self>) {
        self.semantic.asked += 1;
        let asked = self.semantic.asked;
        let search = crate::manage::search::Search::parse(&typed);
        if self.semantic_ask(&search).is_none() {
            return;
        }
        let current = move |this: &MailApp| {
            this.semantic.asked == asked
                && this
                    .body_matches
                    .as_ref()
                    .is_some_and(|(q, hits)| *q == typed && hits.is_some())
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TYPING_PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                if !current(this) {
                    return;
                }
                // Asked now: the list may have changed while typing paused.
                let Some(ask) = this.semantic_ask(&search) else {
                    return;
                };
                this.task(
                    cx,
                    move |b| Ok(ask.similar(&b)),
                    move |this, found: anyhow::Result<Vec<String>>, cx| {
                        let Ok(found) = found else {
                            return;
                        };
                        if found.is_empty() || !current(this) {
                            return;
                        }
                        let Some((typed, Some(hits))) = this.body_matches.take() else {
                            return;
                        };
                        let mut hits = (*hits).clone();
                        hits.add_similar(found);
                        this.body_matches = Some((typed, Some(Arc::new(hits))));
                        this.filter(cx);
                        cx.notify();
                    },
                );
            });
        })
        .detach();
    }

    /// At launch: makes the vectors still missing where searching by
    /// meaning is on, or downloads the model again where it should be here
    /// and isn't (deleted outside Picacho).
    pub(super) fn start_semantic(&mut self, cx: &mut Context<Self>) {
        if !self.semantic.on || !semantic::AVAILABLE {
            return;
        }
        let _ = local_ai::remove_stale(&self.backend.store);
        if local_ai::on_disk(&self.backend.store).has(&local_ai::SEARCH) {
            self.index_vectors(cx);
        } else {
            self.install_semantic(cx);
        }
    }

    fn install_semantic(&mut self, cx: &mut Context<Self>) {
        if self.semantic.busy {
            return;
        }
        self.semantic.busy = true;
        self.semantic.error = None;
        self.semantic.progress.store(0, Ordering::Relaxed);
        let received = self.semantic.progress.clone();
        cx.notify();
        self.task(
            cx,
            move |b| local_ai::SEARCH.install(&b.store, &received),
            |this, result, cx| {
                this.semantic.busy = false;
                match result {
                    // Turned off while downloading: don't keep it.
                    Ok(()) if !this.semantic.on => {
                        let _ = local_ai::SEARCH.remove(&this.backend.store);
                    }
                    Ok(()) => this.index_vectors(cx),
                    Err(e) => {
                        this.semantic.error = Some(format!("{e:#}"));
                        this.set_semantic_search(false, cx);
                    }
                }
                cx.notify();
            },
        );
        self.follow_download(cx);
    }

    /// Settings → Local AI → Search by meaning: on (with Local AI's),
    /// downloads the model and makes every message's vector in the
    /// background; off, deletes the model and forgets every vector.
    pub(super) fn set_semantic_search(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && self.local_ai && semantic::AVAILABLE;
        self.semantic.on = on;
        self.backend.store.set_preference_soon(
            local_ai::SEMANTIC_PREFERENCE,
            if on { "true" } else { "false" },
        );
        if on {
            self.semantic.error = None;
            self.start_semantic(cx);
        } else {
            self.semantic.stop();
            self.semantic.counts = None;
            self.semantic.listed.take();
            if let Err(e) = local_ai::SEARCH.remove(&self.backend.store) {
                self.notice(format!("{e:#}"), true, cx);
            }
            // Forgetting every vector writes; off the window's thread.
            self.task(
                cx,
                |b| semantic::turn_off(&b.store),
                |this, result, cx| {
                    if let Err(e) = result {
                        this.notice(format!("{e:#}"), true, cx);
                    }
                },
            );
            // What a search found by meaning goes with it.
            if self.body_matches.is_some() {
                self.body_matches = None;
                self.search_texts_soon(cx);
            }
        }
        cx.notify();
    }

    /// Makes the vectors of the messages that have none, a batch at a time
    /// off the window's thread, while searching by meaning is ready. Called
    /// as mail arrives and downloads; one pass runs at a time, another
    /// following it where more came meanwhile.
    pub(super) fn index_vectors(&mut self, cx: &mut Context<Self>) {
        // A model that wouldn't load isn't loaded again for every message
        // downloaded: Try Again (or turning it on again) does.
        if !self.semantic_ready() || self.retired || self.semantic.error.is_some() {
            return;
        }
        if self.semantic.indexing.is_some() {
            self.semantic.again = true;
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.semantic.indexing = Some(cancel.clone());
        let store = self.backend.store.clone();
        cx.spawn(async move |this, cx| {
            loop {
                let mut after = semantic::Cursor::default();
                let mut made = 0;
                loop {
                    let (store, flag, at) = (store.clone(), cancel.clone(), after.clone());
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                let mut at = at;
                                let n = semantic::index_with_model(&store, &mut at, &flag)?;
                                let counts = store.vector_counts(semantic::MODEL)?;
                                anyhow::Ok((n, at, counts))
                            }))
                            .unwrap_or_else(|_| {
                                Err(anyhow::anyhow!(t!(
                                    "ui-something-went-wrong-while-doing-this"
                                )))
                            })
                        })
                        .await;
                    let stopped = cancel.load(Ordering::Relaxed);
                    let gone = this
                        .update(cx, |this, cx| {
                            if let Ok((_, _, counts)) = &result
                                && !stopped
                            {
                                this.semantic.counts = Some(*counts);
                                if this.page == Page::LocalAi {
                                    cx.notify();
                                }
                            }
                            if let Err(e) = &result {
                                this.semantic.error = Some(format!("{e:#}"));
                                cx.notify();
                            }
                            this.retired
                        })
                        .unwrap_or(true);
                    if gone || stopped {
                        return;
                    }
                    match result {
                        Ok((0, ..)) | Err(_) => break,
                        Ok((n, at, _)) => {
                            made += n;
                            after = at;
                        }
                    }
                    cx.background_executor().timer(PAUSE).await;
                }
                let again = this
                    .update(cx, |this, cx| {
                        // A search typed meanwhile finds what was added.
                        if made > 0 && this.body_matches.is_some() {
                            this.look_up_texts(false, cx);
                        }
                        let again = std::mem::take(&mut this.semantic.again);
                        if !again {
                            this.semantic.indexing = None;
                        }
                        again
                    })
                    .unwrap_or(false);
                if !again {
                    break;
                }
            }
        })
        .detach();
    }

    /// Settings → Local AI → Search by meaning: its switch, what went
    /// wrong getting the model, and how much of the mail has its vector.
    pub(super) fn semantic_rows(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !semantic::AVAILABLE {
            return None;
        }
        let c = self.colors();
        let ready = self.semantic_ready();
        let progress = self.semantic.counts.filter(|_| ready).map(|(done, all)| {
            if done >= all {
                t!(
                    "local-ai-semantic-ready",
                    shown = fmt_count(all),
                    count = all
                )
            } else {
                t!(
                    "local-ai-semantic-indexing",
                    done = fmt_count(done),
                    shown = fmt_count(all),
                    count = all
                )
            }
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .when(!self.local_ai, |d| d.opacity(0.5))
                .child(self.switch_setting(
                    t!("local-ai-semantic-search"),
                    &t!(
                        "local-ai-semantic-search-caption",
                        size = super::ai::mb(local_ai::SEARCH.size)
                    ),
                    "local-ai-semantic".into(),
                    self.semantic.on,
                    Action::SetSemanticSearch(self.local_ai && !self.semantic.on),
                    cx,
                ))
                .children(progress.map(|text| {
                    div()
                        .id("local-ai-semantic-progress")
                        .debug_selector(|| "local-ai-semantic-progress".into())
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(text)
                }))
                .children(self.semantic_error(cx))
                .into_any_element(),
        )
    }

    fn semantic_error(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let error = self.semantic.error.clone()?;
        Some(
            div()
                .id("local-ai-semantic-status")
                .debug_selector(|| "local-ai-semantic-status".into())
                .flex()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.))
                .text_color(rgb(c.danger))
                .child(div().flex_1().min_w_0().child(error))
                .when(self.local_ai, |d| {
                    d.child(self.link(
                        "local-ai-semantic-status-retry",
                        t!("local-ai-try-again"),
                        Action::SetSemanticSearch(true),
                        cx,
                    ))
                })
                .into_any_element(),
        )
    }
}
