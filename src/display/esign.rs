//! Signatures on documents attached to the open message (`manage::esign`),
//! under the attachment they are on: whose, and on request what was checked,
//! a line each. Opening a message only looks which files seem to be signed;
//! Check Signature reads one, with what is on this device, and Check Online
//! asks issuers and the EU's trusted lists.
use super::*;
use crate::manage::esign::{
    self, Cancel, Coverage, DocumentSignature, Doubt, Fault, FileNames, Integrity, Qualified,
    Report, Revocation, Unchecked, Voucher,
};

/// Messages remembered; all are forgotten past it.
const MAX_CHECKED: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub(in crate::display) enum DocumentAction {
    /// Reads the signatures of the open message's attachment (by index).
    Check(usize),
    /// Stops the check of it, or the asking.
    Cancel(usize),
    /// Shows or hides what was checked.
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
    /// What is being checked, or asked about: the message, its attachment,
    /// and how to stop it.
    running: Vec<(String, usize, Cancel)>,
}

impl SignedDocuments {
    /// Stops what runs for any other message than the `open` one.
    pub(in crate::display) fn left(&mut self, open: Option<&str>) {
        self.stop(|id, _| Some(id) != open);
    }
    fn stop(&mut self, which: impl Fn(&str, usize) -> bool) {
        self.running.retain(|(id, i, cancel)| {
            let stop = which(id, *i);
            if stop {
                cancel.cancel();
            }
            !stop
        });
    }
    fn runs(&self, m: &str, at: usize) -> bool {
        self.running.iter().any(|(id, i, _)| id == m && *i == at)
    }
    /// Notes that it runs: nothing where it does already.
    fn start(&mut self, m: &str, at: usize) -> Option<Cancel> {
        let cancel = (!self.runs(m, at)).then(Cancel::default)?;
        self.running.push((m.to_owned(), at, cancel.clone()));
        Some(cancel)
    }
    /// Ends what `cancel` stops, and gives the message it is of; `None`
    /// where it was stopped, or the message changed since (`read`).
    fn finish(&mut self, m: &str, cancel: &Cancel, read: &Read) -> Option<&mut Documents> {
        let at = self.running.iter().position(|(.., c)| c.is(cancel))?;
        self.running.remove(at);
        self.messages.get_mut(m).filter(|d| d.read == *read)
    }
}

/// The lengths of a message's text and HTML, and its attachments' parts and
/// sizes, which change as it downloads or is read again.
type Read = (usize, usize, Vec<(usize, usize)>);

#[derive(Default)]
struct Documents {
    read: Read,
    /// Those that seem to be signed.
    seem: Vec<usize>,
    reports: HashMap<usize, Report>,
    open: HashSet<usize>,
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
    /// The name of one of the files the line before is about.
    File,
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

/// `text`, and the files it is about on lines of their own: what divides
/// names in one line can be part of a name. A container can hold a
/// thousand, so not all.
fn about(tone: Tone, text: impl Into<String>, files: &FileNames) -> Vec<(Tone, String)> {
    const MOST: usize = 10;
    let more = (files.len() > MOST).then(|| "…".to_owned());
    let names = files.iter().take(MOST).map(str::to_owned).chain(more);
    std::iter::once((tone, text.into()))
        .chain(names.map(|name| (Tone::File, name)))
        .collect()
}

/// How much of the file is signed, where it isn't all: said under the
/// headline too, closed or open.
fn shortfall(s: &DocumentSignature) -> Vec<(Tone, String)> {
    match s.coverage {
        Coverage::AddedTo => vec![(Tone::Doubt, t!("esign-added-to").into())],
        Coverage::Part if !s.leaves.is_empty() => {
            about(Tone::Doubt, t!("esign-covers-not"), &s.leaves)
        }
        Coverage::Part => vec![(Tone::Doubt, t!("esign-covers-part").into())],
        Coverage::Whole | Coverage::Unknown => Vec::new(),
    }
}

/// The files a signature that matches is of, where they aren't the
/// attachment it shows under: said closed or open.
fn covered_files(s: &DocumentSignature) -> Vec<(Tone, String)> {
    if s.integrity != Integrity::Intact || s.of.is_empty() {
        return Vec::new();
    }
    let tone = match s.coverage {
        Coverage::Whole => Tone::Good,
        _ => Tone::Plain,
    };
    about(tone, t!("esign-covers-files"), &s.of)
}

/// What was checked, a line each. Of a signature that doesn't match, or
/// couldn't be checked, there is nothing more to say.
fn lines(s: &DocumentSignature) -> Vec<(Tone, String)> {
    let mut out = Vec::new();
    match s.integrity {
        Integrity::Intact => out.push((Tone::Good, t!("esign-intact").into())),
        Integrity::Altered => {
            if s.of.is_empty() {
                out.push((Tone::Bad, t!("esign-not-matching").into()));
                return out;
            }
            return about(Tone::Bad, t!("esign-not-matching-files"), &s.of);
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
            };
            out.push((Tone::Doubt, why.into()));
            return out;
        }
    }
    out.extend(covered_files(s));
    if s.of.is_empty() && s.coverage == Coverage::Whole {
        out.push((Tone::Good, t!("esign-covers-whole").into()));
    }
    out.extend(shortfall(s));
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
        esign::may_seem_signed(m)
            && self
                .signed_documents
                .messages
                .get(&m.id)
                .is_none_or(|d| d.read != read_of(m))
    }

    /// Looks which of a message's files seem to be signed.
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
                .spawn(async move { backend.seem_signed(&account, &m) })
                .await;
            if found.is_empty() {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                if let Some(d) = this.signed_documents.messages.get_mut(&id)
                    && d.read == read
                {
                    d.seem = found;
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
            DocumentAction::Check(i) => self.check_document(i, cx),
            DocumentAction::Cancel(i) => {
                self.signed_documents.stop(|m, at| m == id && at == i);
                cx.notify();
            }
            DocumentAction::Details(i) => {
                if !d.open.remove(&i) {
                    d.open.insert(i);
                }
                cx.notify();
            }
            DocumentAction::OpenContent(i) => self.open_signed_content(i, cx),
            DocumentAction::CheckOnline(i) => {
                let read = d.read.clone();
                let Some(report) = d.reports.get(&i).cloned() else {
                    return;
                };
                let Some(cancel) = self.signed_documents.start(&id, i) else {
                    return;
                };
                // Message ids begin with their account's: what it asks goes
                // its way (Settings → Network).
                let account = id.split(':').next().unwrap_or_default().to_owned();
                let stop = cancel.clone();
                self.task(
                    cx,
                    move |b| b.check_document_online(&account, &report, &stop),
                    move |this, result, cx| {
                        let Some(d) = this.signed_documents.finish(&id, &cancel, &read) else {
                            return;
                        };
                        match result {
                            Ok(report) => {
                                d.reports.insert(i, report);
                            }
                            Err(_) => this.notice(t!("esign-check-failed"), true, cx),
                        }
                    },
                );
                cx.notify();
            }
        }
    }

    /// Reads the signatures of the open message's attachment `i`.
    fn check_document(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        let Some(cancel) = self.signed_documents.start(&m.id, i) else {
            return;
        };
        let (id, read, stop) = (m.id.clone(), read_of(&m), cancel.clone());
        self.task(
            cx,
            move |b| b.check_document(&account, &m, i, &stop),
            move |this, result, cx| {
                let Some(d) = this.signed_documents.finish(&id, &cancel, &read) else {
                    return;
                };
                match result {
                    Ok(report) => {
                        d.reports.insert(i, report);
                        d.open.insert(i);
                    }
                    // It still seems signed, and can be tried again.
                    Err(_) => this.notice(t!("esign-read-failed"), true, cx),
                }
            },
        );
        cx.notify();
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
        let Some((_, report)) = self.report_on(m, i) else {
            let seems = self.seems_signed(m, i);
            return seems
                .then(|| (t!("esign-seems").into(), c.muted))
                .into_iter()
                .collect();
        };
        if report.signatures.is_empty() {
            return vec![(t!("esign-none").into(), c.muted)];
        }
        let line = |(tone, text): (Tone, String)| match tone {
            Tone::File => (format!("•  {text}"), c.muted),
            _ => (text, tone_color(tone, c)),
        };
        report
            .signatures
            .iter()
            .flat_map(|s| {
                std::iter::once(headline(s))
                    .chain(covered_files(s))
                    .chain(shortfall(s))
            })
            .map(line)
            .collect()
    }

    /// Whether attachment `i` of `m` looked signed when it was opened.
    fn seems_signed(&self, m: &Mail, i: usize) -> bool {
        let documents = self.signed_documents.messages.get(&m.id);
        documents.is_some_and(|d| d.read == read_of(m) && d.seem.contains(&i))
    }

    fn report_on(&self, m: &Mail, i: usize) -> Option<(&Documents, &Report)> {
        let d = self.signed_documents.messages.get(&m.id)?;
        (d.read == read_of(m)).then_some(())?;
        Some((d, d.reports.get(&i)?))
    }

    /// The signatures on the open message's attachment `i`, under its row,
    /// or that it seems to have some.
    pub(in crate::display) fn document_signatures(
        &self,
        m: &Mail,
        i: usize,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let c = self.colors();
        let running = self.signed_documents.runs(&m.id, i);
        let checked = self.report_on(m, i);
        if checked.is_none() && !self.seems_signed(m, i) {
            return None;
        }
        let open = checked.is_some_and(|(d, _)| d.open.contains(&i));
        let signatures: Vec<Div> = match checked {
            None => vec![self.signature_headline((Tone::Plain, t!("esign-seems").into()))],
            Some((_, r)) if r.signatures.is_empty() => {
                vec![self.signature_headline((Tone::Plain, t!("esign-none").into()))]
            }
            Some((_, r)) => {
                let each = r.signatures.iter();
                each.map(|s| self.signature_lines(s, open)).collect()
            }
        };
        let button = |name: &str, label: &'static str, action| {
            self.button(
                format!("document-{name}-{i}"),
                label,
                "",
                Action::Document(action),
                false,
                cx,
            )
        };
        let mut buttons: Vec<AnyElement> = Vec::new();
        if checked.is_none() && !running {
            buttons.push(
                button("read", t!("esign-read"), DocumentAction::Check(i)).into_any_element(),
            );
        }
        if let Some((_, report)) = checked.filter(|(_, r)| !r.signatures.is_empty()) {
            let details = if open {
                t!("esign-hide")
            } else {
                t!("esign-show")
            };
            buttons.push(button("details", details, DocumentAction::Details(i)).into_any_element());
            if let Some(name) = report.holds.clone() {
                let el = self
                    .button(
                        format!("document-open-{i}"),
                        t!("esign-open-content"),
                        "external",
                        Action::Document(DocumentAction::OpenContent(i)),
                        false,
                        cx,
                    )
                    .tooltip(move |w, cx| Tooltip::new(name.clone()).build(w, cx));
                buttons.push(el.into_any_element());
            }
            // Nothing online says more of a signature that doesn't match.
            let worth_asking = report
                .signatures
                .iter()
                .any(|s| s.integrity == Integrity::Intact);
            if open && worth_asking && !running {
                let check = if report.asked {
                    t!("esign-check-again")
                } else {
                    t!("esign-check")
                };
                buttons.push(
                    button("check", check, DocumentAction::CheckOnline(i)).into_any_element(),
                );
                buttons.push(
                    div()
                        .min_w_0()
                        .text_color(rgb(c.muted))
                        .child(t!("esign-check-hint"))
                        .into_any_element(),
                );
            }
        }
        if running {
            buttons.push(spinner(13., c.muted).into_any_element());
            buttons.push(
                div()
                    .text_color(rgb(c.muted))
                    .child(t!("esign-checking"))
                    .into_any_element(),
            );
            buttons.push(
                button("cancel", t!("esign-cancel"), DocumentAction::Cancel(i)).into_any_element(),
            );
        }
        let row = (!buttons.is_empty()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .children(buttons)
        });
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
                .children(row)
                .into_any_element(),
        )
    }

    fn signature_headline(&self, (tone, text): (Tone, String)) -> Div {
        let color = tone_color(tone, self.colors());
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
            )
    }

    fn signature_lines(&self, s: &DocumentSignature, open: bool) -> Div {
        let c = self.colors();
        let lines = if open {
            lines(s)
        } else {
            [covered_files(s), shortfall(s)].concat()
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.signature_headline(headline(s)))
            .children(lines.into_iter().map(|(tone, text)| {
                let color = match tone {
                    Tone::Doubt if !open => c.warning,
                    _ => c.muted,
                };
                div()
                    .pl(px(if tone == Tone::File { 44. } else { 23. }))
                    .flex()
                    .items_start()
                    .gap_2()
                    .when(open || tone == Tone::File, |el| {
                        el.child(icon_el(line_icon(tone), 13., tone_color(tone, c)).mt(px(3.)))
                    })
                    .child(div().flex_1().min_w_0().text_color(rgb(color)).child(text))
            }))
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
        Tone::Plain | Tone::File => c.muted,
        Tone::Doubt => c.warning,
        Tone::Bad => c.danger,
    }
}

fn tone_icon(tone: Tone) -> &'static str {
    match tone {
        Tone::Good | Tone::Plain | Tone::File => "shield",
        Tone::Doubt | Tone::Bad => "warning",
    }
}

fn line_icon(tone: Tone) -> &'static str {
    match tone {
        Tone::Good => "check",
        Tone::Plain => "info",
        Tone::File => "paperclip",
        Tone::Doubt | Tone::Bad => "warning",
    }
}

#[cfg(test)]
#[path = "esign_tests.rs"]
mod tests;
