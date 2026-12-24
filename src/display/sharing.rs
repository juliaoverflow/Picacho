//! Sharing calendars, address books and task lists with other people on
//! their server (WebDAV access control, RFC 3744, on CalDAV and CardDAV
//! servers; a calendar's, address book's or task list's `shareWith`, RFC
//! 9670 §3, on JMAP servers; and Google's, Microsoft 365's and Exchange's own sharing,
//! `manage/pim_sharing.rs`), and the working hours the calendar server
//! counts in free-busy answers (RFC 7953). Both live in Settings: a
//! calendar's or address book's Share opens who it's shared with under
//! it, to change their access, stop sharing, or find someone new among
//! the server's principals (a JMAP server's directory of people, RFC 9670
//! §2), or by their address and the people the service knows.
use super::*;
use crate::sync::caldav::Share;
use crate::sync::dav::{Access, FoundPrincipal};

/// What's being shared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShareKind {
    Calendar,
    AddressBook,
    /// A JMAP task list (its `shareWith`).
    TaskList,
}

impl ShareKind {
    /// The access it can be given where it's shared: free-busy is a
    /// calendar's (where its service has it), and some services share
    /// address books only to read and write.
    fn choices(self, backend: &crate::manage::backend::Backend, href: &str) -> Vec<Access> {
        match self {
            Self::Calendar => backend.calendar_access(href),
            Self::AddressBook => backend.address_book_access(),
            Self::TaskList => vec![Access::Read, Access::ReadWrite],
        }
    }
}

/// The calendar or address book whose sharing is open.
#[derive(Clone, Debug)]
pub(super) struct Sharing {
    pub kind: ShareKind,
    pub href: String,
    pub name: String,
    /// Who it's shared with; `None` while being read.
    pub shares: Option<Vec<Share>>,
    /// People found by the last search.
    pub found: Vec<FoundPrincipal>,
    /// The access those shared with next are given.
    pub access: Access,
    /// The access it may be given (`ShareKind::choices`).
    pub choices: Vec<Access>,
    pub busy: bool,
    pub error: Option<String>,
}

pub(super) fn access_label(a: Access) -> &'static str {
    match a {
        Access::FreeBusy => t!("sharing-free-busy"),
        Access::Read => t!("sharing-read"),
        Access::ReadWrite => t!("sharing-read-and-write"),
        Access::Share => t!("sharing-read-write-and-share"),
    }
}

/// Room for each choice of access to be told from the next: "Read & write"
/// cut short reads as "Read".
fn access_width(choices: usize) -> Pixels {
    px(98. * choices as f32)
}

/// A time of day as written ("9", "9:30", "17:00", "5pm", "5:30 PM"), as
/// minutes after midnight.
pub(super) fn read_clock(text: &str) -> Option<u32> {
    let t = text.trim().to_ascii_lowercase();
    let (t, half) = if let Some(t) = t.strip_suffix("am") {
        (t.trim(), Some(false))
    } else if let Some(t) = t.strip_suffix("pm") {
        (t.trim(), Some(true))
    } else {
        (t.as_str(), None)
    };
    let (h, m) = match t.split_once([':', '.']) {
        Some((h, m)) if m.len() == 2 => (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?),
        Some(_) => return None,
        None => (t.parse::<u32>().ok()?, 0),
    };
    let h = match half {
        Some(_) if !(1..=12).contains(&h) => return None,
        Some(pm) => h % 12 + if pm { 12 } else { 0 },
        None => h,
    };
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// Minutes after midnight as a time of day.
pub(super) fn write_clock(minutes: u32) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

impl MailApp {
    /// Settings → Calendar: the working hours, for CalDAV servers.
    pub(super) fn working_hours_setting(&self, cx: &Context<Self>) -> Option<Div> {
        if !self.backend.keeps_working_hours() {
            return None;
        }
        let c = self.colors();
        let busy = self.calendar_busy;
        let kept = self.backend.working_hours();
        let days = self.working_days.unwrap_or_else(|| {
            let mut days = [false; 7];
            if let Some((kept, ..)) = &kept {
                for (i, d) in crate::manage::backend::calendar::WEEKDAYS
                    .iter()
                    .enumerate()
                {
                    days[i] = kept.iter().any(|k| k == d);
                }
            }
            days
        });
        let caption = match &kept {
            Some((list, from, until)) => t!(
                "sharing-working-hours-now",
                days = list
                    .iter()
                    .filter_map(|d| crate::manage::backend::calendar::WEEKDAYS
                        .iter()
                        .position(|w| w == d))
                    .map(|i| t!("dates-weekday-short", day = i + 1))
                    .collect::<Vec<_>>()
                    .join(", "),
                from = write_clock(*from),
                until = write_clock(*until)
            ),
            None => t!("sharing-no-working-hours").to_owned(),
        };
        let clock = |id: &'static str, input: &Entity<InputState>| {
            div()
                .id(id)
                .w(px(96.))
                .child(field(Input::new(input), c, busy))
        };
        Some(
            self.setting(
                t!("sharing-working-hours"),
                &caption,
                div()
                    .id("working-hours")
                    .flex()
                    .flex_col()
                    .gap_2()
                    .max_w(px(560.))
                    .child(
                        self.segmented(
                            "working-days",
                            (0..7)
                                .map(|i| {
                                    (
                                        t!("dates-weekday-short", day = i + 1),
                                        Action::WorkingDay(i),
                                        days[i],
                                    )
                                })
                                .collect(),
                            cx,
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(c.ts(12.))
                                    .text_color(rgb(c.muted))
                                    .child(t!("sharing-from")),
                            )
                            .child(clock("working-from", self.working_from.shown(cx)))
                            .child(
                                div()
                                    .text_size(c.ts(12.))
                                    .text_color(rgb(c.muted))
                                    .child(t!("sharing-until")),
                            )
                            .child(clock("working-until", self.working_until.shown(cx)))
                            .child(self.button(
                                "working-hours-save",
                                t!("sharing-save"),
                                "check",
                                Action::SaveWorkingHours,
                                true,
                                cx,
                            ))
                            .child(self.button(
                                "working-hours-refresh",
                                t!("sharing-read-from-server"),
                                "refresh",
                                Action::RefreshWorkingHours,
                                false,
                                cx,
                            ))
                            .when(kept.is_some(), |d| {
                                d.child(self.button(
                                    "working-hours-clear",
                                    t!("sharing-remove"),
                                    "close",
                                    Action::ClearWorkingHours,
                                    false,
                                    cx,
                                ))
                            }),
                    ),
            ),
        )
    }

    /// Who the calendar or address book `href` is shared with, under its
    /// row, when its Share is open.
    pub(super) fn sharing_panel(
        &self,
        kind: ShareKind,
        href: &str,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let s = self
            .sharing
            .as_ref()
            .filter(|s| s.kind == kind && s.href == href)?;
        let c = self.colors();
        let who = |name: &str, addresses: &[String], principal: &str| {
            let first = if !name.is_empty() {
                name.to_owned()
            } else if let Some(a) = addresses.first() {
                a.clone()
            } else {
                principal.to_owned()
            };
            let second = if name.is_empty() {
                String::new()
            } else {
                addresses.join(", ")
            };
            div()
                .flex_1()
                .min_w(px(150.))
                .flex()
                .flex_col()
                .child(div().text_size(c.ts(13.)).truncate().child(first))
                .when(!second.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(second),
                    )
                })
        };
        let muted = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        // Zero-access accounts: the key it would be shared to, to compare.
        let key = crate::manage::backend::offered_fingerprint;
        let mut panel = div()
            .id("sharing-panel")
            .role(Role::Group)
            .aria_label(t!("sharing-shared-with", name = s.name.clone()))
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.bg))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(t!("sharing-shared-with", name = s.name.clone())),
                    )
                    .child(self.button(
                        "sharing-close",
                        t!("sharing-done"),
                        "close",
                        Action::CloseSharing,
                        false,
                        cx,
                    )),
            );
        match &s.shares {
            None if s.busy => panel = panel.child(muted(t!("sharing-reading"))),
            None => {}
            Some(list) if list.is_empty() => {
                panel = panel.child(muted(t!("sharing-not-shared-with-anyone")))
            }
            Some(list) => {
                for (i, share) in list.iter().enumerate() {
                    panel = panel.child(
                        div()
                            .id(SharedString::from(format!("share-{i}")))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(who(&share.name, &share.addresses, &share.principal))
                            .child(
                                self.segmented(
                                    &format!("share-access-{i}"),
                                    s.choices
                                        .iter()
                                        .map(|a| {
                                            (
                                                access_label(*a).to_owned(),
                                                Action::ShareWith(
                                                    share.principal.clone(),
                                                    Some(*a),
                                                ),
                                                share.access == *a,
                                            )
                                        })
                                        .collect(),
                                    cx,
                                )
                                .w(access_width(s.choices.len()))
                                .max_w_full(),
                            )
                            .child(
                                self.button(
                                    SharedString::from(format!("share-stop-{i}")),
                                    t!("sharing-stop-sharing"),
                                    "close",
                                    Action::ShareWith(share.principal.clone(), None),
                                    false,
                                    cx,
                                )
                                .text_color(rgb(c.danger)),
                            )
                            .children(key(&share.principal).map(|fingerprint| {
                                muted(&t!(
                                    "zero-access-their-key-changed",
                                    fingerprint = fingerprint
                                ))
                                .id(SharedString::from(format!("share-key-changed-{i}")))
                                .debug_selector(move || format!("share-key-changed-{i}"))
                                .w_full()
                                .text_color(rgb(c.danger))
                            })),
                    );
                }
            }
        }
        panel = panel
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("share-search")
                            .w(px(220.))
                            .max_w_full()
                            .child(field(Input::new(self.share_search.shown(cx)), c, s.busy)),
                    )
                    .child(self.button(
                        "share-find",
                        t!("sharing-find"),
                        "search",
                        Action::FindSharePeople,
                        false,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(muted(t!("sharing-new-people-may")))
                    .child(
                        self.segmented(
                            "share-new-access",
                            s.choices
                                .iter()
                                .map(|a| {
                                    (
                                        access_label(*a).to_owned(),
                                        Action::ShareAccess(*a),
                                        s.access == *a,
                                    )
                                })
                                .collect(),
                            cx,
                        )
                        .w(access_width(s.choices.len()))
                        .max_w_full(),
                    ),
            );
        for (i, person) in s.found.iter().enumerate() {
            let shared = s
                .shares
                .iter()
                .flatten()
                .any(|x| x.principal == person.href || x.addresses == person.addresses);
            panel = panel.child(
                div()
                    .id(SharedString::from(format!("share-found-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(who(&person.name, &person.addresses, &person.href))
                    .child(if shared {
                        muted(t!("sharing-already-shared")).into_any_element()
                    } else {
                        self.button(
                            SharedString::from(format!("share-add-{i}")),
                            t!("sharing-share"),
                            "plus",
                            Action::ShareWith(person.href.clone(), Some(s.access)),
                            true,
                            cx,
                        )
                        .into_any_element()
                    })
                    .children(key(&person.href).map(|fingerprint| {
                        muted(&t!("zero-access-their-key", fingerprint = fingerprint))
                            .id(SharedString::from(format!("share-key-{i}")))
                            .debug_selector(move || format!("share-key-{i}"))
                            .w_full()
                    })),
            );
        }
        if let Some(e) = &s.error {
            panel = panel.child(
                div()
                    .id("sharing-error")
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e.clone()),
            );
        }
        Some(panel.when(s.busy, |d| d.opacity(0.7)).into_any_element())
    }

    /// Handles the sharing and working hours actions.
    pub(super) fn sharing_action(
        &mut self,
        action: Action,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            Action::OpenSharing(kind, href, name) => {
                if self
                    .sharing
                    .as_ref()
                    .is_some_and(|s| s.kind == kind && s.href == href)
                {
                    // Share again closes it.
                    self.sharing = None;
                } else {
                    let choices = kind.choices(&self.backend, &href);
                    let access = if choices.contains(&Access::Read) {
                        Access::Read
                    } else {
                        choices.first().copied().unwrap_or(Access::Read)
                    };
                    self.sharing = Some(Sharing {
                        kind,
                        href,
                        name,
                        shares: None,
                        found: Vec::new(),
                        access,
                        choices,
                        busy: false,
                        error: None,
                    });
                    self.sharing_job(cx, None);
                }
            }
            Action::CloseSharing => self.sharing = None,
            Action::ShareAccess(a) => {
                if let Some(s) = self.sharing.as_mut().filter(|s| s.choices.contains(&a)) {
                    s.access = a;
                }
            }
            Action::ShareWith(principal, access) => {
                self.sharing_job(cx, Some((principal, access)));
            }
            Action::FindSharePeople => {
                let Some(s) = &mut self.sharing else {
                    return;
                };
                if s.busy {
                    return;
                }
                let text = self.share_search.read(cx).value().trim().to_owned();
                s.busy = true;
                s.error = None;
                let (kind, href) = (s.kind, s.href.clone());
                let calendar = href.clone();
                self.task(
                    cx,
                    move |b| match kind {
                        ShareKind::Calendar => b.find_calendar_people(&calendar, &text),
                        ShareKind::AddressBook => b.find_contacts_people(&text),
                        ShareKind::TaskList => b.find_task_list_people(&calendar, &text),
                    },
                    move |this, result, cx| {
                        let Some(s) = this.sharing.as_mut().filter(|s| s.href == href) else {
                            return;
                        };
                        s.busy = false;
                        match result {
                            Ok(found) => {
                                if found.is_empty() {
                                    s.error = Some(t!("sharing-no-one-found").into());
                                }
                                s.found = found;
                            }
                            Err(e) => s.error = Some(format!("{e:#}")),
                        }
                        cx.notify();
                    },
                );
            }
            Action::WorkingDay(i) => {
                let mut days = self.working_days.unwrap_or_else(|| {
                    let kept = self.backend.working_hours();
                    std::array::from_fn(|i| {
                        kept.as_ref().is_some_and(|(k, ..)| {
                            k.iter()
                                .any(|d| d == crate::manage::backend::calendar::WEEKDAYS[i])
                        })
                    })
                });
                if let Some(d) = days.get_mut(i) {
                    *d = !*d;
                }
                self.working_days = Some(days);
            }
            Action::SaveWorkingHours => {
                let kept = self.backend.working_hours();
                let days: Vec<&'static str> = crate::manage::backend::calendar::WEEKDAYS
                    .iter()
                    .enumerate()
                    .filter(|(i, d)| match self.working_days {
                        Some(days) => days[*i],
                        None => kept
                            .as_ref()
                            .is_some_and(|(k, ..)| k.iter().any(|x| x == *d)),
                    })
                    .map(|(_, d)| *d)
                    .collect();
                // An empty field keeps what's kept, else a usual day.
                let clock = |input: &LazyInput, kept: Option<u32>, usual: u32| {
                    let text = input.text(cx).trim().to_owned();
                    if text.is_empty() {
                        Some(kept.unwrap_or(usual))
                    } else {
                        read_clock(&text)
                    }
                };
                let from = clock(&self.working_from, kept.as_ref().map(|k| k.1), 9 * 60);
                let until = clock(&self.working_until, kept.as_ref().map(|k| k.2), 17 * 60);
                let (Some(from), Some(until)) = (from, until) else {
                    self.calendar_error = Some(t!("sharing-write-times-as").into());
                    cx.notify();
                    return;
                };
                if until <= from {
                    self.calendar_error = Some(t!("sharing-until-after-from").into());
                    cx.notify();
                    return;
                }
                if days.is_empty() {
                    self.calendar_error = Some(t!("sharing-choose-a-day").into());
                    cx.notify();
                    return;
                }
                for input in [&self.working_from, &self.working_until] {
                    input.update(w, cx, |i, w, cx| i.set_text("", w, cx));
                }
                self.working_days = None;
                self.calendar_run(cx, move |b| {
                    b.set_working_hours(&days, from, until)?;
                    Ok(t!("sharing-working-hours-saved").into())
                });
            }
            Action::ClearWorkingHours => {
                self.working_days = None;
                self.calendar_run(cx, move |b| {
                    b.set_working_hours(&[], 0, 0)?;
                    Ok(t!("sharing-working-hours-removed").into())
                });
            }
            Action::RefreshWorkingHours => {
                self.working_days = None;
                self.calendar_run(cx, move |b| {
                    let list = b.refresh_working_hours()?;
                    Ok(if list.is_empty() {
                        t!("sharing-the-server-keeps-no-working-hours").into()
                    } else {
                        t!("sharing-read-the-working-hours").into()
                    })
                });
            }
            _ => {}
        }
        cx.notify();
    }

    /// Reads who the open calendar or address book is shared with, after
    /// sharing it with someone (`change`: their principal and access, none
    /// to stop) if asked.
    fn sharing_job(&mut self, cx: &mut Context<Self>, change: Option<(String, Option<Access>)>) {
        let Some(s) = &mut self.sharing else {
            return;
        };
        if s.busy {
            return;
        }
        s.busy = true;
        s.error = None;
        let (kind, href) = (s.kind, s.href.clone());
        let changing = change.is_some();
        let job_href = href.clone();
        self.task(
            cx,
            move |b| {
                let href = job_href;
                if let Some((principal, access)) = change {
                    match kind {
                        ShareKind::Calendar => b.share_calendar(&href, &principal, access)?,
                        ShareKind::AddressBook => {
                            b.share_address_book(&href, &principal, access)?
                        }
                        ShareKind::TaskList => b.share_task_list(&href, &principal, access)?,
                    }
                }
                match kind {
                    ShareKind::Calendar => b.calendar_shares(&href),
                    ShareKind::AddressBook => b.address_book_shares(&href),
                    ShareKind::TaskList => b.task_list_shares(&href),
                }
            },
            move |this, result, cx| {
                let Some(s) = this
                    .sharing
                    .as_mut()
                    .filter(|s| s.kind == kind && s.href == href)
                else {
                    return;
                };
                s.busy = false;
                match result {
                    Ok(list) => {
                        s.shares = Some(list);
                        if changing {
                            this.notice(t!("sharing-sharing-changed"), false, cx);
                        }
                    }
                    Err(e) => s.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, open, store};
    use super::*;
    use crate::sync::caldav::{Calendar, Server};
    use std::prelude::v1::test;

    #[gpui::test]
    fn calendars_show_their_sharing_and_working_hours(cx: &mut gpui::TestAppContext) {
        let store = store();
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "ana@example.org".into();
        store.save_account(&a).unwrap();
        // A CalDAV server out of reach: nothing is read.
        let href = "http://127.0.0.1:9/cal/home/".to_owned();
        for (key, value) in [
            (
                "calendar_server",
                serde_json::to_string(&Server {
                    url: "http://127.0.0.1:9".into(),
                    user: "ana".into(),
                    ..Default::default()
                })
                .unwrap(),
            ),
            (
                "calendars",
                serde_json::to_string(&[Calendar {
                    href: href.clone(),
                    name: "Home".into(),
                    writable: true,
                    ..Default::default()
                }])
                .unwrap(),
            ),
        ] {
            store.set_preference(key, &value).unwrap();
        }
        let (view, cx) = open(store, cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Calendar), cx);
        frame(cx);
        assert!(cx.debug_bounds("calendar-sync").is_some(), "calendar page");
        assert!(view.read_with(cx, |this, _| this.backend.keeps_working_hours()));
        assert!(cx.debug_bounds("working-hours-save").is_some(), "save");
        assert!(cx.debug_bounds("working-days-0").is_some());
        assert!(cx.debug_bounds("working-hours-save").is_some());
        // Nothing kept yet: nothing to remove.
        assert!(cx.debug_bounds("working-hours-clear").is_none());
        let share: &'static str = format!("calendar-share-{href}").leak();
        assert!(cx.debug_bounds(share).is_some());
        // Days are chosen here until saved; a day that ends before it
        // starts isn't saved.
        act(&view, Action::WorkingDay(0), cx);
        act(&view, Action::WorkingDay(2), cx);
        act(&view, Action::WorkingDay(2), cx);
        view.update_in(cx, |this, w, cx| {
            assert_eq!(
                this.working_days,
                Some([true, false, false, false, false, false, false])
            );
            this.working_from
                .update(w, cx, |i, w, cx| i.set_text("17:00", w, cx));
            this.working_until
                .update(w, cx, |i, w, cx| i.set_text("9am", w, cx));
        });
        act(&view, Action::SaveWorkingHours, cx);
        view.read_with(cx, |this, _| {
            assert_eq!(
                this.calendar_error.as_deref(),
                Some(t!("sharing-until-after-from"))
            );
            assert!(this.working_days.is_some(), "kept until saved");
        });
        // Who it's shared with, under it: their access, and those found.
        view.update(cx, |this, cx| {
            this.sharing = Some(Sharing {
                kind: ShareKind::Calendar,
                href: href.clone(),
                name: "Home".into(),
                shares: Some(vec![Share {
                    principal: "/p/bo/".into(),
                    name: "Bo".into(),
                    addresses: vec!["bo@example.se".into()],
                    access: Access::Read,
                }]),
                found: vec![
                    FoundPrincipal {
                        href: "/p/bo/".into(),
                        name: "Bo".into(),
                        addresses: vec![],
                    },
                    FoundPrincipal {
                        href: "/p/cy/".into(),
                        name: String::new(),
                        addresses: vec!["cy@example.net".into()],
                    },
                ],
                access: Access::FreeBusy,
                choices: vec![Access::FreeBusy, Access::Read, Access::ReadWrite],
                busy: false,
                error: None,
            });
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("sharing-close").is_some());
        assert!(
            cx.debug_bounds("share-access-0-2").is_some(),
            "read & write"
        );
        assert!(cx.debug_bounds("share-stop-0").is_some());
        // Bo has it already; Cy can be added.
        assert!(cx.debug_bounds("share-add-0").is_none());
        assert!(cx.debug_bounds("share-add-1").is_some());
        act(&view, Action::ShareAccess(Access::ReadWrite), cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.sharing.as_ref().unwrap().access, Access::ReadWrite)
        });
        act(&view, Action::CloseSharing, cx);
        frame(cx);
        assert!(cx.debug_bounds("sharing-close").is_none());
    }

    #[gpui::test]
    fn jmap_calendars_and_address_books_are_shared_too(cx: &mut gpui::TestAppContext) {
        let store = store();
        let mut a = Account::new(crate::manage::model::Provider::Jmap);
        a.email = "ana@example.org".into();
        a.incoming_host = "127.0.0.1".into();
        a.incoming_port = 9;
        store.save_account(&a).unwrap();
        // A JMAP account's calendars and address books, its server out of
        // reach: whether it has a directory isn't known yet, so Share is
        // offered (and says so if it hasn't).
        for (key, value) in [
            (
                "calendar_server",
                serde_json::to_string(&Server {
                    url: "127.0.0.1".into(),
                    user: a.email.clone(),
                    jmap_account: a.id.clone(),
                    ..Default::default()
                })
                .unwrap(),
            ),
            (
                "calendars",
                serde_json::to_string(&[Calendar {
                    href: "jmap:c1".into(),
                    name: "Personal".into(),
                    writable: true,
                    ..Default::default()
                }])
                .unwrap(),
            ),
            (
                "contacts_server",
                serde_json::to_string(&crate::sync::carddav::Server {
                    url: "127.0.0.1".into(),
                    user: a.email.clone(),
                    jmap_account: a.id.clone(),
                    ..Default::default()
                })
                .unwrap(),
            ),
        ] {
            store.set_preference(key, &value).unwrap();
        }
        let (view, cx) = open(store, cx);
        view.read_with(cx, |this, _| {
            assert!(this.backend.shares_calendar("jmap:c1"));
            assert!(this.backend.shares_address_books());
            // Its working hours aren't kept on a JMAP server.
            assert!(!this.backend.keeps_working_hours());
            // Its directory can be searched for people.
            assert!(this.backend.searches_server_contacts());
        });
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Calendar), cx);
        frame(cx);
        assert!(cx.debug_bounds("calendar-share-jmap:c1").is_some());
        act(&view, Action::SettingsPage(Page::Contacts), cx);
        view.update(cx, |this, cx| {
            this.address_books = Some(vec![("jmap:b1".into(), "Contacts".into(), true)]);
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("address-book-share-jmap:b1").is_some());
        // Its sharing, as read: people by their directory names.
        view.update(cx, |this, cx| {
            this.sharing = Some(Sharing {
                kind: ShareKind::AddressBook,
                href: "jmap:b1".into(),
                name: "Contacts".into(),
                shares: Some(vec![Share {
                    principal: "P2".into(),
                    name: "Cy Twombly".into(),
                    addresses: vec!["cy@example.net".into()],
                    access: Access::ReadWrite,
                }]),
                found: Vec::new(),
                access: Access::Read,
                choices: vec![Access::Read, Access::ReadWrite],
                busy: false,
                error: None,
            });
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("share-stop-0").is_some());
        // An address book is read, or read and written: two choices.
        assert!(cx.debug_bounds("share-access-0-1").is_some());
        assert!(cx.debug_bounds("share-access-0-2").is_none());
    }

    #[gpui::test]
    fn google_and_microsoft_365_share_what_they_can(cx: &mut gpui::TestAppContext) {
        let store = store();
        let mut a = Account::new(crate::manage::model::Provider::Gmail);
        a.email = "ana@example.org".into();
        a.oauth = true;
        // Out of reach: nothing is read.
        a.incoming_host = "127.0.0.1".into();
        a.incoming_port = 9;
        store.save_account(&a).unwrap();
        let mut ms = Account::new(crate::manage::model::Provider::Outlook);
        ms.email = "qa@corp.example".into();
        ms.api = true;
        store.save_account(&ms).unwrap();
        for (key, value) in [
            (
                "calendar_server".to_owned(),
                serde_json::to_string(&Server {
                    url: crate::sync::google::CALENDAR_BASE.into(),
                    user: a.email.clone(),
                    google_account: a.id.clone(),
                    ..Default::default()
                })
                .unwrap(),
            ),
            (
                "calendars".to_owned(),
                serde_json::to_string(&[
                    Calendar {
                        href: "google:ana@example.org".into(),
                        name: "Ana".into(),
                        writable: true,
                        ..Default::default()
                    },
                    Calendar {
                        href: "google:team".into(),
                        name: "Team".into(),
                        writable: true,
                        no_sharing: true,
                        ..Default::default()
                    },
                ])
                .unwrap(),
            ),
            (
                "contacts_server".to_owned(),
                serde_json::to_string(&crate::sync::carddav::Server {
                    url: crate::sync::google::PEOPLE_BASE.into(),
                    user: a.email.clone(),
                    google_account: a.id.clone(),
                    book: "google:contacts".into(),
                    ..Default::default()
                })
                .unwrap(),
            ),
            // Allowed before: Google isn't asked again in the browser.
            (
                format!("google_granted:{}", a.id),
                serde_json::to_string(&[crate::sync::oauth::GOOGLE_CONTACT_DELEGATION]).unwrap(),
            ),
        ] {
            store.set_preference(&key, &value).unwrap();
        }
        let (view, cx) = open(store.clone(), cx);
        view.read_with(cx, |this, _| {
            assert!(this.backend.shares_calendar("google:ana@example.org"));
            assert!(
                !this.backend.shares_calendar("google:team"),
                "someone else's"
            );
            assert!(this.backend.shares_address_books());
        });
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Calendar), cx);
        frame(cx);
        assert!(
            cx.debug_bounds("calendar-share-google:ana@example.org")
                .is_some()
        );
        assert!(cx.debug_bounds("calendar-share-google:team").is_none());
        act(&view, Action::SettingsPage(Page::Contacts), cx);
        view.update(cx, |this, cx| {
            this.address_books = Some(vec![("google:contacts".into(), "Contacts".into(), true)]);
            cx.notify();
        });
        frame(cx);
        assert!(
            cx.debug_bounds("address-book-share-google:contacts")
                .is_some()
        );
        // Google delegates contacts whole: read & write is the one choice.
        act(
            &view,
            Action::OpenSharing(
                ShareKind::AddressBook,
                "google:contacts".into(),
                "Contacts".into(),
            ),
            cx,
        );
        act(&view, Action::ShareAccess(Access::Read), cx);
        view.read_with(cx, |this, _| {
            let s = this.sharing.as_ref().unwrap();
            assert_eq!(s.choices, [Access::ReadWrite]);
            assert_eq!(s.access, Access::ReadWrite, "only what it may be given");
        });
        act(&view, Action::CloseSharing, cx);
        // Microsoft 365's address book isn't shared from here.
        store
            .set_preference(
                "contacts_server",
                &serde_json::to_string(&crate::sync::carddav::Server {
                    url: crate::sync::graph::BASE.into(),
                    user: ms.email.clone(),
                    graph_account: ms.id.clone(),
                    book: "graph:contacts".into(),
                    ..Default::default()
                })
                .unwrap(),
            )
            .unwrap();
        view.update(cx, |this, cx| {
            assert!(!this.backend.shares_address_books());
            this.address_books = Some(vec![("graph:contacts".into(), "Contacts".into(), true)]);
            cx.notify();
        });
        frame(cx);
        assert!(
            cx.debug_bounds("address-book-share-graph:contacts")
                .is_none()
        );
    }

    #[gpui::test]
    fn zero_access_sharing_shows_keys_and_whose_calendars_are(cx: &mut gpui::TestAppContext) {
        let store = store();
        let mut a = crate::sync::oauth::pinal_account("ana@sonoran.exchange", "Ana");
        a.zero_access = Some(crate::manage::model::ZeroAccess {
            version: 1,
            ..Default::default()
        });
        store.save_account(&a).unwrap();
        for (key, value) in [
            (
                "calendar_server".to_owned(),
                serde_json::to_string(&Server {
                    url: "http://127.0.0.1:9".into(),
                    user: a.email.clone(),
                    pinal_account: a.id.clone(),
                    ..Default::default()
                })
                .unwrap(),
            ),
            (
                "calendars".to_owned(),
                serde_json::to_string(&[
                    Calendar {
                        href: "za:c1".into(),
                        name: "Mine".into(),
                        writable: true,
                        ..Default::default()
                    },
                    // Bo's, to read only.
                    Calendar {
                        href: "za:c2".into(),
                        name: "Team".into(),
                        no_sharing: true,
                        joined: true,
                        shared_by: "bo@sonoran.exchange".into(),
                        ..Default::default()
                    },
                ])
                .unwrap(),
            ),
            (
                "contacts_server".to_owned(),
                serde_json::to_string(&crate::sync::carddav::Server {
                    url: "http://127.0.0.1:9".into(),
                    user: a.email.clone(),
                    pinal_account: a.id.clone(),
                    books: [(
                        "za:c4".to_owned(),
                        crate::sync::carddav::BookLimits {
                            name: "Suppliers".into(),
                            writable: true,
                            shared_by: "bo@sonoran.exchange".into(),
                            ..Default::default()
                        },
                    )]
                    .into(),
                    ..Default::default()
                })
                .unwrap(),
            ),
            (format!("za_fingerprint:{}", a.id), "0011 2233".to_owned()),
        ] {
            store.set_preference(&key, &value).unwrap();
        }
        let (view, cx) = open(store, cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Calendar), cx);
        frame(cx);
        assert!(cx.debug_bounds("calendar-pinal-busy-").is_some());
        assert!(cx.debug_bounds("calendar-share-za:c1").is_some());
        assert!(cx.debug_bounds("calendar-rename-za:c1").is_some());
        assert!(cx.debug_bounds("calendar-share-za:c2").is_none());
        assert!(cx.debug_bounds("calendar-rename-za:c2").is_none());
        assert!(cx.debug_bounds("calendar-delete-za:c2").is_some(), "left");
        // Someone new comes with their key, and someone whose key changed
        // with the new one; one shared with before is known by account.
        let key = format!("za:a9:1:{}", crate::sync::za::crypto::b64(&[7; 32]));
        let share = |principal: &str| Share {
            principal: principal.into(),
            name: String::new(),
            addresses: vec![format!("{principal}@sonoran.exchange")],
            access: Access::Read,
        };
        view.update(cx, |this, cx| {
            this.sharing = Some(Sharing {
                kind: ShareKind::Calendar,
                href: "za:c1".into(),
                name: "Mine".into(),
                shares: Some(vec![share("za:a8"), share(&key)]),
                found: vec![FoundPrincipal {
                    href: key.clone(),
                    name: String::new(),
                    addresses: vec!["cy@sonoran.exchange".into()],
                }],
                access: Access::Read,
                choices: vec![Access::Read, Access::ReadWrite],
                busy: false,
                error: None,
            });
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("share-key-0").is_some());
        assert!(cx.debug_bounds("share-key-changed-0").is_none());
        assert!(cx.debug_bounds("share-key-changed-1").is_some());
        act(&view, Action::SettingsPage(Page::Contacts), cx);
        view.update(cx, |this, cx| {
            this.address_books = Some(vec![("za:c4".into(), "Suppliers".into(), true)]);
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("address-book-leave-za:c4").is_some());
        assert!(cx.debug_bounds("address-book-share-za:c4").is_none());
        assert!(cx.debug_bounds("address-book-delete-za:c4").is_none());
    }

    #[test]
    fn times_of_day_read_as_written() {
        assert_eq!(read_clock("9"), Some(540));
        assert_eq!(read_clock(" 9:30 "), Some(570));
        assert_eq!(read_clock("17.00"), Some(1020));
        assert_eq!(read_clock("5pm"), Some(1020));
        assert_eq!(read_clock("12 AM"), Some(0));
        assert_eq!(read_clock("12:15 pm"), Some(735));
        assert_eq!(read_clock("24:00"), None);
        assert_eq!(read_clock("13pm"), None);
        assert_eq!(read_clock("9:5"), None);
        assert_eq!(read_clock("nine"), None);
        assert_eq!(write_clock(570), "9:30");
        assert_eq!(write_clock(1020), "17:00");
    }
}
