//! Mail's text read apart from its attachments through the Gmail API,
//! Microsoft Graph and Exchange Web Services (`sync::apart`): what
//! background downloads keep of mail with attachments unless "Download
//! attachments too" is on (`Prefetch::Text`), as IMAP's, JMAP's and
//! Proton's do; what a message too large to download whole through the
//! API shows; and its attachments, one at a time, by the id the service
//! gave each (`Attachment::section`).
use super::*;
use crate::sync::apart::Parts;

/// The part numbers of files read apart from a message's text (as Proton's
/// and JMAP's): past any its source's own parts could have.
const APART_PARTS: usize = 10_000;

/// The largest message an API account downloads whole: what one answer
/// carrying its source may hold.
pub(super) fn api_whole_most(a: &Account) -> usize {
    let service = if a.gmail_api() {
        crate::sync::gmail::WHOLE_MOST
    } else if a.graph() {
        crate::sync::graph::WHOLE_MOST
    } else if a.activesync() {
        crate::sync::ews::activesync::WHOLE_MOST
    } else {
        crate::sync::ews::WHOLE_MOST
    };
    service.min(large::MAX_DOWNLOAD)
}

/// `listed` with its text read apart from its attachments (`parts`):
/// `partial`, so it downloads whole when opened, with each file listed by
/// the id the service downloads it by (`Attachment::section`, read by
/// `Backend::attachment`). Files the service gave no id for aren't listed.
pub(super) fn apart_mail(listed: &Mail, parts: Parts) -> Mail {
    let Parts {
        text, html, files, ..
    } = parts;
    let mut next = listed.clone();
    let body = match (text, &html) {
        (Some(text), _) if !text.trim().is_empty() || html.is_none() => text,
        (_, Some(html)) => crate::sync::mime::html_to_text(html),
        _ => String::new(),
    };
    if next.snippet.is_empty() {
        next.snippet = crate::sync::mime::snippet(&body);
    }
    next.body = Some(body).into();
    next.html = html.filter(|h| !h.trim().is_empty()).into();
    next.set_attachments(
        files
            .into_iter()
            .filter(|f| !f.id.is_empty())
            .enumerate()
            .map(|(i, f)| Attachment {
                name: f.name,
                size: f.size,
                mime: f.mime,
                part: APART_PARTS + i,
                section: f.id,
                encoding: String::new(),
            })
            .collect(),
    );
    next.has_attachments = !next.attachments().is_empty();
    next.partial = true;
    next
}

/// `apart_mail` for reading ahead (`Prefetch::Text`, then `text_only_row`):
/// `None` where the message is better downloaded whole: it carries no
/// files after all (Gmail lists any `multipart/mixed` as if it did), or
/// its text couldn't all be read apart from them.
pub(super) fn apart_text(listed: &Mail, parts: Parts) -> Option<Mail> {
    (parts.complete && !parts.files.is_empty()).then(|| apart_mail(listed, parts))
}

impl Backend {
    /// One message's text and files, from Gmail's API, Graph or EWS. The
    /// service's `NotFound` where it is gone.
    pub(super) fn read_api_parts(&self, a: &Account, m: &Mail) -> Result<Parts> {
        let other = || anyhow::anyhow!(t!("manage-gmail-this-message-isnt-from-this-gmail"));
        let parts = if a.gmail_api() {
            let id = gmail::gmail_id(a, m).ok_or_else(other)?;
            self.with_gmail(a, |s| s.parts(id))?
        } else if a.graph() {
            let id = graph::graph_id(a, m).ok_or_else(other)?;
            self.with_graph(a, |s| s.parts(id))?
        } else if a.activesync() {
            self.eas_parts(a, m)?
        } else if a.ews() {
            let id = ews::ews_id(a, m).ok_or_else(other)?;
            self.with_ews(a, |s| s.parts(id))?
        } else {
            bail!(other());
        };
        self.note_traffic(a, parts.len());
        Ok(parts)
    }

    /// `read_api_parts` for many messages of one account, in the
    /// service's batches: by row id. Those gone are left out.
    fn api_parts_of(&self, a: &Account, mails: &[Mail]) -> Result<HashMap<String, Parts>> {
        // ActiveSync reads one message's parts at a time.
        if a.activesync() {
            let mut out = HashMap::with_capacity(mails.len());
            for m in mails {
                match self.eas_parts(a, m) {
                    Ok(parts) => {
                        self.note_traffic(a, parts.len());
                        out.insert(m.id.clone(), parts);
                    }
                    Err(e) if crate::sync::rest::not_found(&e) => {}
                    Err(e) => return Err(e),
                }
            }
            return Ok(out);
        }
        // The service's id of each, and its row's.
        let by_service: HashMap<&str, &str> = mails
            .iter()
            .filter_map(|m| {
                let id = if a.gmail_api() {
                    gmail::gmail_id(a, m)
                } else if a.graph() {
                    graph::graph_id(a, m)
                } else if a.ews() {
                    ews::ews_id(a, m)
                } else {
                    None
                }?;
                Some((id, m.id.as_str()))
            })
            .collect();
        let ids: Vec<String> = by_service.keys().map(|id| (*id).to_owned()).collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let read = if a.gmail_api() {
            self.with_gmail(a, |s| s.parts_of(&ids))?
        } else if a.graph() {
            self.with_graph(a, |s| s.parts_of(&ids))?
        } else {
            self.with_ews(a, |s| s.parts_of(&ids))?
        };
        let mut out = HashMap::with_capacity(read.len());
        for (id, parts) in read {
            if let Some(row) = by_service.get(id.as_str()) {
                self.note_traffic(a, parts.len());
                out.insert((*row).to_owned(), parts);
            }
        }
        Ok(out)
    }

    /// Background downloads of an API account's mail listed with
    /// attachments (`Prefetch::Text`): its text alone is kept, in one
    /// transaction. Returns how many were kept, and those to download whole
    /// instead (no files after all, encrypted, or not all readable apart).
    /// Mail gone from Gmail or Microsoft meanwhile is forgotten here.
    pub(super) fn keep_api_texts(
        &self,
        a: &Account,
        mails: Vec<Mail>,
    ) -> Result<(usize, Vec<Mail>)> {
        if mails.is_empty() {
            return Ok((0, mails));
        }
        let mut read = self.api_parts_of(a, &mails)?;
        let mut rows = Vec::new();
        let mut whole = Vec::new();
        let mut gone = Vec::new();
        for m in mails {
            match read.remove(&m.id) {
                Some(parts) => match apart_text(&m, parts).and_then(|next| text_only_row(&m, next))
                {
                    Some(row) => rows.push(row),
                    None => whole.push(m),
                },
                None => gone.push(m.id),
            }
        }
        if !gone.is_empty() {
            if a.gmail_api() {
                self.forget_gmail_rows(a, &gone)?;
            } else if a.graph() {
                self.store.delete_ids(&a.id, &gone)?;
            }
            // EWS: as its whole downloads, left for the next sync to tell.
        }
        self.store.save_messages(&rows)?;
        Ok((rows.len(), whole))
    }

    /// One attachment of a message whose text was read apart from it
    /// (`apart_mail`), by the id the service gave it: at most what a
    /// message kept here may be (`large::MAX_DOWNLOAD`).
    pub(super) fn api_attachment(
        &self,
        a: &Account,
        m: &Mail,
        attachment: &Attachment,
    ) -> Result<Vec<u8>> {
        let other = || anyhow::anyhow!(t!("manage-gmail-this-message-isnt-from-this-gmail"));
        let section = attachment.section.as_str();
        let bytes = match () {
            _ if a.gmail_api() => {
                let id = gmail::gmail_id(a, m).ok_or_else(other)?;
                self.with_gmail(a, |s| s.attachment(id, section))?
            }
            _ if a.graph() => {
                let id = graph::graph_id(a, m).ok_or_else(other)?;
                self.with_graph(a, |s| s.attachment(id, section))?
            }
            _ if a.activesync() => self.eas_attachment(a, section)?,
            _ if a.ews() => self.with_ews(a, |s| s.attachment(section))?,
            _ => bail!(other()),
        };
        ensure!(
            bytes.len() <= large::MAX_DOWNLOAD,
            t!("manage-proton-message-exceeds-the-download-limit")
        );
        self.note_traffic(a, bytes.len());
        Ok(bytes)
    }
    /// `api_attachment`, written to `out` as it downloads where the
    /// service sends the file's own bytes (Graph's `$value`): up to the
    /// size of attachment a message too large to keep may have
    /// (`large::MAX_PART`), never held whole in memory. Gmail's and EWS's
    /// come encoded inside their answers, and are as `api_attachment`
    /// gives them. Returns its size.
    pub(super) fn api_attachment_into(
        &self,
        a: &Account,
        m: &Mail,
        attachment: &Attachment,
        out: &mut dyn std::io::Write,
    ) -> Result<u64> {
        if a.graph() {
            let id = graph::graph_id(a, m)
                .with_context(|| t!("manage-gmail-this-message-isnt-from-this-gmail"))?;
            let size = self.with_graph(a, |s| {
                s.attachment_into(id, &attachment.section, out, large::MAX_PART as u64)
            })?;
            self.note_traffic(a, usize::try_from(size).unwrap_or(usize::MAX));
            return Ok(size);
        }
        let bytes = self.api_attachment(a, m, attachment)?;
        out.write_all(&bytes)?;
        Ok(bytes.len() as u64)
    }
}

/// The size of the PDF the fakes' messages carry (`apart::fake::with_pdf`).
#[cfg(test)]
pub(super) const TEST_PDF: usize = 30_000;

/// What the API accounts' tests (`gmail_tests.rs`, `graph_tests.rs`,
/// `ews_tests.rs`) check of mail with attachments, without "Download
/// attachments too": `report` (listed, carrying `TEST_PDF`) has its text
/// alone read by the background downloads; `memo` the same by
/// `read_ahead` (the Summary's); and `large`, as one too large to download
/// whole through the API, when opened. Saving an attachment downloads that
/// file alone; opening the message downloads it whole. `counts` says how
/// many sources and files the service has given so far.
#[cfg(test)]
pub(super) fn check_text_apart(
    b: &Backend,
    a: &Account,
    [report, memo, large]: [&Mail; 3],
    counts: &dyn Fn() -> (usize, usize),
) -> Result<()> {
    use crate::sync::apart::fake::pdf;
    let check_row = |kept: &Mail| {
        assert!(kept.partial, "{kept:?}");
        assert!(kept.has_attachments);
        assert_eq!(
            kept.body.as_deref().map(str::trim),
            Some("The report, café.")
        );
        assert!(
            kept.html
                .as_deref()
                .is_some_and(|h| h.contains("<b>report</b>")),
            "{:?}",
            kept.html
        );
        let files: Vec<(&str, &str, usize)> = kept
            .attachments()
            .iter()
            .map(|f| (f.name.as_str(), f.mime.as_str(), f.size))
            .collect();
        assert_eq!(files, [("report.pdf", "application/pdf", TEST_PDF)]);
        assert!(!kept.attachments()[0].section.is_empty());
    };
    for m in [report, memo, large] {
        assert!(m.has_attachments && m.body.is_none(), "{m:?}");
    }
    assert_eq!(prefetch_for(a), Prefetch::Text);
    let (raws, files) = counts();
    assert_eq!(files, 0);

    // In the background: the text alone, no source, no file.
    b.download_batch(a, 25)?;
    let kept = b.store.message(&report.id)?.unwrap();
    check_row(&kept);
    assert!(b.store.raw(&kept.id)?.is_none());
    assert_eq!(counts().1, 0, "no file downloaded ahead of time");
    let raws_ahead = counts().0;
    let everything = [(a.id.clone(), i64::MIN, prefetch_for(a))];
    let (_, pending) = b.store.download_counts(MAX_MESSAGE, &everything)?;
    // `memo` and `large` were read too: nothing is left either way.
    assert_eq!(pending, 0);
    assert!(
        raws_ahead >= raws,
        "mail without attachments downloads whole"
    );

    // The Summary's reading ahead, the same way.
    b.store.save_messages(std::slice::from_ref(memo))?;
    assert!(b.read_ahead(a, memo)?);
    check_row(&b.store.message(&memo.id)?.unwrap());
    assert_eq!(counts(), (raws_ahead, 0));

    // Saving the attachment downloads that file alone, to memory or a file.
    let part = kept.attachments()[0].part;
    assert_eq!(b.attachment(a, &kept, part)?, pdf(TEST_PDF));
    assert_eq!(counts(), (raws_ahead, 1));
    let dir = crate::sys::temp_dir().join(format!("picacho-apart-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir)?;
    let file = dir.join("report.pdf");
    let written = b.attachment_to(a, &kept, part, &file)?;
    assert_eq!(written.size, TEST_PDF as u64);
    assert_eq!(crate::sys::fs::read(&file)?, pdf(TEST_PDF));
    let _ = crate::sys::fs::remove_dir_all(&dir);
    assert_eq!(counts(), (raws_ahead, 2));

    // Opening it downloads it whole, its attachment from its source.
    let opened = b.read(a, &kept)?;
    assert!(!opened.partial);
    assert!(b.store.raw(&kept.id)?.is_some());
    assert_eq!(counts(), (raws_ahead + 1, 2));
    let part = opened
        .attachments()
        .iter()
        .find(|f| f.name == "report.pdf")
        .unwrap()
        .part;
    assert_eq!(b.attachment(a, &opened, part)?, pdf(TEST_PDF));
    assert_eq!(counts(), (raws_ahead + 1, 2));

    // Too large to download whole through the API: its text, as listed,
    // and the attachment one at a time; opened again, the same row.
    let big = Mail {
        size: u32::try_from(api_whole_most(a) + 1).unwrap(),
        partial: false,
        body: crate::manage::model::OptText::NONE,
        html: crate::manage::model::OptText::NONE,
        ..large.clone()
    };
    b.store.save_messages(std::slice::from_ref(&big))?;
    let shown = b.read_from_server(a, &big)?;
    check_row(&shown);
    assert_eq!(b.read_from_server(a, &shown)?.body, shown.body);
    assert_eq!(counts(), (raws_ahead + 1, 2));
    assert_eq!(
        b.attachment(a, &shown, shown.attachments()[0].part)?,
        pdf(TEST_PDF)
    );
    assert_eq!(counts(), (raws_ahead + 1, 3));
    Ok(())
}
