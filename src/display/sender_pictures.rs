//! Senders' pictures on message rows and headers (`manage::sender_pictures`):
//! a verified brand logo (BIMI) with its badge, else the sender's photo,
//! else their domain's website icon as a rounded square (not verified, so
//! never drawn like a logo), else initials. Mail the receiving server
//! found forged (its Authentication-Results), or took for spam, shows
//! initials whatever is known of the address it claims. Senders are
//! looked up as their rows are first drawn and as new mail arrives, a few
//! at a time off the window's thread, each shown as it's found.
use super::*;
use crate::manage::sender_pictures::{IconRoute, Picture, Source, sender_address};
use futures::StreamExt as _;

/// Senders looked up in one go; the rest wait for the next.
const BATCH: usize = 12;
/// How long rows drawn together gather their senders before they're asked.
const GATHER: std::time::Duration = std::time::Duration::from_millis(150);
/// Addresses remembered as asked this session; past it, they're asked again.
const MAX_ASKED: usize = 20_000;

/// What a sender is drawn with.
#[derive(Clone, Copy)]
pub(super) enum Mark<'a> {
    /// A verified brand logo (BIMI).
    Brand(&'a std::path::PathBuf),
    Photo(&'a std::path::PathBuf),
    /// Their domain's website icon.
    Icon(&'a std::path::PathBuf),
}

impl Mark<'_> {
    pub(super) fn path(&self) -> &std::path::PathBuf {
        match self {
            Mark::Brand(p) | Mark::Photo(p) | Mark::Icon(p) => p,
        }
    }
}

#[derive(Default)]
pub(super) struct SenderLookups {
    asked: HashSet<String>,
    waiting: Vec<(String, String)>,
    scheduled: bool,
    running: bool,
    /// The address book's revision when last asked: a change asks again.
    revision: u64,
}

pub(super) struct SenderPictures {
    pub(super) found: HashMap<String, Picture>,
    pub(super) lookups: std::cell::RefCell<SenderLookups>,
    pub(super) on: HashSet<Source>,
    /// Senders whose pictures are hidden by hand.
    pub(super) hidden: HashSet<String>,
    /// Accounts whose pictures need permission (id, address).
    pub(super) to_allow: Vec<(String, String)>,
    /// How website icons are fetched.
    pub(super) route: IconRoute,
    /// The icon service's address being typed, and whether its field shows
    /// though none is chosen yet.
    pub(super) service: LazyInput,
    pub(super) service_open: bool,
    pub(super) service_error: Option<String>,
}

/// The choices of how icons are fetched, as Settings → Privacy offers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RouteChoice {
    DuckDuckGo,
    Service,
    Direct,
}

impl SenderPictures {
    pub(super) fn load(backend: &Backend) -> Self {
        Self {
            found: backend.sender_pictures(),
            lookups: Default::default(),
            on: Source::ALL
                .into_iter()
                .filter(|s| backend.sender_picture_on(*s))
                .collect(),
            hidden: backend.hidden_senders(),
            to_allow: Vec::new(),
            route: backend.icon_route(),
            service: LazyInput::new(|| "https://icons.example.com/{domain}.ico".into(), false),
            service_open: false,
            service_error: None,
        }
    }
}

/// Whether `m`'s sender may be shown with a picture: not where the
/// receiving server found the From domain forged, nor in spam.
pub(super) fn pictured(m: &Mail) -> bool {
    m.sender_auth() != Some(false)
        && m.folder != Folder::Junk
        && !m.spam_report().is_some_and(|v| v.says_spam())
}

impl MailApp {
    /// What message `m`'s sender is drawn with, if not initials. A sender
    /// not looked up yet is, shortly.
    pub(super) fn sender_mark<'a>(&'a self, m: &Mail, cx: &Context<Self>) -> Option<Mark<'a>> {
        let mark = self.known_sender_mark(m);
        if mark.is_none() {
            self.want_sender(m, cx);
        }
        mark
    }

    /// `sender_mark`, without looking anyone up.
    pub(super) fn known_sender_mark<'a>(&'a self, m: &Mail) -> Option<Mark<'a>> {
        if let Some(path) = self.brand_marks.get(&m.id) {
            return Some(Mark::Brand(path));
        }
        if self.senders.found.is_empty() || !pictured(m) {
            return None;
        }
        self.address_mark(&sender_address(&m.from)?)
    }

    /// What `address` is drawn with, where there's no message to vouch
    /// for it (a conversation's people, the Summary's lists).
    pub(super) fn address_mark(&self, address: &str) -> Option<Mark<'_>> {
        if self.senders.hidden.contains(address) {
            return None;
        }
        let picture = self.senders.found.get(address)?;
        Some(match picture.source {
            Source::Icon => Mark::Icon(&picture.path),
            _ => Mark::Photo(&picture.path),
        })
    }

    /// `address_mark` for a From line, looked up shortly where unknown
    /// (`account`'s mail named it).
    pub(super) fn line_mark(
        &self,
        from: &str,
        account: &str,
        cx: &Context<Self>,
    ) -> Option<Mark<'_>> {
        let address = sender_address(from)?;
        let mark = self.address_mark(&address);
        if mark.is_none() {
            self.want_address(address, account, cx);
        }
        mark
    }

    fn want_sender(&self, m: &Mail, cx: &Context<Self>) {
        if m.from.is_empty() || !pictured(m) {
            return;
        }
        if let Some(address) = sender_address(&m.from) {
            self.want_address(address, &m.account, cx);
        }
    }

    /// New mail's senders, looked up before their rows are drawn.
    pub(super) fn look_up_arrivals(&self, arrived: &[Mail], cx: &Context<Self>) {
        for m in arrived {
            self.want_sender(m, cx);
        }
    }

    fn want_address(&self, address: String, account: &str, cx: &Context<Self>) {
        // Tests stay off the network, and their windows free of timers.
        if cfg!(test) || self.senders.hidden.contains(&address) {
            return;
        }
        let revision = self.backend.store.records_revision();
        let mut lookups = self.senders.lookups.borrow_mut();
        if lookups.revision != revision || lookups.asked.len() >= MAX_ASKED {
            lookups.revision = revision;
            lookups.asked = HashSet::new();
        }
        if !lookups.asked.insert(address.clone()) {
            return;
        }
        lookups.waiting.push((address, account.to_owned()));
        if !lookups.scheduled && !lookups.running {
            lookups.scheduled = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(GATHER).await;
                let _ = this.update(cx, |this, cx| this.look_up_senders(cx));
            })
            .detach();
        }
    }

    fn look_up_senders(&mut self, cx: &mut Context<Self>) {
        let batch: Vec<(String, String)> = {
            let mut lookups = self.senders.lookups.borrow_mut();
            lookups.scheduled = false;
            if lookups.running || lookups.waiting.is_empty() {
                return;
            }
            lookups.running = true;
            // The rows drawn last are the ones on screen now.
            let from = lookups.waiting.len().saturating_sub(BATCH);
            lookups.waiting.drain(from..).collect()
        };
        let backend = self.backend.clone();
        let (sender, mut found) = futures::channel::mpsc::unbounded();
        let looking = cx.background_executor().spawn(async move {
            backend.find_sender_pictures(&batch, &|address, picture| {
                let _ = sender.unbounded_send((address, picture));
            });
        });
        cx.spawn(async move |this, cx| {
            // Each shown as it's found, not when the slowest is.
            while let Some((address, picture)) = found.next().await {
                let _ = this.update(cx, |this, cx| {
                    match picture {
                        Some(p) => this.senders.found.insert(address, p),
                        None => this.senders.found.remove(&address),
                    };
                    cx.notify();
                });
            }
            looking.await;
            let _ = this.update(cx, |this, cx| {
                let more = {
                    let mut lookups = this.senders.lookups.borrow_mut();
                    lookups.running = false;
                    !lookups.waiting.is_empty()
                };
                if more {
                    this.look_up_senders(cx);
                }
            });
        })
        .detach();
    }

    /// Asks every sender again (after a source or permission changed).
    fn ask_senders_again(&mut self) {
        self.senders.found = self.backend.sender_pictures();
        self.senders.lookups.borrow_mut().asked.clear();
    }

    /// A message's menu: Refresh Picture, and Hide (or Show) Picture.
    pub(super) fn sender_picture_entries(&self, m: &Mail) -> Vec<Entry> {
        let Some(address) = sender_address(&m.from) else {
            return Vec::new();
        };
        let hidden = self.senders.hidden.contains(&address);
        let mut entries = Vec::new();
        if !hidden {
            entries.push(entry(
                t!("sender-pictures-refresh"),
                "refresh",
                Action::RefreshSenderPicture(address.clone()),
            ));
        }
        entries.push(entry(
            if hidden {
                t!("sender-pictures-show")
            } else {
                t!("sender-pictures-hide")
            },
            if hidden { "eye" } else { "eye-off" },
            Action::HideSenderPicture(address, !hidden),
        ));
        entries
    }

    /// Looks a sender up again.
    pub(super) fn refresh_sender_picture(&mut self, address: String, cx: &mut Context<Self>) {
        let account = self
            .selected_ref()
            .map(|m| m.account.to_string())
            .unwrap_or_default();
        if let Err(e) = self.backend.refresh_sender_picture(&address) {
            self.notice(format!("{e:#}"), true, cx);
            return;
        }
        self.senders.found.remove(&address);
        self.senders.lookups.borrow_mut().asked.remove(&address);
        self.want_address(address, &account, cx);
        cx.notify();
    }

    /// Hides a sender's picture whatever is found, or shows it again.
    pub(super) fn hide_sender_picture(
        &mut self,
        address: String,
        hide: bool,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = self.backend.set_sender_picture_hidden(&address, hide) {
            self.notice(format!("{e:#}"), true, cx);
            return;
        }
        if hide {
            self.senders.hidden.insert(address);
        } else {
            self.senders.hidden.remove(&address);
            self.senders.lookups.borrow_mut().asked.remove(&address);
        }
        cx.notify();
    }

    /// Settings → Privacy: forgets every sender's picture, to look them up
    /// again.
    pub(super) fn clear_sender_pictures(&mut self, cx: &mut Context<Self>) {
        if let Err(e) = self.backend.clear_sender_pictures() {
            self.notice(format!("{e:#}"), true, cx);
            return;
        }
        self.ask_senders_again();
        self.notice(t!("sender-pictures-cleared"), false, cx);
    }

    /// Settings → Privacy: turns a source of senders' pictures on or off.
    pub(super) fn set_sender_source(&mut self, source: Source, on: bool, cx: &mut Context<Self>) {
        if let Err(e) = self.backend.set_sender_picture_on(source, on) {
            self.notice(format!("{e:#}"), true, cx);
            return;
        }
        if on {
            self.senders.on.insert(source);
        } else {
            self.senders.on.remove(&source);
        }
        self.ask_senders_again();
        if source == Source::Directory && on {
            self.find_directory_permissions(cx);
        }
    }

    /// Settings → Privacy: chooses how website icons are fetched. Choosing
    /// an icon service shows its field, filled with the one given before.
    pub(super) fn choose_icon_route(
        &mut self,
        choice: RouteChoice,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.senders.service_error = None;
        let route = match choice {
            RouteChoice::DuckDuckGo => IconRoute::DuckDuckGo,
            RouteChoice::Direct => IconRoute::Direct,
            RouteChoice::Service => {
                let saved = self.backend.icon_service();
                MailApp::set(&self.senders.service, saved.clone(), w, cx);
                self.senders.service_open = true;
                if saved.is_empty() {
                    return;
                }
                IconRoute::Service(saved)
            }
        };
        if choice != RouteChoice::Service {
            self.senders.service_open = false;
        }
        self.apply_icon_route(route, cx);
    }

    /// Settings → Privacy: uses the icon service typed.
    pub(super) fn save_icon_service(&mut self, cx: &mut Context<Self>) {
        let typed = self.senders.service.text(cx).trim().to_owned();
        self.apply_icon_route(IconRoute::Service(typed), cx);
    }

    fn apply_icon_route(&mut self, route: IconRoute, cx: &mut Context<Self>) {
        match self.backend.set_icon_route(&route) {
            Ok(()) => {
                self.senders.service_error = None;
                self.senders.route = route;
                self.ask_senders_again();
            }
            Err(e) => self.senders.service_error = Some(format!("{e:#}")),
        }
        cx.notify();
    }

    /// Which accounts' organizations' pictures need permission, for
    /// Settings → Privacy.
    pub(super) fn find_directory_permissions(&mut self, cx: &mut Context<Self>) {
        if cfg!(test) || !self.senders.on.contains(&Source::Directory) {
            self.senders.to_allow.clear();
            return;
        }
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let to_allow = cx
                .background_executor()
                .spawn(async move { backend.directory_pictures_to_allow() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.senders.to_allow = to_allow;
                cx.notify();
            });
        })
        .detach();
    }

    /// Asks, in the browser, for account `id`'s organization's pictures.
    pub(super) fn allow_directory_pictures(&mut self, id: String, cx: &mut Context<Self>) {
        self.task(
            cx,
            move |b| {
                b.allow_directory_pictures(&id, Arc::new(std::sync::atomic::AtomicBool::new(false)))
            },
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
                this.ask_senders_again();
                this.find_directory_permissions(cx);
            },
        );
    }

    /// Settings → Privacy → Senders: where senders' pictures come from.
    pub(super) fn sender_picture_rows(&self, mut rows: Rows, cx: &Context<Self>) -> Rows {
        let on = |s: Source| self.senders.on.contains(&s);
        let switch = |source: Source, title: String, caption: String, id: &str| {
            self.switch_setting(
                &title,
                &caption,
                id.into(),
                on(source),
                Action::SetSenderPictures(source, !on(source)),
                cx,
            )
        };
        rows = rows.row(switch(
            Source::Contact,
            t!("sender-pictures-contacts").into(),
            t!("sender-pictures-contacts-caption").into(),
            "sender-pictures-contacts",
        ));
        rows = rows.row(switch(
            Source::Directory,
            t!("sender-pictures-directory").into(),
            t!("sender-pictures-directory-caption").into(),
            "sender-pictures-directory",
        ));
        for (i, (id, email)) in self.senders.to_allow.iter().enumerate() {
            if !on(Source::Directory) {
                break;
            }
            rows = rows.row(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(self.colors().ts(12.))
                            .text_color(rgb(self.colors().muted))
                            .child(t!(
                                "sender-pictures-needs-permission",
                                account = email.clone()
                            )),
                    )
                    .child(self.button(
                        SharedString::from(format!("sender-pictures-allow-{i}")),
                        t!("sender-pictures-allow"),
                        "",
                        Action::AllowDirectoryPictures(id.clone()),
                        false,
                        cx,
                    )),
            );
        }
        rows = rows.row(switch(
            Source::Gravatar,
            t!("sender-pictures-gravatar").into(),
            t!("sender-pictures-gravatar-caption").into(),
            "sender-pictures-gravatar",
        ));
        rows = rows.row(switch(
            Source::Libravatar,
            t!("sender-pictures-libravatar").into(),
            t!("sender-pictures-libravatar-caption").into(),
            "sender-pictures-libravatar",
        ));
        let icons_title: String = t!("sender-pictures-icons").into();
        rows = rows.row(switch(
            Source::Icon,
            icons_title.clone(),
            t!("sender-pictures-icons-caption").into(),
            "sender-pictures-icons",
        ));
        let rows = self.shown_with(rows, on(Source::Icon), &icons_title, |rows| {
            self.icon_route_rows(rows, cx)
        });
        rows.row(self.setting_row(
            t!("sender-pictures-kept"),
            t!("sender-pictures-kept-caption"),
            self.button(
                "sender-pictures-clear",
                t!("sender-pictures-clear"),
                "",
                Action::ClearSenderPictures,
                false,
                cx,
            ),
        ))
    }

    /// How website icons are fetched: DuckDuckGo's service, one's own, or
    /// each website.
    fn icon_route_rows(&self, rows: Rows, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let s = &self.senders;
        let chosen = match s.route {
            _ if s.service_open => RouteChoice::Service,
            IconRoute::DuckDuckGo => RouteChoice::DuckDuckGo,
            IconRoute::Service(_) => RouteChoice::Service,
            IconRoute::Direct => RouteChoice::Direct,
        };
        let choices = [
            (
                RouteChoice::DuckDuckGo,
                t!("sender-pictures-through-duckduckgo"),
            ),
            (RouteChoice::Service, t!("sender-pictures-through-service")),
            (RouteChoice::Direct, t!("sender-pictures-through-website")),
        ]
        .into_iter()
        .map(|(choice, label)| {
            (
                label.to_string(),
                Action::SetIconRoute(choice),
                choice == chosen,
            )
        })
        .collect();
        let caption = match chosen {
            RouteChoice::DuckDuckGo => t!("sender-pictures-through-duckduckgo-caption"),
            RouteChoice::Service => t!("sender-pictures-through-service-caption"),
            RouteChoice::Direct => t!("sender-pictures-through-website-caption"),
        };
        let rows = rows.row(self.setting(
            t!("sender-pictures-icons-through"),
            caption,
            self.segmented("sender-icons-route", choices, cx),
        ));
        if chosen != RouteChoice::Service {
            return rows;
        }
        let saved = match &s.route {
            IconRoute::Service(template) if !s.service_open || !template.is_empty() => {
                Some(template.clone())
            }
            _ => None,
        };
        rows.row(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("sender-icons-service")
                                .debug_selector(|| "sender-icons-service".into())
                                .flex_1()
                                .min_w_0()
                                .max_w(px(420.))
                                .child(field(Input::new(s.service.shown(cx)), c, false)),
                        )
                        .child(self.button(
                            "sender-icons-service-save",
                            t!("sender-pictures-service-save"),
                            "",
                            Action::SaveIconService,
                            true,
                            cx,
                        )),
                )
                .children(s.service_error.clone().map(|e| {
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(e)
                }))
                .children(saved.filter(|_| s.service_error.is_none()).map(|t| {
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("sender-pictures-service-in-use", service = t))
                })),
        )
    }
}

/// A message's sender: `mark`, else initials. A verified logo and a
/// website icon say which they are to screen readers.
pub(super) fn sender_picture(
    initials: &str,
    mark: Option<Mark>,
    size: f32,
    index: usize,
    c: Colors,
) -> AnyElement {
    let picture =
        |path: &std::path::PathBuf, fit: ObjectFit| img(path.clone()).size_full().object_fit(fit);
    let labelled = |path: &std::path::PathBuf, label: String| {
        div()
            .id(SharedString::from(format!(
                "sender-picture-{}",
                path.file_name().unwrap_or_default().to_string_lossy()
            )))
            .role(Role::Image)
            .aria_label(label)
    };
    match mark {
        Some(Mark::Brand(path)) => {
            let badge = (size * 0.4).max(12.);
            labelled(path, t!("sender-pictures-verified-logo").into())
                .relative()
                .size(px(size))
                .flex_shrink_0()
                .child(
                    div()
                        .size_full()
                        .rounded_full()
                        .overflow_hidden()
                        .bg(rgb(0xffffff))
                        .child(picture(path, ObjectFit::Contain)),
                )
                .child(
                    div()
                        .absolute()
                        .right(px(-2.))
                        .bottom(px(-2.))
                        .size(px(badge))
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(c.bg))
                        .bg(rgb(c.accent))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_el("check", badge * 0.6, c.on_accent)),
                )
                .into_any_element()
        }
        Some(Mark::Photo(path)) => div()
            .size(px(size))
            .flex_shrink_0()
            .rounded_full()
            .overflow_hidden()
            .bg(rgb(c.soft))
            .child(picture(path, ObjectFit::Cover))
            .into_any_element(),
        // Kept filled and rounded (`manage::sender_pictures`).
        Some(Mark::Icon(path)) => labelled(path, t!("sender-pictures-website-icon").into())
            .size(px(size))
            .flex_shrink_0()
            .child(
                img(path.clone())
                    .size(px(size))
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(size * crate::manage::sender_pictures::ICON_CORNER)),
            )
            .into_any_element(),
        None => avatar(initials, size, index, c).into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn forged_or_spam_mail_shows_no_picture() {
        let mut m = Mail {
            from: "Shop <news@shop.com>".to_owned().into(),
            ..Mail::default()
        };
        assert!(pictured(&m), "the server didn't say");
        m.set_sender_auth(Some(true));
        assert!(pictured(&m));
        m.set_sender_auth(Some(false));
        assert!(!pictured(&m), "forged");
        m.set_sender_auth(Some(true));
        m.folder = Folder::Junk;
        assert!(!pictured(&m), "in spam");
    }
}
