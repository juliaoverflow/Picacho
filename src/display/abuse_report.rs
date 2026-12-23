//! Report Abuse in the window: a dialog that first checks who sent the
//! message, then shows whom a report can go to and everything it would hold,
//! and sends it only once confirmed. Whom to report to, and the report, are
//! the backend's (`manage::abuse_reports`).
use super::super::*;
use crate::manage::backend::abuse_reports::{AbusePlan, Reason};

#[derive(Clone, Debug, PartialEq)]
pub(in crate::display::ui) enum AbuseAction {
    /// Opens the dialog for this message.
    Open(String),
    /// Reports to the recipient at this index.
    To(usize),
    /// Sends the whole message along, or its headers alone.
    Whole(bool),
    Send,
}

/// The Report Abuse dialog's state.
#[derive(Default)]
pub(in crate::display::ui) struct AbuseDialog {
    /// The message being reported.
    mail: Option<Mail>,
    /// What can be sent, once its sender was checked; or why nothing can.
    plan: Option<Result<Rc<AbusePlan>, String>>,
    to: usize,
    whole: bool,
    /// Messages reported since Picacho started: said before another report.
    reported: HashSet<String>,
}

impl MailApp {
    /// Report Abuse, in a message's menu: for mail others sent.
    pub(in crate::display::ui) fn abuse_report_entry(&self, m: &MailRow) -> Option<Entry> {
        let received = !matches!(m.folder, Folder::Drafts | Folder::Sent);
        (received && self.account_of(m).is_some()).then(|| {
            entry(
                t!("abuse-report-menu"),
                "shield",
                Action::AbuseReport(AbuseAction::Open(m.id.to_string())),
            )
        })
    }

    pub(in crate::display::ui) fn abuse_action(
        &mut self,
        action: AbuseAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            AbuseAction::Open(id) => self.open_abuse_report(&id, cx),
            AbuseAction::To(i) => self.abuse_report.to = i,
            AbuseAction::Whole(whole) => self.abuse_report.whole = whole,
            AbuseAction::Send => self.send_abuse_report(w, cx),
        }
        cx.notify();
    }

    fn open_abuse_report(&mut self, id: &str, cx: &mut Context<Self>) {
        let mail = self
            .messages
            .find(id)
            .map(|m| m.to_mail())
            .or_else(|| self.selected_mail().filter(|m| m.id == id));
        let Some((m, a)) = mail.and_then(|m| self.account_of(&m).map(|a| (m, a))) else {
            return;
        };
        self.status.clear();
        self.error = false;
        self.abuse_report.mail = Some(m.clone());
        self.abuse_report.plan = None;
        self.abuse_report.to = 0;
        self.abuse_report.whole = true;
        self.modal = Some(Modal::AbuseReport);
        self.anim += 1;
        let id = m.id.clone();
        self.task(
            cx,
            move |b| b.plan_abuse_report(&a, &m),
            move |this, result, cx| {
                // Another message's by now, or closed.
                if this.abuse_report.mail.as_ref().is_some_and(|m| m.id == id) {
                    this.abuse_report.plan =
                        Some(result.map(Rc::new).map_err(|e| format!("{e:#}")));
                    cx.notify();
                }
            },
        );
    }

    /// The dialog as it looks with `plan` (the development driver's).
    #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
    pub(in crate::display::ui) fn show_abuse_plan(&mut self, m: Mail, plan: AbusePlan) {
        self.abuse_report.mail = Some(m);
        self.abuse_report.plan = Some(Ok(Rc::new(plan)));
        self.abuse_report.to = 0;
        self.abuse_report.whole = true;
        self.modal = Some(Modal::AbuseReport);
    }

    /// Sends the report shown, the dialog closed.
    fn send_abuse_report(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.modal != Some(Modal::AbuseReport) {
            return;
        }
        let dialog = &self.abuse_report;
        let (Some(m), Some(Ok(plan))) = (dialog.mail.clone(), dialog.plan.clone()) else {
            return;
        };
        let Some(recipient) = plan.recipients.get(dialog.to).cloned() else {
            return;
        };
        let Some(a) = self.account_of(&m) else {
            self.notice(t!("redirect-account-gone"), true, cx);
            return;
        };
        let whole = dialog.whole;
        self.modal = None;
        self.abuse_report.mail = None;
        self.abuse_report.plan = None;
        self.focus.focus(w, cx);
        let plan = Rc::unwrap_or_clone(plan);
        let address = recipient.address.clone();
        self.task(
            cx,
            move |b| b.send_abuse_report(&a, &plan, &recipient, whole),
            move |this, result, cx| match result {
                Ok(()) => {
                    this.abuse_report.reported.insert(m.id);
                    this.notice(t!("abuse-report-sent", to = address), false, cx);
                }
                Err(e) => {
                    this.notice(
                        t!("abuse-report-failed", error = format!("{e:#}")),
                        true,
                        cx,
                    );
                }
            },
        );
    }

    /// The dialog's content: whom the report goes to, what goes with it, and
    /// what it says of the person reporting.
    pub(in crate::display::ui) fn abuse_report_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let dialog = &self.abuse_report;
        let note = |id: &'static str, text: String| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .text_size(c.ts(12.))
                .line_height(relative(1.4))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let warning = |id, text| note(id, text).text_color(rgb(c.warning));
        let body = div()
            .id("abuse-report")
            .debug_selector(|| "abuse-report".into())
            .flex()
            .flex_col()
            .gap_3();
        let plan = match &dialog.plan {
            None => {
                return body
                    .child(note(
                        "abuse-report-checking",
                        t!("abuse-report-checking").into(),
                    ))
                    .into_any_element();
            }
            Some(Err(e)) => {
                return body
                    .child(warning("abuse-report-error", e.clone()))
                    .into_any_element();
            }
            Some(Ok(plan)) => plan,
        };
        let spam = || {
            note(
                "abuse-report-spam-tells",
                t!("abuse-report-spam-tells").into(),
            )
        };
        if plan.recipients.is_empty() {
            return body
                .child(warning(
                    "abuse-report-nobody",
                    t!("abuse-report-nobody").into(),
                ))
                .when(plan.spam_tells, |d| d.child(spam()))
                .into_any_element();
        }
        let chosen = plan.recipients.get(dialog.to);
        let heading = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let group = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .role(Role::RadioGroup)
                .aria_label(label)
                .flex()
                .flex_col()
                .gap_1()
                .child(heading(label))
        };
        let mut to = group("abuse-report-to", t!("abuse-report-to"));
        for (i, r) in plan.recipients.iter().enumerate() {
            let why = match r.reason {
                Reason::Provider => t!("abuse-report-why-provider"),
                Reason::Signed => t!("abuse-report-why-signed"),
                Reason::Mailed => t!("abuse-report-why-mailed"),
            };
            to = to.child(self.abuse_choice(
                format!("abuse-report-to-{i}"),
                &r.address,
                why,
                i == dialog.to,
                AbuseAction::To(i),
                cx,
            ));
        }
        let mut what = group("abuse-report-what", t!("abuse-report-what"));
        let whole = dialog.whole && plan.whole_fits;
        if plan.whole_fits {
            what = what.child(self.abuse_choice(
                "abuse-report-whole".into(),
                t!("abuse-report-whole"),
                t!("abuse-report-whole-caption"),
                whole,
                AbuseAction::Whole(true),
                cx,
            ));
        }
        what = what.child(self.abuse_choice(
            "abuse-report-headers".into(),
            t!("abuse-report-headers"),
            t!("abuse-report-headers-caption"),
            !whole,
            AbuseAction::Whole(false),
            cx,
        ));
        let report = &plan.report;
        let mut facts = div()
            .id("abuse-report-facts")
            .debug_selector(|| "abuse-report-facts".into())
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_col()
            .gap_1();
        let ip = report
            .source_ip
            .map(|ip| ip.to_string())
            .unwrap_or_default();
        for (label, value) in [
            (t!("abuse-report-your-address"), &plan.from),
            (t!("abuse-report-server"), &ip),
            (
                t!("abuse-report-envelope-sender"),
                report.mail_from.as_ref().unwrap_or(&String::new()),
            ),
            (t!("abuse-report-arrived"), &report.arrival_date),
            (t!("abuse-report-checks"), &report.results),
        ] {
            if !value.is_empty() {
                facts = facts.child(
                    div()
                        .flex()
                        .gap_2()
                        .text_size(c.ts(12.))
                        .child(
                            div()
                                .w(px(130.))
                                .flex_shrink_0()
                                .text_color(rgb(c.muted))
                                .child(label),
                        )
                        .child(div().flex_1().min_w_0().child(value.clone())),
                );
            }
        }
        let again = dialog
            .mail
            .as_ref()
            .is_some_and(|m| dialog.reported.contains(&m.id));
        body.when(again, |d| {
            d.child(warning(
                "abuse-report-again",
                t!("abuse-report-again").into(),
            ))
        })
        .when_some(chosen, |d, r| {
            d.child(note(
                "abuse-report-explained",
                t!("abuse-report-explained", domain = r.domain.as_str()),
            ))
        })
        .child(to)
        .when_some(chosen.filter(|r| r.reason != Reason::Provider), |d, r| {
            d.child(warning(
                "abuse-report-may-be-sender",
                t!("abuse-report-may-be-sender", domain = r.domain.as_str()),
            ))
        })
        .child(what)
        .when(!plan.whole_fits, |d| {
            d.child(note(
                "abuse-report-only-headers",
                t!("abuse-report-only-headers").into(),
            ))
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(heading(t!("abuse-report-also")))
                .child(facts),
        )
        .when(plan.spam_tells, |d| d.child(spam()))
        .into_any_element()
    }

    /// One of a few choices, its text and what it means under it.
    fn abuse_choice(
        &self,
        id: String,
        title: &str,
        caption: &str,
        on: bool,
        action: AbuseAction,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .role(Role::RadioButton)
            .aria_label(title.to_owned())
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .min_h(px(if self.mobile.on { mobile::TOUCH } else { 40. }))
            .px_3()
            .py_2()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(if on { c.accent } else { c.border }))
            .when(on, |d| d.bg(rgb(c.soft)))
            .flex()
            .flex_col()
            .cursor_pointer()
            .child(div().text_size(c.ts(13.)).child(title.to_owned()))
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(caption.to_owned()),
            )
            .on_click(cx.listener(move |this, _, w, cx| {
                this.handle(Action::AbuseReport(action.clone()), w, cx)
            }))
    }

    pub(in crate::display::ui) fn abuse_report_footer(
        &self,
        footer: Div,
        cx: &Context<Self>,
    ) -> Div {
        let ready = matches!(&self.abuse_report.plan, Some(Ok(p)) if !p.recipients.is_empty());
        footer
            .child(div().flex_1())
            .child(self.button(
                "abuse-report-cancel",
                t!("ui-cancel"),
                "",
                Action::Close,
                false,
                cx,
            ))
            .when(ready, |d| {
                d.child(self.button(
                    "abuse-report-send",
                    t!("abuse-report-send"),
                    "shield",
                    Action::AbuseReport(AbuseAction::Send),
                    true,
                    cx,
                ))
            })
    }
}

#[cfg(test)]
#[path = "abuse_report_tests.rs"]
mod tests;
