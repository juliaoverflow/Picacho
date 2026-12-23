//! Translating mail in the reader, and Settings → Translation.
//!
//! Off by default. Once on, a message written in a language the person
//! doesn't read gets a banner offering to translate it; translating
//! replaces the subject and the text shown (HTML or plain, whichever the
//! reader shows) until Show Original. Who translates is
//! `manage::translate`'s choice; a service elsewhere is used only once
//! allowed from the banner, and never for encrypted mail, and Picacho's own
//! models are downloaded only when asked for.
use super::*;
use crate::manage::local_ai;
use crate::manage::translate::{self, Plan, Service, detect, text};
use std::sync::atomic::AtomicU64;

/// Messages whose translation state is kept; cleared past this many.
const KEPT: usize = 500;
/// The most bytes of translated text kept (subjects, HTML and text); past
/// it the oldest translations go back to being offered.
const KEPT_BYTES: usize = 24 << 20;

/// A message's translation, as the reader shows it.
#[derive(Clone, Debug)]
pub(super) enum Translation {
    /// Its language is being told.
    Detecting,
    /// Nothing to offer: a language the person reads, or one that
    /// couldn't be told.
    Read,
    /// Written in `language`, which isn't one the person reads.
    Offered {
        language: String,
    },
    /// Being translated.
    Working {
        language: String,
    },
    /// `service` would translate it once allowed; `models`, Picacho's own,
    /// once downloaded, where there are some for the language.
    Consent {
        language: String,
        service: Service,
        models: Option<Vec<&'static str>>,
    },
    /// Picacho's own models would, once downloaded.
    Download {
        language: String,
        models: Vec<&'static str>,
    },
    /// Those models downloading.
    Downloading {
        language: String,
        size: u64,
    },
    /// Translated by `service`: the subject, and the HTML or plain text
    /// (whichever was shown). `original` while the original is shown.
    Done {
        language: String,
        service: Service,
        subject: Rc<String>,
        html: Option<Rc<String>>,
        body: Option<Rc<String>>,
        original: bool,
    },
    Failed {
        language: String,
        error: String,
    },
    /// Nothing here translates from `language`.
    Unavailable {
        language: String,
    },
}

impl Translation {
    /// The bytes of translated text it holds.
    fn bytes(&self) -> usize {
        match self {
            Translation::Done {
                subject,
                html,
                body,
                ..
            } => {
                subject.len()
                    + html.as_ref().map_or(0, |h| h.len())
                    + body.as_ref().map_or(0, |b| b.len())
            }
            _ => 0,
        }
    }
    fn language(&self) -> Option<&str> {
        match self {
            Translation::Detecting | Translation::Read => None,
            Translation::Offered { language }
            | Translation::Working { language }
            | Translation::Consent { language, .. }
            | Translation::Download { language, .. }
            | Translation::Downloading { language, .. }
            | Translation::Done { language, .. }
            | Translation::Failed { language, .. }
            | Translation::Unavailable { language } => Some(language),
        }
    }
}

/// Translation's state in the app.
#[derive(Default)]
pub(super) struct Translating {
    /// Settings → Translation's switch.
    pub(super) on: bool,
    /// Picacho's own models come first.
    pub(super) own_models: bool,
    pub(super) messages: HashMap<String, Translation>,
    /// The messages translated, the oldest first: those let go of first
    /// past `KEPT_BYTES`.
    done: std::collections::VecDeque<String>,
    /// Bytes of the models downloading so far.
    pub(super) received: Arc<AtomicU64>,
    /// The language whose models Settings is downloading, and their size.
    pub(super) downloading: Option<(String, u64)>,
    /// Why the last download from Settings failed.
    pub(super) error: Option<String>,
}

impl Translating {
    pub(super) fn new(store: &Store) -> Self {
        Self {
            on: translate::enabled(store),
            own_models: translate::own_models_first(store),
            ..Default::default()
        }
    }
}

/// What a translation job came to.
enum Outcome {
    Done {
        service: Service,
        subject: String,
        html: Option<String>,
        body: Option<String>,
    },
    Consent(Service, Option<Vec<&'static str>>),
    Download(Vec<&'static str>),
    Unavailable,
}

/// Whether `m` must stay on the device: encrypted end to end (decrypted
/// here), or in a mailbox whose provider keeps it encrypted (Proton, Pinal
/// with its keys). Read off the window's thread (its saved source).
fn sensitive(b: &Backend, m: &Mail, zero_access: bool) -> bool {
    if zero_access {
        return true;
    }
    let armored = |t: &str| t.contains("-----BEGIN PGP MESSAGE-----");
    if m.body.as_deref().is_some_and(armored) || m.html.as_deref().is_some_and(armored) {
        return true;
    }
    match b.store.raw(&m.id) {
        Ok(Some(raw)) => crate::manage::crypto::is_encrypted(&raw),
        Ok(None) => false,
        // Unknown: kept here.
        Err(_) => true,
    }
}

impl MailApp {
    /// Whether `m`'s mailbox keeps its mail encrypted at the provider.
    fn zero_access(&self, m: &Mail) -> bool {
        self.encrypted.contains(&*m.account)
            || self
                .account_of(m)
                .is_some_and(|a| a.provider == Provider::Proton)
    }

    /// The subject shown for `m`: its translation, while shown.
    pub(super) fn translated_subject(&self, m: &Mail) -> Option<Rc<String>> {
        match self.translating.messages.get(&m.id)? {
            Translation::Done {
                subject,
                original: false,
                ..
            } => Some(subject.clone()),
            _ => None,
        }
    }

    /// The HTML shown for `m`: its translation, while shown.
    pub(super) fn translated_html(&self, m: &Mail) -> Option<Rc<String>> {
        match self.translating.messages.get(&m.id)? {
            Translation::Done {
                html: Some(html),
                original: false,
                ..
            } => Some(html.clone()),
            _ => None,
        }
    }

    /// The plain text shown for `m`: its translation, while shown.
    pub(super) fn translated_body(&self, m: &Mail) -> Option<Rc<String>> {
        match self.translating.messages.get(&m.id)? {
            Translation::Done {
                body: Some(body),
                original: false,
                ..
            } => Some(body.clone()),
            _ => None,
        }
    }

    fn set_translation(&mut self, id: &str, state: Translation) {
        if self.translating.messages.len() >= KEPT && !self.translating.messages.contains_key(id) {
            self.translating.messages.clear();
            self.translating.done.clear();
        }
        let done = matches!(state, Translation::Done { .. });
        self.translating.messages.insert(id.to_owned(), state);
        if done {
            self.translating.done.retain(|d| d != id);
            self.translating.done.push_back(id.to_owned());
            self.keep_translations_within_budget();
        }
        // What the reader prepared from the message's HTML is stale.
        *self.prepared_html.borrow_mut() = None;
    }

    /// Lets the oldest translations go (offered again) while what's kept is
    /// past `KEPT_BYTES`; the latest stays whatever its size.
    fn keep_translations_within_budget(&mut self) {
        let t = &mut self.translating;
        t.done
            .retain(|id| matches!(t.messages.get(id), Some(Translation::Done { .. })));
        let mut total: usize = t
            .done
            .iter()
            .filter_map(|id| t.messages.get(id))
            .map(Translation::bytes)
            .sum();
        while total > KEPT_BYTES && t.done.len() > 1 {
            let Some(oldest) = t.done.pop_front() else {
                break;
            };
            if let Some(state) = t.messages.get_mut(&oldest) {
                total -= state.bytes();
                if let Some(language) = state.language().map(str::to_owned) {
                    *state = Translation::Offered { language };
                }
            }
        }
    }

    /// Tells `m`'s language, off the window's thread, the first time it is
    /// shown with Translation on; translates it at once where its language
    /// is one Settings says to always translate.
    fn detect_language(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if !self.translating.on || self.translating.messages.contains_key(&m.id) {
            return;
        }
        if m.body.is_none() && m.html.is_none() {
            return;
        }
        self.set_translation(&m.id, Translation::Detecting);
        let id = m.id.clone();
        let sample = match m.html.as_ref() {
            Some(html) => format!("{}\n{}", m.subject, text::html_sample(html)),
            None => format!(
                "{}\n{}",
                m.subject,
                text::plain_sample(m.body.as_deref().unwrap_or_default())
            ),
        };
        let store = self.backend.store.clone();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    let language = detect::language(&sample)?;
                    translate::offered(&store, language).then(|| {
                        let always = translate::always(&store).iter().any(|l| l == language);
                        (language.to_owned(), always)
                    })
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if !matches!(
                    this.translating.messages.get(&id),
                    Some(Translation::Detecting)
                ) {
                    return;
                }
                match found {
                    Some((language, always)) => {
                        this.set_translation(&id, Translation::Offered { language });
                        if always {
                            this.translate_message(id.clone(), cx);
                        }
                    }
                    None => this.set_translation(&id, Translation::Read),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Translates message `id` (Translate in its banner).
    pub(super) fn translate_message(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(mut m) = self.messages.find(&id).cloned() else {
            return;
        };
        // The list may hold only its summary.
        if m.body.is_none()
            && m.html.is_none()
            && let Ok(Some(full)) = self.backend.store.message(&id)
        {
            m = full.into();
        }
        let Some(language) = self
            .translating
            .messages
            .get(&id)
            .and_then(|t| t.language().map(str::to_owned))
        else {
            return;
        };
        // Shown again: no need to translate twice.
        if let Some(Translation::Done { html, body, .. }) = self.translating.messages.get(&id) {
            let shown_html = self.reading_options(&m).html && m.html.is_some();
            if (shown_html && html.is_some()) || (!shown_html && body.is_some()) {
                if let Some(Translation::Done { original, .. }) =
                    self.translating.messages.get_mut(&id)
                {
                    *original = false;
                }
                *self.prepared_html.borrow_mut() = None;
                cx.notify();
                return;
            }
        }
        let html = (self.reading_options(&m).html)
            .then(|| m.html.clone().into_option())
            .flatten();
        let zero_access = self.zero_access(&m);
        let to = translate::target(&self.backend.store);
        self.set_translation(
            &id,
            Translation::Working {
                language: language.clone(),
            },
        );
        cx.notify();
        let from = language.clone();
        self.task(
            cx,
            move |b| {
                let store = &b.store;
                let sensitive = sensitive(&b, &m, zero_access);
                match translate::plan(store, &from, &to, sensitive) {
                    Plan::Ready(service) => {
                        // The subject goes with the text, in the same request.
                        let subject = std::cell::RefCell::new(m.subject.clone());
                        let with_subject = |pieces: &[String]| -> anyhow::Result<Vec<String>> {
                            let mut all = Vec::with_capacity(pieces.len() + 1);
                            all.push(m.subject.clone());
                            all.extend_from_slice(pieces);
                            let mut out =
                                translate::translate_with(store, service, &from, &to, &all)?;
                            *subject.borrow_mut() = out.remove(0);
                            Ok(out)
                        };
                        let (html, body) = match &html {
                            Some(h) => (Some(text::translate_html(h, with_subject)?), None),
                            None => (
                                None,
                                Some(text::translate_plain(
                                    m.body.as_deref().unwrap_or_default(),
                                    with_subject,
                                )?),
                            ),
                        };
                        Ok(Outcome::Done {
                            service,
                            subject: subject.into_inner(),
                            html,
                            body,
                        })
                    }
                    Plan::Consent(service) => Ok(Outcome::Consent(
                        service,
                        translate::missing_models(store, &from, &to).filter(|m| !m.is_empty()),
                    )),
                    Plan::Download(models) => Ok(Outcome::Download(models)),
                    Plan::Unavailable => Ok(Outcome::Unavailable),
                }
            },
            move |this, result, _| {
                // Turned off, or opened elsewhere and forgotten, meanwhile.
                if !matches!(
                    this.translating.messages.get(&id),
                    Some(Translation::Working { .. })
                ) {
                    return;
                }
                let state = match result {
                    Ok(Outcome::Done {
                        service,
                        subject,
                        html,
                        body,
                    }) => {
                        // Keeps what was translated of the other kind.
                        let (old_html, old_body) = match this.translating.messages.get(&id) {
                            Some(Translation::Done { html, body, .. }) => {
                                (html.clone(), body.clone())
                            }
                            _ => (None, None),
                        };
                        Translation::Done {
                            language,
                            service,
                            subject: Rc::new(subject),
                            html: html.map(Rc::new).or(old_html),
                            body: body.map(Rc::new).or(old_body),
                            original: false,
                        }
                    }
                    Ok(Outcome::Consent(service, models)) => Translation::Consent {
                        language,
                        service,
                        models,
                    },
                    Ok(Outcome::Download(models)) => Translation::Download { language, models },
                    Ok(Outcome::Unavailable) => Translation::Unavailable { language },
                    Err(e) => Translation::Failed {
                        language,
                        error: format!("{e:#}"),
                    },
                };
                this.set_translation(&id, state);
            },
        );
    }

    /// Shows message `id`'s original (or its translation again).
    pub(super) fn show_original(&mut self, id: &str, show: bool, cx: &mut Context<Self>) {
        if let Some(Translation::Done { original, .. }) = self.translating.messages.get_mut(id) {
            *original = show;
        }
        *self.prepared_html.borrow_mut() = None;
        cx.notify();
    }

    /// Lets mail go to `service` from now on, and translates message `id`
    /// with it.
    pub(super) fn allow_translation_service(
        &mut self,
        id: String,
        service: Service,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = translate::set_consent(&self.backend.store, service, true) {
            self.notice(format!("{e:#}"), true, cx);
            return;
        }
        self.translate_message(id, cx);
    }

    /// Downloads Picacho's own models for message `id`'s language, then
    /// translates it.
    pub(super) fn download_translation_models(&mut self, id: String, cx: &mut Context<Self>) {
        let (language, models) = match self.translating.messages.get(&id) {
            Some(Translation::Download { language, models }) => (language.clone(), models.clone()),
            Some(Translation::Consent {
                language,
                models: Some(models),
                ..
            }) => (language.clone(), models.clone()),
            _ => return,
        };
        let pairs: Vec<&'static local_ai::Model> = models
            .iter()
            .filter_map(|id| translation_model(id))
            .collect();
        let size = pairs.iter().map(|m| m.size).sum();
        self.translating.error = None;
        self.translating.received.store(0, Ordering::Relaxed);
        self.set_translation(
            &id,
            Translation::Downloading {
                language: language.clone(),
                size,
            },
        );
        cx.notify();
        let received = self.translating.received.clone();
        self.task(
            cx,
            move |b| install_models(&b.store, &pairs, &received),
            move |this, result, cx| {
                if !matches!(
                    this.translating.messages.get(&id),
                    Some(Translation::Downloading { .. })
                ) {
                    return;
                }
                match result {
                    Ok(()) => {
                        this.set_translation(&id, Translation::Offered { language });
                        this.translate_message(id, cx);
                    }
                    Err(e) => this.set_translation(
                        &id,
                        Translation::Failed {
                            language,
                            error: format!("{e:#}"),
                        },
                    ),
                }
            },
        );
    }

    /// Always (or no longer always) translates `language`.
    pub(super) fn set_translate_always(
        &mut self,
        language: &str,
        on: bool,
        cx: &mut Context<Self>,
    ) {
        let store = &self.backend.store;
        let _ = translate::set_listed(store, translate::ALWAYS_PREFERENCE, language, on);
        if on {
            let _ = translate::set_listed(store, translate::NEVER_PREFERENCE, language, false);
            // The open message, in that language, is translated now.
            let open: Vec<String> = self
                .translating
                .messages
                .iter()
                .filter(|(_, t)| matches!(t, Translation::Offered { language: l } if l == language))
                .map(|(id, _)| id.clone())
                .collect();
            for id in open {
                if self.selected.as_deref() == Some(id.as_str()) {
                    self.translate_message(id, cx);
                }
            }
        }
        cx.notify();
    }

    /// Never (or again) offers to translate `language`.
    pub(super) fn set_translate_never(&mut self, language: &str, on: bool, cx: &mut Context<Self>) {
        let store = &self.backend.store;
        let _ = translate::set_listed(store, translate::NEVER_PREFERENCE, language, on);
        if !on {
            // Settings shows both lists as one.
            let _ = translate::set_listed(store, translate::READ_PREFERENCE, language, false);
        }
        if on {
            let _ = translate::set_listed(store, translate::ALWAYS_PREFERENCE, language, false);
        }
        // Messages offered in it are told again.
        self.translating
            .messages
            .retain(|_, t| t.language() != Some(language) || matches!(t, Translation::Done { .. }));
        cx.notify();
    }

    /// Turns Translation on, or off (forgetting translations and deleting
    /// Picacho's own models).
    pub(super) fn set_translation_on(&mut self, on: bool, cx: &mut Context<Self>) {
        self.translating.on = on;
        self.backend.store.set_preference_soon(
            translate::ENABLED_PREFERENCE,
            if on { "true" } else { "false" },
        );
        self.translating.messages.clear();
        *self.prepared_html.borrow_mut() = None;
        if !on && let Err(e) = local_ai::remove_translation_models(&self.backend.store) {
            self.notice(format!("{e:#}"), true, cx);
        }
        cx.notify();
    }

    pub(super) fn set_translation_own_models(&mut self, on: bool, cx: &mut Context<Self>) {
        self.translating.own_models = on;
        self.backend.store.set_preference_soon(
            translate::OWN_MODELS_PREFERENCE,
            if on { "true" } else { "false" },
        );
        // What was planned may change.
        self.translating.messages.retain(|_, t| {
            !matches!(
                t,
                Translation::Consent { .. } | Translation::Download { .. }
            )
        });
        cx.notify();
    }

    /// Stops sending mail to `service`.
    pub(super) fn revoke_translation_service(&mut self, service: Service, cx: &mut Context<Self>) {
        if let Err(e) = translate::set_consent(&self.backend.store, service, false) {
            self.notice(format!("{e:#}"), true, cx);
        }
        cx.notify();
    }

    /// Downloads Picacho's own models for translating `language` into the
    /// person's (Settings → Translation's list).
    pub(super) fn download_translation_language(
        &mut self,
        language: String,
        cx: &mut Context<Self>,
    ) {
        if self.translating.downloading.is_some() {
            return;
        }
        let store = &self.backend.store;
        let target = translate::target(store);
        let Some(models) = translate::missing_models(store, &language, &target) else {
            return;
        };
        let models: Vec<&'static local_ai::Model> = models
            .iter()
            .filter_map(|id| translation_model(id))
            .collect();
        self.translating.error = None;
        self.translating.received.store(0, Ordering::Relaxed);
        self.translating.downloading =
            Some((language.clone(), models.iter().map(|m| m.size).sum()));
        cx.notify();
        let received = self.translating.received.clone();
        self.task(
            cx,
            move |b| install_models(&b.store, &models, &received),
            move |this, result, _| {
                this.translating.downloading = None;
                if let Err(e) = result {
                    this.translating.error = Some(format!("{e:#}"));
                }
                this.replan(&language);
            },
        );
    }

    /// Deletes the models only `language` uses (the half through English
    /// that other downloaded languages share stays).
    pub(super) fn delete_translation_language(&mut self, language: &str, cx: &mut Context<Self>) {
        #[cfg(feature = "envoy")]
        {
            use local_ai::marian;
            let store = self.backend.store.clone();
            let store = &*store;
            let target = translate::target(store);
            let Some(route) = marian::route(language, &target) else {
                return;
            };
            // What the other downloaded languages use.
            let kept: Vec<&str> = marian::languages_into(&target)
                .into_iter()
                .filter(|l| *l != language)
                .filter_map(|l| marian::route(l, &target))
                .filter(|r| r.iter().all(|p| p.model.is_installed(store)))
                .flatten()
                .map(|p| p.model.id)
                .collect();
            for pair in route {
                if !kept.contains(&pair.model.id)
                    && let Err(e) = pair.model.remove(store)
                {
                    self.notice(format!("{e:#}"), true, cx);
                }
            }
        }
        self.replan(language);
        cx.notify();
    }

    /// Messages in `language` are planned again (its models came or went):
    /// forgotten, their language is told again when next shown.
    fn replan(&mut self, language: &str) {
        self.translating.messages.retain(|_, t| {
            !(t.language() == Some(language)
                && matches!(
                    t,
                    Translation::Download { .. }
                        | Translation::Consent { .. }
                        | Translation::Unavailable { .. }
                        | Translation::Failed { .. }
                ))
        });
    }

    /// The banner above an open message in a language the person doesn't
    /// read: what can be done about translating it.
    pub(super) fn translation_banner(
        &self,
        m: &Mail,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.translating.on {
            return None;
        }
        if !self.translating.messages.contains_key(&m.id) {
            let m = m.clone();
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| this.detect_language(&m, cx));
            });
            return None;
        }
        let c = self.colors();
        let state = self.translating.messages.get(&m.id)?.clone();
        let id = m.id.clone();
        let name = |l: &str| detect::name(l);
        let link = |this: &Self, sel: &str, label: &str, action: Action| {
            this.link(sel, label, action, cx).into_any_element()
        };
        let (icon, style, text, actions): (&'static str, BannerStyle, String, Vec<AnyElement>) =
            match state {
                Translation::Detecting | Translation::Read => return None,
                Translation::Offered { language } => (
                    "languages",
                    BannerStyle::Outlined,
                    t!("translate-this-message-is-in", language = name(&language)),
                    vec![
                        self.button(
                            "translate-message",
                            t!("translate-translate"),
                            "",
                            Action::Translate(id.clone()),
                            false,
                            cx,
                        )
                        .into_any_element(),
                        link(
                            self,
                            "translate-always",
                            &t!("translate-always-translate", language = name(&language)),
                            Action::TranslateAlways(language.clone(), true),
                        ),
                        link(
                            self,
                            "translate-never",
                            &t!("translate-never-translate", language = name(&language)),
                            Action::TranslateNever(language.clone(), true),
                        ),
                    ],
                ),
                Translation::Working { language } => (
                    "languages",
                    BannerStyle::Hued(Hue::Sky),
                    t!("translate-translating-from", language = name(&language)),
                    vec![spinner(14., c.muted).into_any_element()],
                ),
                Translation::Consent {
                    language,
                    service,
                    models,
                } => {
                    let host = service.host().unwrap_or_default();
                    let mut actions = vec![
                        self.button(
                            "translate-allow",
                            &t!("translate-allow", service = service.label()),
                            "",
                            Action::AllowTranslationService(id.clone(), service.id().to_owned()),
                            false,
                            cx,
                        )
                        .into_any_element(),
                    ];
                    if let Some(models) = &models {
                        actions.push(link(
                            self,
                            "translate-download-instead",
                            &t!("translate-download-instead", size = models_size(models)),
                            Action::DownloadTranslationModels(id.clone()),
                        ));
                    }
                    (
                        "warning",
                        BannerStyle::Outlined,
                        t!(
                            "translate-sends-to",
                            language = name(&language),
                            service = service.label(),
                            host = host
                        ),
                        actions,
                    )
                }
                Translation::Download { language, models } => (
                    "languages",
                    BannerStyle::Outlined,
                    t!(
                        "translate-needs-download",
                        language = name(&language),
                        size = models_size(&models)
                    ),
                    vec![
                        self.button(
                            "translate-download",
                            t!("translate-download"),
                            "",
                            Action::DownloadTranslationModels(id.clone()),
                            false,
                            cx,
                        )
                        .into_any_element(),
                    ],
                ),
                Translation::Downloading { language, size } => {
                    let received = self.translating.received.load(Ordering::Relaxed);
                    let percent = (received * 100).checked_div(size).unwrap_or(0).min(100);
                    (
                        "languages",
                        BannerStyle::Hued(Hue::Sky),
                        t!(
                            "translate-downloading",
                            language = name(&language),
                            percent = percent
                        ),
                        vec![spinner(14., c.muted).into_any_element()],
                    )
                }
                Translation::Done {
                    language,
                    service,
                    original,
                    ..
                } => (
                    "languages",
                    BannerStyle::Hued(Hue::Sky),
                    if original {
                        t!("translate-original-in", language = name(&language))
                    } else {
                        t!(
                            "translate-translated-from",
                            language = name(&language),
                            service = service.label()
                        )
                    },
                    vec![link(
                        self,
                        "translate-show-original",
                        if original {
                            t!("translate-show-translation")
                        } else {
                            t!("translate-show-original")
                        },
                        Action::ShowTranslationOriginal(id.clone(), !original),
                    )],
                ),
                Translation::Failed { language, error } => (
                    "warning",
                    BannerStyle::Outlined,
                    t!(
                        "translate-couldnt",
                        language = name(&language),
                        error = error
                    ),
                    vec![link(
                        self,
                        "translate-retry",
                        t!("translate-try-again"),
                        Action::Translate(id.clone()),
                    )],
                ),
                Translation::Unavailable { language } => (
                    "languages",
                    BannerStyle::Outlined,
                    {
                        let missing = missing_keys();
                        if missing.is_empty() {
                            t!("translate-nothing-translates", language = name(&language))
                        } else {
                            t!(
                                "translate-nothing-translates-keys",
                                language = name(&language),
                                variables = missing.join(", ")
                            )
                        }
                    },
                    vec![link(
                        self,
                        "translate-never",
                        &t!("translate-never-translate", language = name(&language)),
                        Action::TranslateNever(language.clone(), true),
                    )],
                ),
            };
        Some(
            self.banner("translation-banner", icon, style, text, actions)
                .into_any_element(),
        )
    }

    /// Opens one of Settings → Translation's language menus.
    pub(super) fn translation_menu(
        &mut self,
        menu: TranslationMenu,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        let store = &self.backend.store;
        let target = translate::target(store);
        let by_name = |mut codes: Vec<&'static str>| {
            codes.sort_by_cached_key(|c| detect::name(c));
            codes
        };
        let entries: Vec<Entry> = match menu {
            TranslationMenu::Target => {
                let chosen = store
                    .preference(translate::TARGET_PREFERENCE)
                    .filter(|t| !t.is_empty());
                let system = sys_locale::get_locale()
                    .map(|l| translate::base(&l))
                    .unwrap_or_else(|| "en".into());
                let mut out = vec![Entry::Item {
                    label: t!("translate-target-system", language = detect::name(&system)).into(),
                    icon: "",
                    action: Action::SetTranslationTarget(String::new()),
                    checked: chosen.is_none(),
                    danger: false,
                    swatch: None,
                }];
                out.push(Entry::Separator);
                out.extend(
                    by_name(detect::READ.to_vec())
                        .into_iter()
                        .map(|code| Entry::Item {
                            label: detect::name(code).into(),
                            icon: "",
                            action: Action::SetTranslationTarget(code.to_owned()),
                            checked: chosen.as_deref() == Some(code),
                            danger: false,
                            swatch: None,
                        }),
                );
                out
            }
            TranslationMenu::Always | TranslationMenu::Never => {
                let listed = if menu == TranslationMenu::Always {
                    translate::always(store)
                } else {
                    not_offered(store)
                };
                let codes = detect::READ
                    .iter()
                    .copied()
                    .filter(|c| *c != target && !listed.iter().any(|l| l == c))
                    .collect();
                by_name(codes)
                    .into_iter()
                    .map(|code| {
                        let action = if menu == TranslationMenu::Always {
                            Action::TranslateAlways(code.to_owned(), true)
                        } else {
                            Action::TranslateNever(code.to_owned(), true)
                        };
                        entry(detect::name(code), "", action)
                    })
                    .collect()
            }
            TranslationMenu::Download => {
                #[cfg(feature = "envoy")]
                {
                    let codes = local_ai::marian::languages_into(&target)
                        .into_iter()
                        .filter(|l| {
                            translate::missing_models(store, l, &target)
                                .is_some_and(|m| !m.is_empty())
                        })
                        .collect();
                    by_name(codes)
                        .into_iter()
                        .map(|code| {
                            let missing =
                                translate::missing_models(store, code, &target).unwrap_or_default();
                            entry(
                                t!(
                                    "translate-language-size",
                                    language = detect::name(code),
                                    size = models_size(&missing)
                                ),
                                "",
                                Action::DownloadTranslationLanguage(code.to_owned()),
                            )
                        })
                        .collect()
                }
                #[cfg(not(feature = "envoy"))]
                Vec::new()
            }
        };
        if !entries.is_empty() {
            self.open_menu_here(entries, w, cx);
        }
    }

    /// Translates into `language` from now on ("" for the system's).
    pub(super) fn set_translation_target(&mut self, language: &str, cx: &mut Context<Self>) {
        let _ = self
            .backend
            .store
            .set_preference(translate::TARGET_PREFERENCE, &translate::base(language));
        // What is offered, and how, depends on it.
        self.translating.messages.clear();
        *self.prepared_html.borrow_mut() = None;
        cx.notify();
    }

    /// A small rounded tag.
    fn translation_pill(&self, text: impl Into<SharedString>, accent: bool) -> Div {
        let c = self.colors();
        let (fg, bg) = if accent {
            (c.accent, rgba((c.accent << 8) | 0x1f))
        } else {
            (c.muted, rgba((c.border << 8) | 0x99))
        };
        div()
            .flex_shrink_0()
            .px(px(6.))
            .py(px(1.))
            .rounded(px(radius_xs()))
            .bg(bg)
            .text_size(c.ts(11.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(fg))
            .child(text.into())
    }

    /// Languages as removable chips, and a button adding one from a menu.
    fn language_chips(
        &self,
        id: &str,
        languages: &[String],
        remove: fn(String, bool) -> Action,
        add: TranslationMenu,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .children(languages.iter().map(|language| {
                let selector = format!("{id}-{language}");
                let action = remove(language.clone(), false);
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .flex()
                    .items_center()
                    .gap_1()
                    .h(px(24.))
                    .pl_2()
                    .pr_1()
                    .rounded_full()
                    .bg(rgb(c.soft))
                    .text_size(c.ts(12.))
                    .child(detect::name(language))
                    .child(
                        div()
                            .size(px(18.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(c.border)))
                            .child(icon_el("close", 11., c.muted)),
                    )
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
            }))
            .child(
                self.small_button(
                    format!("{id}-add"),
                    t!("translate-add"),
                    "plus",
                    Action::TranslationMenu(add),
                    cx,
                )
                .h(px(24.)),
            )
    }

    /// Local AI's line about translation: Picacho's own translation models
    /// are on-device models too, kept and managed by Translation.
    pub(super) fn translation_summary_row(&self, cx: &Context<Self>) -> Div {
        let store = &self.backend.store;
        #[cfg(feature = "envoy")]
        let downloaded = {
            let target = translate::target(store);
            local_ai::marian::languages_into(&target)
                .into_iter()
                .filter(|l| {
                    translate::missing_models(store, l, &target).is_some_and(|m| m.is_empty())
                })
                .count()
        };
        #[cfg(not(feature = "envoy"))]
        let downloaded = 0usize;
        let caption = if !self.translating.on {
            t!("translate-local-ai-off").to_owned()
        } else if downloaded == 0 {
            t!("translate-local-ai-none").to_owned()
        } else {
            t!(
                "translate-local-ai-downloaded",
                count = downloaded,
                size = format!(
                    "{:.0}",
                    local_ai::translation_size(store) as f64 / 1_000_000.
                )
            )
        };
        self.setting_row(
            t!("translate-translate-mail"),
            &caption,
            self.small_button(
                "local-ai-translation".into(),
                t!("translate-open-settings"),
                "languages",
                Action::SettingsPage(Page::Translation),
                cx,
            ),
        )
    }

    /// Settings → Translation's Envoy Translate: whether its models come
    /// first, the languages downloaded (with Delete), and Download a
    /// Language.
    fn own_models_group(&self, target: &str, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        #[cfg_attr(not(feature = "envoy"), allow(unused_mut))]
        let mut rows = Rows::new();
        #[cfg(feature = "envoy")]
        {
            let store = &self.backend.store;
            let muted = |text: String| {
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(text)
            };
            let languages = local_ai::marian::languages_into(target);
            if languages.is_empty() {
                // None at all in this build (none published yet), or none
                // into the person's language.
                return rows.row(muted(if local_ai::marian::models().is_empty() {
                    t!("translate-no-models-here").to_owned()
                } else {
                    t!("translate-no-models-into", language = detect::name(target))
                }));
            }
            rows = rows.row(self.switch_setting(
                t!("translate-own-models"),
                t!("translate-own-models-caption"),
                "translate-own-models".into(),
                self.translating.own_models,
                Action::SetTranslationOwnModels(!self.translating.own_models),
                cx,
            ));
            if let Some(error) = &self.translating.error {
                rows = rows.row(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(error.clone()),
                );
            }
            let mut downloaded = languages
                .iter()
                .copied()
                .filter(|l| {
                    translate::missing_models(store, l, target).is_some_and(|m| m.is_empty())
                })
                .collect::<Vec<_>>();
            downloaded.sort_by_cached_key(|l| detect::name(l));
            for language in &downloaded {
                let size: u64 = local_ai::marian::route(language, target)
                    .unwrap_or_default()
                    .iter()
                    .map(|p| p.model.size)
                    .sum();
                let selector = format!("translate-language-{language}");
                rows = rows.row(
                    div()
                        .id(SharedString::from(selector.clone()))
                        .debug_selector(move || selector)
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(icon_el("check", 14., c.accent))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(c.ts(13.))
                                .child(detect::name(language)),
                        )
                        .child(
                            div()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(t!(
                                    "translate-mb",
                                    mb = format!("{:.0}", size as f64 / 1e6)
                                )),
                        )
                        .child(self.link(
                            &format!("translate-delete-{language}"),
                            t!("translate-delete"),
                            Action::DeleteTranslationLanguage((*language).to_owned()),
                            cx,
                        )),
                );
            }
            if let Some((language, size)) = &self.translating.downloading {
                let received = self.translating.received.load(Ordering::Relaxed);
                let percent = (received * 100).checked_div(*size).unwrap_or(0).min(100);
                let selector = format!("translate-language-{language}");
                rows = rows.row(
                    div()
                        .id(SharedString::from(selector.clone()))
                        .debug_selector(move || selector)
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(spinner(14., c.muted))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(c.ts(13.))
                                .child(detect::name(language)),
                        )
                        .child(
                            div()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(t!("translate-model-downloading", percent = percent)),
                        ),
                );
            } else if downloaded.is_empty() {
                rows = rows.row(muted(t!("translate-none-downloaded").to_owned()));
            }
            let more = languages.len() > downloaded.len();
            rows = rows.row(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(200.))
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!(
                                "translate-models-caption",
                                language = detect::name(target)
                            )),
                    )
                    .when(more && self.translating.downloading.is_none(), |d| {
                        d.child(self.small_button(
                            "translate-download-language".into(),
                            t!("translate-download-language"),
                            "chevron-down",
                            Action::TranslationMenu(TranslationMenu::Download),
                            cx,
                        ))
                    }),
            );
            rows = rows.row(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_1()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    // Their licenses ask for credit (CC-BY-4.0, Apache-2.0).
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(200.))
                            .child(t!("translate-models-credit")),
                    )
                    .child(self.link(
                        "translate-local-ai",
                        t!("translate-local-ai-link"),
                        Action::SettingsPage(Page::LocalAi),
                        cx,
                    )),
            );
        }
        #[cfg(not(feature = "envoy"))]
        let _ = (target, cx, c);
        rows
    }

    /// Settings → Translation.
    pub(super) fn translation_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let store = &self.backend.store;
        let on = self.translating.on;
        let target = translate::target(store);
        let chosen = store
            .preference(translate::TARGET_PREFERENCE)
            .is_some_and(|t| !t.is_empty());

        let mut general = Rows::new().row(self.switch_setting(
            t!("translate-translate-mail"),
            t!("translate-translate-mail-caption"),
            "translate".into(),
            on,
            Action::SetTranslation(!on),
            cx,
        ));
        general = self.shown_with(general, on, t!("translate-translate-mail"), |general| {
            general
                .row(self.setting_row(
                    t!("translate-into"),
                    if chosen {
                        ""
                    } else {
                        t!("translate-into-system")
                    },
                    self.small_button(
                        "translate-target".into(),
                        &detect::name(&target),
                        "chevron-down",
                        Action::TranslationMenu(TranslationMenu::Target),
                        cx,
                    ),
                ))
                .row(self.setting(
                    t!("translate-always-title"),
                    t!("translate-always-caption"),
                    self.language_chips(
                        "translate-always",
                        &translate::always(store),
                        Action::TranslateAlways,
                        TranslationMenu::Always,
                        cx,
                    ),
                ))
                .row(self.setting(
                    t!("translate-never-title"),
                    &t!("translate-never-caption", language = detect::name(&target)),
                    self.language_chips(
                        "translate-never",
                        &not_offered(store),
                        Action::TranslateNever,
                        TranslationMenu::Never,
                        cx,
                    ),
                ))
        });

        // Who translates, in the order they're tried, and where the mail goes.
        let mut services = Rows::new().row(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("translate-services-caption")),
        );
        for (i, service) in translate::services(store).into_iter().enumerate() {
            let remote = !service.on_device();
            let host = service.host().unwrap_or_default();
            let allowed = translate::consented(store, service);
            let selector = format!("translate-service-{}", service.id());
            services = services.row(
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_1()
                    .child(
                        div()
                            .w(px(18.))
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(format!("{}.", i + 1)),
                    )
                    .child(
                        div()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(service.label()),
                    )
                    .child(if remote {
                        self.translation_pill(t!("translate-pill-sends", host = host), false)
                    } else {
                        self.translation_pill(t!("translate-pill-on-device"), true)
                    })
                    .child(div().flex_1())
                    .when(remote && allowed, |d| {
                        d.child(self.link(
                            &format!("translate-revoke-{}", service.id()),
                            t!("translate-stop-allowing"),
                            Action::RevokeTranslationService(service.id().to_owned()),
                            cx,
                        ))
                    })
                    .when(remote && !allowed, |d| {
                        d.child(
                            div()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(t!("translate-asks-first")),
                        )
                    }),
            );
        }
        // The services left out for want of a key, so it's clear how to add them.
        let missing = missing_keys();
        if !missing.is_empty() {
            services = services.row(
                div()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(t!(
                        "translate-services-need-keys",
                        variables = missing.join(", ")
                    )),
            );
        }

        self.settings_column()
            .child(self.settings_group(t!("translate-translation"), general))
            .when(on, |d| {
                d.child(self.settings_group(t!("translate-services"), services))
                    .when(cfg!(feature = "envoy"), |d| {
                        d.child(self.settings_group(
                            t!("translate-models"),
                            self.own_models_group(&target, cx),
                        ))
                    })
            })
            .into_any_element()
    }
}

/// Settings → Translation's language menus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TranslationMenu {
    /// The language translated into.
    Target,
    /// A language to always translate.
    Always,
    /// A language never offered.
    Never,
    /// A language to download Envoy Translate's models for.
    #[cfg_attr(not(feature = "envoy"), allow(dead_code))]
    Download,
}

/// The languages never offered for translation: Never and the languages
/// read besides the target (both are the same choice in Settings).
fn not_offered(store: &Store) -> Vec<String> {
    let mut all = translate::never(store);
    let target = translate::target(store);
    for l in translate::read(store) {
        if l != target && !all.contains(&l) {
            all.push(l);
        }
    }
    all
}

/// The variables of the translation services left out for want of a key
/// (or, for LibreTranslate, of a server of one's own that takes none).
fn missing_keys() -> Vec<&'static str> {
    use crate::manage::translate::keys;
    let mut out = Vec::new();
    if keys::deepl().is_none() {
        out.push("PICACHO_DEEPL_API_KEY");
    }
    if keys::libretranslate().is_none() {
        out.push("PICACHO_LIBRETRANSLATE_API_KEY");
        out.push("PICACHO_LIBRETRANSLATE_URL");
    }
    out
}

/// Installs `models` one after the other, `received` counting the bytes of
/// them all. Blocks; run off the window's thread.
fn install_models(
    store: &Store,
    models: &[&'static local_ai::Model],
    received: &AtomicU64,
) -> anyhow::Result<()> {
    let mut done = 0;
    for model in models {
        if model.is_installed(store) {
            continue;
        }
        let step = AtomicU64::new(0);
        let finished = std::sync::atomic::AtomicBool::new(false);
        // Progress across every model, read while each downloads.
        crate::sys::thread::scope(|s| -> anyhow::Result<()> {
            s.spawn(|| {
                while !finished.load(Ordering::Relaxed) {
                    received.store(done + step.load(Ordering::Relaxed), Ordering::Relaxed);
                    crate::sys::thread::sleep(std::time::Duration::from_millis(100));
                }
            });
            let installed = model.install(store, &step);
            finished.store(true, Ordering::Relaxed);
            installed
        })?;
        done += model.size;
    }
    Ok(())
}

/// One of Picacho's own models, by id.
fn translation_model(id: &str) -> Option<&'static local_ai::Model> {
    #[cfg(feature = "envoy")]
    {
        local_ai::marian::by_id(id)
    }
    #[cfg(not(feature = "envoy"))]
    {
        let _ = id;
        None
    }
}

/// The download size of `models`, as "81.1 MB".
fn models_size(models: &[&str]) -> String {
    let bytes: u64 = models
        .iter()
        .filter_map(|id| translation_model(id))
        .map(|m| m.size)
        .sum();
    t!(
        "translate-mb",
        mb = format!("{:.0}", bytes as f64 / 1_000_000.)
    )
}
