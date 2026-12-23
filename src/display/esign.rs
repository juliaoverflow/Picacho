//! Signatures on documents attached to the open message (`manage::esign`),
//! under the attachment they are on: whose, and on request what was checked,
//! a line each. Nothing shows for a document that isn't signed. Each message
//! is looked through once, in the background, with what is on this device;
//! issuers and the EU's trusted lists are asked only by Check Online.
use super::*;
use crate::manage::esign::{
    self, Coverage, DocumentSignature, Doubt, Fault, Integrity, Qualified, Report, Revocation,
    Unchecked, Voucher,
};

/// Messages remembered; all are forgotten past it.
const MAX_CHECKED: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub(in crate::display) enum DocumentAction {
    /// Shows or hides what was checked of the open message's attachment (by
    /// index).
    Details(usize),
    /// Asks its certificates' issuers and the EU's trusted lists.
    CheckOnline(usize),
    /// Opens the file it holds (a `.p7m`).
    OpenContent(usize),
}

/// What was found of messages' attachments, by message id.
#[derive(Default)]
pub(in crate::display) struct SignedDocuments {
    messages: HashMap<String, Documents>,
}

/// The lengths of a message's text and HTML, and its attachments' parts and
/// sizes, which change as it downloads or is read again.
type Read = (usize, usize, Vec<(usize, usize)>);

#[derive(Default)]
struct Documents {
    read: Read,
    reports: HashMap<usize, Report>,
    open: HashSet<usize>,
    asking: HashSet<usize>,
}

fn read_of(m: &Mail) -> Read {
    (
        m.body.as_deref().map_or(0, str::len),
        m.html.as_deref().map_or(0, str::len),
        m.attachments().iter().map(|a| (a.part, a.size)).collect(),
    )
}

/// How a line is colored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Good,
    Plain,
    Doubt,
    Bad,
}

fn day(at: i64) -> String {
    use crate::i18n::dates::Local as _;
    chrono::DateTime::from_timestamp(at, 0)
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .local(t!("dates-month-day-year"))
        })
        .unwrap_or_default()
}

fn when(at: i64) -> String {
    use crate::i18n::dates::Local as _;
    chrono::DateTime::from_timestamp(at, 0)
        .map(|t| t.with_timezone(&chrono::Local).local(t!("dates-full")))
        .unwrap_or_default()
}

/// The one line shown closed. A name is given as the signer's only where
/// an authority vouches for the certificate and nothing speaks against it.
fn headline(s: &DocumentSignature) -> (Tone, String) {
    match s.integrity {
        Integrity::Altered => (Tone::Bad, t!("esign-altered").into()),
        Integrity::Unchecked(Unchecked::NotYet) => (Tone::Plain, t!("esign-not-yet").into()),
        Integrity::Unchecked(_) => (Tone::Doubt, t!("esign-unchecked").into()),
        Integrity::Intact if s.revocation == Revocation::Revoked => {
            (Tone::Bad, t!("esign-with-revoked", who = s.signer.as_str()))
        }
        Integrity::Intact if s.voucher == Voucher::Nobody || s.fault.is_some() => (
            Tone::Doubt,
            t!("esign-in-the-name-of", who = s.signer.as_str()),
        ),
        Integrity::Intact => {
            // Green only for all of the file as it was signed.
            let good = matches!(s.revocation, Revocation::Good | Revocation::GoodThen);
            let tone = if good && s.coverage == Coverage::Whole {
                Tone::Good
            } else {
                Tone::Plain
            };
            (tone, t!("esign-signed-by", who = s.signer.as_str()))
        }
    }
}

/// Files' names in a row: a container can hold a thousand.
fn names(files: &[String]) -> String {
    const MOST: usize = 10;
    let shown = files.iter().take(MOST).cloned();
    let more = (files.len() > MOST).then(|| "…".to_owned());
    shown.chain(more).collect::<Vec<_>>().join(", ")
}

/// How much of the file is signed, where it isn't all: said under the
/// headline too, closed or open.
fn shortfall(s: &DocumentSignature) -> Option<String> {
    match s.coverage {
        Coverage::AddedTo => Some(t!("esign-added-to").into()),
        Coverage::Part if !s.leaves.is_empty() => {
            Some(t!("esign-covers-not", files = names(&s.leaves)))
        }
        Coverage::Part => Some(t!("esign-covers-part").into()),
        Coverage::Whole | Coverage::Unknown => None,
    }
}

/// The files a signature that matches is of, where they aren't the
/// attachment it shows under: said closed or open.
fn covered_files(s: &DocumentSignature) -> Option<String> {
    (s.integrity == Integrity::Intact && !s.of.is_empty())
        .then(|| t!("esign-covers-files", files = names(&s.of)))
}

/// What was checked, a line each. Of a signature that doesn't match, or
/// couldn't be checked, there is nothing more to say.
fn lines(s: &DocumentSignature) -> Vec<(Tone, String)> {
    let mut out = Vec::new();
    match s.integrity {
        Integrity::Intact => out.push((Tone::Good, t!("esign-intact").into())),
        Integrity::Altered => {
            let text = if s.of.is_empty() {
                t!("esign-not-matching").into()
            } else {
                t!("esign-not-matching-files", files = names(&s.of))
            };
            out.push((Tone::Bad, text));
            return out;
        }
        Integrity::Unchecked(why) => {
            let why = match why {
                Unchecked::Damaged => t!("esign-why-damaged"),
                Unchecked::Unsupported => t!("esign-why-unsupported"),
                Unchecked::Weak => t!("esign-why-weak"),
                Unchecked::NoCertificate => t!("esign-why-no-certificate"),
                Unchecked::OtherFiles => t!("esign-why-files-missing"),
                Unchecked::TooMuch => t!("esign-why-too-much"),
                Unchecked::Ambiguous => t!("esign-why-ambiguous"),
                Unchecked::NotYet => {
                    out.push((Tone::Plain, t!("esign-why-not-yet").into()));
                    return out;
                }
            };
            out.push((Tone::Doubt, why.into()));
            return out;
        }
    }
    if let Some(text) = covered_files(s) {
        let tone = match s.coverage {
            Coverage::Whole => Tone::Good,
            _ => Tone::Plain,
        };
        out.push((tone, text));
    } else if s.coverage == Coverage::Whole {
        out.push((Tone::Good, t!("esign-covers-whole").into()));
    }
    out.extend(shortfall(s).map(|text| (Tone::Doubt, text)));
    if !s.organization.is_empty() {
        out.push((
            Tone::Plain,
            t!("esign-organization", organization = s.organization.as_str()),
        ));
    }
    out.push(match &s.voucher {
        Voucher::Device => (
            Tone::Good,
            t!("esign-vouched-device", issuer = s.issuer.as_str()),
        ),
        Voucher::List { country, provider } => (
            Tone::Good,
            t!(
                "esign-vouched-list",
                provider = provider.as_str(),
                country = crate::i18n::regions::name(country)
            ),
        ),
        Voucher::Nobody => (
            Tone::Doubt,
            t!("esign-vouched-nobody", issuer = s.issuer.as_str()),
        ),
    });
    if let Some(fault) = s.fault {
        let text = match fault {
            Fault::Ended(at) => t!("esign-fault-ended", date = day(at)),
            Fault::NotYetValid => t!("esign-fault-not-yet").into(),
            Fault::NotForSigning => t!("esign-fault-purpose").into(),
            Fault::WeakKey => t!("esign-fault-weak-key").into(),
        };
        out.push((Tone::Bad, text));
    }
    out.push(match &s.revocation {
        Revocation::Good => (Tone::Good, t!("esign-revocation-good").into()),
        Revocation::GoodThen => (Tone::Good, t!("esign-revocation-good-then").into()),
        Revocation::RevokedLater(at) => {
            (Tone::Plain, t!("esign-revocation-later", date = day(*at)))
        }
        Revocation::NotPublished => (Tone::Plain, t!("esign-revocation-not-published").into()),
        Revocation::Revoked => (Tone::Bad, t!("esign-revocation-revoked").into()),
        Revocation::NotAsked => (Tone::Plain, t!("esign-revocation-not-asked").into()),
        Revocation::Unknown(_) => (Tone::Doubt, t!("esign-revocation-unknown").into()),
    });
    out.push(match (&s.stamp, s.claimed) {
        (Some(stamp), _) if stamp.proven => (
            Tone::Good,
            t!(
                "esign-time-proven",
                who = stamp.by.as_str(),
                date = when(stamp.at)
            ),
        ),
        (Some(stamp), _) => (
            Tone::Plain,
            t!(
                "esign-time-unconfirmed",
                who = stamp.by.as_str(),
                date = when(stamp.at)
            ),
        ),
        (None, Some(at)) => (Tone::Plain, t!("esign-time-claimed", date = when(at))),
        (None, None) => (Tone::Plain, t!("esign-time-none").into()),
    });
    if s.bad_stamp {
        out.push((Tone::Doubt, t!("esign-time-bad").into()));
    }
    out.push(match s.qualified {
        Qualified::Signature => (Tone::Good, t!("esign-qualified-signature").into()),
        Qualified::Seal => (Tone::Good, t!("esign-qualified-seal").into()),
        Qualified::CertificateOnly => (Tone::Plain, t!("esign-qualified-certificate").into()),
        Qualified::Former => (Tone::Good, t!("esign-qualified-former").into()),
        Qualified::FormerCertificate => {
            (Tone::Plain, t!("esign-qualified-former-certificate").into())
        }
        Qualified::No => (Tone::Plain, t!("esign-qualified-no").into()),
        Qualified::NotAsked => (Tone::Plain, t!("esign-qualified-not-asked").into()),
        Qualified::Unknown(doubt) => {
            let why = match doubt {
                Doubt::NoList => t!("esign-doubt-no-list"),
                Doubt::List => t!("esign-doubt-list"),
                Doubt::NoCountry => t!("esign-doubt-country"),
                Doubt::Revocation => t!("esign-doubt-revocation"),
                Doubt::Certificate => t!("esign-doubt-certificate"),
            };
            (Tone::Doubt, t!("esign-qualified-unknown", why = why))
        }
    });
    out
}

impl MailApp {
    pub(in crate::display) fn signed_documents_unchecked(&self, m: &Mail) -> bool {
        esign::worth_checking(m)
            && self
                .signed_documents
                .messages
                .get(&m.id)
                .is_none_or(|d| d.read != read_of(m))
    }

    pub(in crate::display) fn check_signed_documents(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if !self.signed_documents_unchecked(m) {
            return;
        }
        let read = read_of(m);
        let messages = &mut self.signed_documents.messages;
        if messages.len() >= MAX_CHECKED {
            messages.clear();
        }
        // Noted before it's known, so it isn't asked for again each frame.
        messages.insert(
            m.id.clone(),
            Documents {
                read: read.clone(),
                ..Documents::default()
            },
        );
        let Some(account) = self.account_of(m) else {
            return;
        };
        let (id, m, backend) = (m.id.clone(), m.clone(), self.backend.clone());
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    // A file from a stranger: whatever it does, reading goes on.
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.signed_documents(&account, &m)
                    }))
                    .unwrap_or_default()
                })
                .await;
            if found.is_empty() {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                if let Some(d) = this.signed_documents.messages.get_mut(&id)
                    && d.read == read
                {
                    d.reports = found.into_iter().collect();
                    // A message's own window doesn't follow the app's view.
                    cx.refresh_windows();
                }
            });
        })
        .detach();
    }

    pub(in crate::display) fn document_action(
        &mut self,
        action: DocumentAction,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.selected.clone() else {
            return;
        };
        let Some(d) = self.signed_documents.messages.get_mut(&id) else {
            return;
        };
        match action {
            DocumentAction::Details(i) => {
                if !d.open.remove(&i) {
                    d.open.insert(i);
                    self.check_large_document(i, cx);
                }
                cx.notify();
            }
            DocumentAction::OpenContent(i) => self.open_signed_content(i, cx),
            DocumentAction::CheckOnline(i) => {
                let Some(report) = d.reports.get(&i).cloned() else {
                    return;
                };
                if !d.asking.insert(i) {
                    return;
                }
                cx.notify();
                let read = d.read.clone();
                // Message ids begin with their account's: what it asks goes
                // its way (Settings → Network).
                let account = id.split(':').next().unwrap_or_default().to_owned();
                self.task(
                    cx,
                    move |b| {
                        let _route = crate::sync::proxy::scope(&account);
                        b.check_signed_document(&report)
                    },
                    move |this, result, cx| {
                        let Some(d) = this.signed_documents.messages.get_mut(&id) else {
                            return;
                        };
                        d.asking.remove(&i);
                        match result {
                            Ok(report) if d.read == read => {
                                d.reports.insert(i, report);
                            }
                            Ok(_) => {}
                            Err(_) => this.notice(t!("esign-check-failed"), true, cx),
                        }
                        cx.notify();
                    },
                );
            }
        }
    }

    /// Reads the open message's attachment `i` where it was too large to be
    /// read before anyone asked.
    fn check_large_document(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        let Some(d) = self.signed_documents.messages.get_mut(&m.id) else {
            return;
        };
        if !d.reports.get(&i).is_some_and(Report::not_yet) || !d.asking.insert(i) {
            return;
        }
        let (id, read) = (m.id.clone(), d.read.clone());
        self.task(
            cx,
            move |b| {
                // A file from a stranger, as when the message was opened.
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    b.check_large_document(&account, &m, i)
                }))
                .map_err(|_| anyhow::anyhow!("unread"))
            },
            move |this, result, cx| {
                let Some(d) = this.signed_documents.messages.get_mut(&id) else {
                    return;
                };
                d.asking.remove(&i);
                match result {
                    // It only looked signed.
                    Ok(report) if d.read == read && report.signatures.is_empty() => {
                        d.reports.remove(&i);
                    }
                    Ok(report) if d.read == read => {
                        d.reports.insert(i, report);
                    }
                    Ok(_) => {}
                    Err(_) => this.notice(t!("esign-check-failed"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Opens the file the open message's attachment `i` holds, as an
    /// attachment is opened (`ToolAction::OpenAttachment`): a program is
    /// shown in its folder instead.
    fn open_signed_content(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(part) = m.attachments().get(i).map(|a| a.part) else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        self.task(
            cx,
            move |b| b.signed_content(&account, &m, part),
            |this, result, cx| match result {
                Ok(path) => {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    if crate::manage::backend::opened::runs_code(&name) {
                        cx.reveal_path(&path);
                        this.notice(t!("tools-programs-arent-opened"), true, cx);
                    } else {
                        cx.open_with_system(&path);
                    }
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// The signatures on attachment `i` of `m`, a line each and no buttons,
    /// for a message's own window.
    pub(in crate::display) fn document_signature_lines(
        &self,
        m: &Mail,
        i: usize,
    ) -> Vec<(String, u32)> {
        let c = self.colors();
        self.report_on(m, i)
            .into_iter()
            .flat_map(|(_, r)| &r.signatures)
            .flat_map(|s| {
                let (tone, text) = headline(s);
                let more = shortfall(s).map(|text| (text, tone_color(Tone::Doubt, c)));
                let files = covered_files(s).map(|text| (text, c.muted));
                std::iter::once((text, tone_color(tone, c)))
                    .chain(files)
                    .chain(more)
            })
            .collect()
    }

    fn report_on(&self, m: &Mail, i: usize) -> Option<(&Documents, &Report)> {
        let d = self.signed_documents.messages.get(&m.id)?;
        (d.read == read_of(m)).then_some(())?;
        Some((d, d.reports.get(&i)?))
    }

    /// The signatures on the open message's attachment `i`, under its row.
    pub(in crate::display) fn document_signatures(
        &self,
        m: &Mail,
        i: usize,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let (d, report) = self.report_on(m, i)?;
        let c = self.colors();
        let open = d.open.contains(&i);
        let asking = d.asking.contains(&i);
        let signatures = report.signatures.iter().map(|s| {
            let (tone, text) = headline(s);
            let color = tone_color(tone, c);
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .child(icon_el(tone_icon(tone), 15., color).mt(px(2.)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_weight(FontWeight::MEDIUM)
                                .child(text),
                        ),
                )
                .children(
                    covered_files(s)
                        .filter(|_| !open)
                        .map(|text| div().pl(px(23.)).text_color(rgb(c.muted)).child(text)),
                )
                .children(shortfall(s).filter(|_| !open).map(|text| {
                    div()
                        .pl(px(23.))
                        .text_color(rgb(tone_color(Tone::Doubt, c)))
                        .child(text)
                }))
                .when(open, |el| {
                    el.children(lines(s).into_iter().map(|(tone, text)| {
                        div()
                            .pl(px(23.))
                            .flex()
                            .items_start()
                            .gap_2()
                            .child(icon_el(line_icon(tone), 13., tone_color(tone, c)).mt(px(3.)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_color(rgb(c.muted))
                                    .child(text),
                            )
                    }))
                })
        });
        let details = if open {
            t!("esign-hide")
        } else {
            t!("esign-show")
        };
        let check = if report.asked {
            t!("esign-check-again")
        } else {
            t!("esign-check")
        };
        // Nothing online says more of a signature that doesn't match.
        let worth_asking = report
            .signatures
            .iter()
            .any(|s| s.integrity == Integrity::Intact);
        Some(
            div()
                .id(SharedString::from(format!("document-signatures-{i}")))
                .debug_selector(move || format!("document-signatures-{i}"))
                .role(Role::Region)
                .aria_label(t!("esign-show"))
                .mt_1()
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .rounded(px(radius_sm()))
                .bg(rgb(c.raised))
                .text_size(c.ts(12.))
                .children(signatures)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(self.button(
                            format!("document-details-{i}"),
                            details,
                            "",
                            Action::Document(DocumentAction::Details(i)),
                            false,
                            cx,
                        ))
                        .children(report.holds.as_ref().map(|name| {
                            self.button(
                                format!("document-open-{i}"),
                                t!("esign-open-content"),
                                "external",
                                Action::Document(DocumentAction::OpenContent(i)),
                                false,
                                cx,
                            )
                            .tooltip({
                                let name = name.clone();
                                move |w, cx| Tooltip::new(name.clone()).build(w, cx)
                            })
                        }))
                        .when(open && (worth_asking || asking), |el| {
                            if asking {
                                return el.child(spinner(13., c.muted)).child(
                                    div().text_color(rgb(c.muted)).child(t!("esign-checking")),
                                );
                            }
                            el.child(self.button(
                                format!("document-check-{i}"),
                                check,
                                "",
                                Action::Document(DocumentAction::CheckOnline(i)),
                                false,
                                cx,
                            ))
                            .child(
                                div()
                                    .min_w_0()
                                    .text_color(rgb(c.muted))
                                    .child(t!("esign-check-hint")),
                            )
                        }),
                )
                .into_any_element(),
        )
    }

    /// The dev driver's `signedfile`: the open message's first attachment
    /// (one made up where it has none) with two signatures, in memory only.
    #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
    pub(in crate::display) fn stage_signed_document(&mut self, asked: bool) {
        let Some(id) = self.selected.clone() else {
            return;
        };
        self.messages.update(&id, |m| {
            if m.attachments().is_empty() {
                m.set_attachments(vec![Attachment {
                    name: "Agreement.pdf".into(),
                    size: 184_320,
                    mime: "application/pdf".into(),
                    part: 1,
                    section: String::new(),
                    encoding: String::new(),
                }]);
            }
        });
        let Some(m) = self.selected_ref().cloned() else {
            return;
        };
        let documents = Documents {
            read: read_of(&m),
            reports: [(0, Report::staged(asked))].into(),
            open: [0].into(),
            ..Documents::default()
        };
        self.signed_documents.messages.insert(m.id, documents);
    }
}

fn tone_color(tone: Tone, c: Colors) -> u32 {
    match tone {
        Tone::Good => c.success,
        Tone::Plain => c.muted,
        Tone::Doubt => c.warning,
        Tone::Bad => c.danger,
    }
}

fn tone_icon(tone: Tone) -> &'static str {
    match tone {
        Tone::Good | Tone::Plain => "shield",
        Tone::Doubt | Tone::Bad => "warning",
    }
}

fn line_icon(tone: Tone) -> &'static str {
    match tone {
        Tone::Good => "check",
        Tone::Plain => "info",
        Tone::Doubt | Tone::Bad => "warning",
    }
}

#[cfg(test)]
#[path = "esign_tests.rs"]
mod tests;
