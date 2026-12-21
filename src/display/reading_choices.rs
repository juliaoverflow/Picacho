//! The reader's per-sender and per-message reading choices:
//!
//! - Whose mail loads remote content (images, stylesheets, fonts) while
//!   it's blocked for everyone else: a sender's address, or everyone at a
//!   domain (`manage::reading::RemoteSenders`). Chosen from the menu
//!   beside the reader's remote images switch, and listed, added and
//!   removed in Settings → Reading. A message's own switch still wins for
//!   that message.
//! - The sites whose content never loads in mail, remote content allowed
//!   or not, as trackers (`manage::spy_pixels::TrackerList`): blocked
//!   from an image's menu in the reader, and listed, added and removed in
//!   Settings → Reading. With the known services and the accounts' own
//!   addresses, they make the reader's `TrackerPolicy`.
//! - The text encoding a message is read in, where its sender labelled it
//!   wrongly (or not at all) and it shows as mojibake: chosen from the
//!   message's menus, kept per message, and applied each time its source
//!   is read (`Backend::chosen_charset`).
//! - Which language a multilingual message (RFC 8255) is read in, where
//!   it comes in several: the person's own unless another is chosen from
//!   the message's menus, kept per message (`Backend::chosen_language`).
//!   It also lets the person compare the versions, which needn't say the
//!   same (RFC 8255 §10).
use super::*;
use crate::manage::reading::{
    CHARSETS, CharsetScript, REMOTE_SENDERS_PREFERENCE, RemoteSenders, charset_key, sender_entries,
};
use crate::manage::spy_pixels::{BLOCKED_PREFERENCE, TrackerList, TrackerPolicy};

impl MailApp {
    /// Saves whose mail loads remote content, and shows the open message
    /// again under it.
    pub(super) fn set_remote_senders(&mut self, next: RemoteSenders, cx: &mut Context<Self>) {
        let before = std::mem::replace(&mut self.remote_senders, next);
        let json = self.remote_senders.to_json();
        self.save_preference(REMOTE_SENDERS_PREFERENCE, &json, cx, move |this, cx| {
            this.remote_senders = before;
            this.options_cache.borrow_mut().take();
            this.html_view.update(cx, |view, cx| view.clear(cx));
        });
        self.options_cache.borrow_mut().take();
        self.html_view.update(cx, |view, cx| view.clear(cx));
        cx.notify();
    }

    /// Saves the sites whose content never loads, and shows the open
    /// message again under them.
    pub(super) fn set_tracker_list(&mut self, next: TrackerList, cx: &mut Context<Self>) {
        let before = std::mem::replace(&mut self.tracker_list, next);
        let json = self.tracker_list.to_json();
        self.save_preference(BLOCKED_PREFERENCE, &json, cx, move |this, cx| {
            this.tracker_list = before;
            cx.notify();
        });
        // The views take the new policy as they're shown next.
        cx.notify();
    }

    /// What the reader doesn't load as a tracker: the known services, the
    /// sites blocked, and anything carrying one of the accounts' own
    /// addresses. Made again only when one of those changes, so every
    /// view showing mail shares it (and keeps its document).
    pub(super) fn tracker_policy(&self) -> Arc<TrackerPolicy> {
        use std::hash::{Hash, Hasher};
        // Each account's address and its other sending addresses.
        let addresses: Vec<String> = self
            .accounts
            .iter()
            .flat_map(|a| {
                std::iter::once(a.email.as_str())
                    .chain(a.identities.iter().map(|i| i.email.as_str()))
            })
            .map(|e| e.trim().to_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        let key = {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (&addresses, self.tracker_list.iter().collect::<Vec<_>>()).hash(&mut h);
            h.finish()
        };
        let mut cached = self.tracker_policy.borrow_mut();
        if let Some((made_for, policy)) = cached.as_ref()
            && *made_for == key
        {
            return policy.clone();
        }
        let policy = Arc::new(TrackerPolicy::new(
            &self.tracker_list,
            addresses.iter().map(String::as_str),
        ));
        *cached = Some((key, policy.clone()));
        policy
    }

    /// Settings → Reading: the sites blocked as trackers, each with
    /// Remove, and a field to add one.
    pub(super) fn tracker_setting(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let listed = self.tracker_list.iter().enumerate().map(|(i, site)| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(icon_el("shield", 16., c.muted))
                .child(div().flex_1().min_w_0().truncate().child(site.clone()))
                .child(self.button(
                    format!("blocked-tracker-remove-{i}"),
                    t!("settings-remove"),
                    "",
                    Action::UnblockTrackers(site.clone()),
                    false,
                    cx,
                ))
        });
        self.setting(
            t!("reading-choices-blocked-trackers"),
            t!("reading-choices-blocked-trackers-about"),
            div()
                .id("blocked-trackers-setting")
                .debug_selector(|| "blocked-trackers-setting".into())
                .flex()
                .flex_col()
                .gap_2()
                .max_w(px(460.))
                .children(listed)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("blocked-tracker-input")
                                .flex_1()
                                .min_w_0()
                                .child(field(Input::new(self.tracker_input.shown(cx)), c, false)),
                        )
                        .child(self.button(
                            "blocked-tracker-add",
                            t!("reading-choices-add"),
                            "plus",
                            Action::AddBlockedTrackers,
                            false,
                            cx,
                        )),
                ),
        )
    }

    /// The menu beside the remote images switch: load remote content for
    /// this sender, or everyone at their domain, from now on; or stop.
    pub(super) fn remote_sender_entries(&self, m: &Mail) -> Vec<Entry> {
        let Some((address, domain)) = sender_entries(&m.from) else {
            return Vec::new();
        };
        if let Some(listed) = self.remote_senders.entry_for(&m.from) {
            return vec![entry(
                t!("reading-choices-stop-loading-from", sender = listed.clone()),
                "image-off",
                Action::DisallowRemoteFrom(listed),
            )];
        }
        vec![
            entry(
                t!("reading-choices-always-load-from", sender = address.clone()),
                "image",
                Action::AllowRemoteFrom(address),
            ),
            entry(
                t!(
                    "reading-choices-always-load-from-everyone-at",
                    domain = domain.trim_start_matches('@')
                ),
                "image",
                Action::AllowRemoteFrom(domain),
            ),
        ]
    }

    /// Settings → Reading: the senders whose remote content loads while
    /// it's blocked, each with Remove, and a field to add one.
    pub(super) fn remote_sender_setting(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let listed = self.remote_senders.iter().enumerate().map(|(i, entry)| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(icon_el("image", 16., c.muted))
                .child(div().flex_1().min_w_0().truncate().child(entry.clone()))
                .child(self.button(
                    format!("remote-sender-remove-{i}"),
                    t!("settings-remove"),
                    "",
                    Action::DisallowRemoteFrom(entry.clone()),
                    false,
                    cx,
                ))
        });
        self.setting(
            t!("reading-choices-load-remote-content-from"),
            t!("reading-choices-load-remote-content-from-about"),
            div()
                .id("remote-senders-setting")
                .debug_selector(|| "remote-senders-setting".into())
                .flex()
                .flex_col()
                .gap_2()
                .max_w(px(460.))
                .children(listed)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("remote-sender-input")
                                .flex_1()
                                .min_w_0()
                                .child(field(
                                    Input::new(self.remote_sender_input.shown(cx)),
                                    c,
                                    false,
                                )),
                        )
                        .child(self.button(
                            "remote-sender-add",
                            t!("reading-choices-add"),
                            "plus",
                            Action::AddRemoteSender,
                            false,
                            cx,
                        )),
                ),
        )
    }

    /// The text encoding chosen for `m`, if one was (an encoding_rs name).
    pub(super) fn chosen_charset(&self, m: &Mail) -> Option<&'static str> {
        self.backend
            .store
            .preference(&charset_key(&m.account, &m.id))
            .and_then(|label| encoding_rs::Encoding::for_label(label.as_bytes()))
            .map(|e| e.name())
    }

    /// The encodings `m` can be read in: as labelled, then each by script.
    pub(super) fn charset_entries(&self, m: &Mail) -> Vec<Entry> {
        let chosen = self.chosen_charset(m);
        let mut entries = vec![
            checked(
                t!("reading-choices-as-the-message-says"),
                chosen.is_none(),
                Action::SetCharset(None),
            ),
            Entry::Separator,
        ];
        entries.extend(CHARSETS.iter().map(|&(script, name)| {
            checked(
                charset_label(script, name),
                chosen == encoding_rs::Encoding::for_label(name.as_bytes()).map(|e| e.name()),
                Action::SetCharset(Some(name.to_owned())),
            )
        }));
        entries
    }

    /// Reads the open message again in `label`'s encoding (or as labelled).
    pub(super) fn set_charset(&mut self, label: Option<String>, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(a) = self.account_of(&m) else {
            self.notice(t!("reading-choices-only-mail-from-an-account"), true, cx);
            return;
        };
        let key = charset_key(&m.account, &m.id);
        let store = self.backend.store.clone();
        let id = m.id.clone();
        self.task(
            cx,
            move |b| {
                // Too large to keep: its text came from its parts, and
                // there's no source to read again.
                if b.store.raw(&m.id)?.is_none() {
                    b.read(&a, &m)?;
                    anyhow::ensure!(
                        b.store.raw(&m.id)?.is_some(),
                        t!("reading-choices-this-message-is-too-large")
                    );
                }
                match &label {
                    Some(label) => store.set_preference(&key, label)?,
                    None => store.remove_preference(&key)?,
                }
                b.read(&a, &m)
            },
            move |this, result, cx| match result {
                Ok(mut mail) => {
                    if let Some(at) = this.messages.position(&id) {
                        mail.unread = this.messages.entries()[at].unread();
                        this.messages.set(at, mail.into());
                    }
                    *this.prepared_html.borrow_mut() = None;
                    this.html_view.update(cx, |view, cx| view.clear(cx));
                    cx.notify();
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }
}

impl MailApp {
    /// The languages `m` can be read in: yours (checked unless another was
    /// chosen), then each it comes in, the one shown checked.
    pub(super) fn language_entries(&self, m: &Mail) -> Vec<Entry> {
        let chosen = self.backend.chosen_language(m);
        let mut entries = vec![
            checked(
                t!("reading-choices-language-yours"),
                chosen.is_none(),
                Action::SetMessageLanguage(None),
            ),
            Entry::Separator,
        ];
        entries.extend(m.languages().iter().enumerate().map(|(i, v)| {
            checked(
                version_label(v),
                v.shown,
                Action::SetMessageLanguage(Some(i)),
            )
        }));
        entries
    }

    /// Reads multilingual mail kept here again where the person's
    /// languages changed (`Backend::follow_reading_languages`), and shows
    /// the rows loaded here as they read now.
    pub(super) fn follow_reading_languages(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| {
                let ids = b.follow_reading_languages()?;
                b.store.messages_by_ids(&ids)
            },
            |this, result, cx| {
                let Ok(read) = result else { return };
                let mut open = false;
                for (id, mut mail) in read {
                    let Some(at) = this.messages.position(&id) else {
                        continue;
                    };
                    open |= this.selected.as_deref() == Some(id.as_str());
                    mail.unread = this.messages.entries()[at].unread();
                    this.messages.set(at, mail.into());
                }
                if open {
                    *this.prepared_html.borrow_mut() = None;
                    this.html_view.update(cx, |view, cx| view.clear(cx));
                }
            },
        );
    }

    /// Reads the open message again in its language `version` (`None`:
    /// yours).
    pub(super) fn set_message_language(&mut self, version: Option<usize>, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(a) = self.account_of(&m) else {
            self.notice(t!("reading-choices-only-mail-from-an-account"), true, cx);
            return;
        };
        let id = m.id.clone();
        self.task(
            cx,
            move |b| b.choose_language(&a, &m, version),
            move |this, result, cx| match result {
                Ok(mut mail) => {
                    if let Some(at) = this.messages.position(&id) {
                        mail.unread = this.messages.entries()[at].unread();
                        this.messages.set(at, mail.into());
                    }
                    *this.prepared_html.borrow_mut() = None;
                    this.html_view.update(cx, |view, cx| view.clear(cx));
                    cx.notify();
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }
}

/// "Deutsch (original)": a language version's name in that language, and
/// how it was translated where the message says.
fn version_label(v: &crate::manage::model::LanguageVersion) -> String {
    if v.independent() {
        return t!("reading-choices-language-independent").to_owned();
    }
    let language = crate::manage::spelling::language_name(&v.tag);
    match v.translation.as_str() {
        "original" => t!("reading-choices-language-original", language = language),
        "human" => t!("reading-choices-language-human", language = language),
        "automated" => t!("reading-choices-language-automated", language = language),
        _ => language,
    }
}

/// "Cyrillic (KOI8-R)": the script an encoding is for, and its name.
fn charset_label(script: CharsetScript, name: &str) -> String {
    let encoding = encoding_rs::Encoding::for_label(name.as_bytes()).map_or(name, |e| e.name());
    match script {
        CharsetScript::Unicode => t!("reading-choices-unicode", encoding = encoding),
        CharsetScript::Western => t!("reading-choices-western", encoding = encoding),
        CharsetScript::CentralEuropean => {
            t!("reading-choices-central-european", encoding = encoding)
        }
        CharsetScript::Cyrillic => t!("reading-choices-cyrillic", encoding = encoding),
        CharsetScript::Greek => t!("reading-choices-greek", encoding = encoding),
        CharsetScript::Turkish => t!("reading-choices-turkish", encoding = encoding),
        CharsetScript::Hebrew => t!("reading-choices-hebrew", encoding = encoding),
        CharsetScript::Arabic => t!("reading-choices-arabic", encoding = encoding),
        CharsetScript::Baltic => t!("reading-choices-baltic", encoding = encoding),
        CharsetScript::Vietnamese => t!("reading-choices-vietnamese", encoding = encoding),
        CharsetScript::Thai => t!("reading-choices-thai", encoding = encoding),
        CharsetScript::Japanese => t!("reading-choices-japanese", encoding = encoding),
        CharsetScript::ChineseSimplified => {
            t!("reading-choices-chinese-simplified", encoding = encoding)
        }
        CharsetScript::ChineseTraditional => {
            t!("reading-choices-chinese-traditional", encoding = encoding)
        }
        CharsetScript::Korean => t!("reading-choices-korean", encoding = encoding),
    }
}
