//! winmail.dat, Mac files and uuencoded text in a message too large to
//! download whole (`large`, `api_parts`): the parts that may hold files
//! are downloaded on their own when the message is opened, and opened as a
//! downloaded message's are (`sync::mime::inside`).
//!
//! A file found is listed with the `section` of the part it's in and a
//! number inside it (`mime::is_nested`), or, for one in the message's
//! text, with `TEXT` for a section. Its bytes come from the part, fetched
//! again.
use super::*;
use crate::sync::mime::{inside, is_nested, mac, tnef};
use std::io::Write as _;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

/// The section of files in the message's text. No service names a part so.
const TEXT: &str = ":text";
/// The largest part opened: as large as `tnef` and `mac` read.
const MOST_PART: usize = tnef::MAX_BYTES;
/// Where the numbers of the parts opened start: past the parts of a text
/// (`TEXT`), and with room below `mime::MAX_LEAVES`.
const OUTER: usize = 1_000;
/// The largest part kept in memory for its next file, and for how long.
const MOST_KEPT: usize = 32 * 1024 * 1024;
const KEEP: Duration = Duration::from_secs(120);

/// The part last downloaded, and the messages opened in this session,
/// whose parts that couldn't be read aren't downloaded each time.
#[derive(Default)]
struct Kept {
    part: Option<(String, Arc<Vec<u8>>, Instant)>,
    tried: std::collections::HashSet<String>,
}
static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(Mutex::default);

/// Lets go of the part kept: at once (the app locked), or
/// (`idle_only`) once it wasn't used for a while.
pub(crate) fn forget(idle_only: bool) {
    let mut kept = KEPT.lock().unwrap();
    if !idle_only || kept.part.as_ref().is_some_and(|p| p.2.elapsed() > KEEP) {
        kept.part = None;
    }
}

/// Bytes gathered up to a limit.
struct Bounded {
    bytes: Vec<u8>,
    most: usize,
}
impl std::io::Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len() + bytes.len() > self.most {
            return Err(std::io::Error::other(t!(
                "manage-large-this-attachment-is-too-large"
            )));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn may_hold(x: &Attachment) -> bool {
    !x.section.is_empty()
        && !is_nested(x.part)
        && x.size <= MOST_PART
        && (tnef::is_tnef_named(&x.mime, &x.name) || mac::wrapped(&x.mime, &x.name))
}

/// `text` as a message of its own, for its uuencoded files.
fn text_message(text: &[u8], charset: &str) -> Vec<u8> {
    let charset = charset.replace(['"', '\r', '\n'], "");
    let mut out = format!(
        "Content-Type: text/plain; charset=\"{charset}\"\r\nContent-Transfer-Encoding: binary\r\n\r\n"
    )
    .into_bytes();
    out.extend_from_slice(text);
    out
}

/// Marks files a message's text was read with (Proton's and Tuta's, given
/// as MIME) as found there.
pub(super) fn text_files(read: &Mail) -> Vec<Attachment> {
    read.attachments()
        .iter()
        .filter(|x| is_nested(x.part) && x.section.is_empty())
        .map(|x| Attachment {
            section: TEXT.into(),
            ..x.clone()
        })
        .collect()
}

/// Whether the AppleDouble header `bytes`, listed as `name`, goes with
/// `file`: both, or the header inside, have its name.
fn heads(bytes: &[u8], name: &str, file: &Attachment) -> bool {
    let Some(inside) = mac::header_name(bytes) else {
        return false;
    };
    let bare = |n: &str| {
        n.trim()
            .trim_start_matches("._")
            .trim_start_matches('%')
            .to_owned()
    };
    !mac::wrapped(&file.mime, &file.name)
        && (bare(name) == bare(&file.name) || inside.is_some_and(|n| bare(&n) == bare(&file.name)))
}

impl Backend {
    /// Row `m`, read from its parts, with the files packed in them listed
    /// in their place, and saved if that changed it. Listed as it came
    /// where they can't be downloaded or read. Callers hold the account's
    /// lock.
    pub(super) fn with_packed_parts(&self, a: &Account, m: Mail) -> Result<Mail> {
        let text = m.html.is_none()
            && !m.attachments().iter().any(|x| x.section == TEXT)
            && m.body
                .as_deref()
                .is_some_and(|b| b.contains("begin ") || b.contains("begin-base64 "));
        if !text && !m.attachments().iter().any(may_hold) {
            return Ok(m);
        }
        {
            let mut kept = KEPT.lock().unwrap();
            if kept.tried.len() >= 10_000 {
                kept.tried.clear();
            }
            if !kept.tried.insert(m.id.clone()) {
                return Ok(m);
            }
        }
        let mut next = m.clone();
        let mut files = Vec::new();
        if text {
            let source = text_message(m.body.as_deref().unwrap_or_default().as_bytes(), "utf-8");
            let read = parse_message(&source, a, &m.id, m.folder, &m.remote_folder, m.uid)?;
            files = text_files(&read);
            if !files.is_empty() {
                next.body = Some(read.body.as_deref().unwrap_or_default().to_owned()).into();
                next.snippet = read.snippet.clone();
            }
        }
        let mut most = inside::Unpacks::default();
        let mut left = large::MAX_DOWNLOAD;
        let listed = m.attachments().to_vec();
        for (i, x) in listed.iter().enumerate() {
            if !may_hold(x) || x.size > left || OUTER + i >= crate::sync::mime::MAX_LEAVES {
                files.push(x.clone());
                continue;
            }
            let bytes = match self.packed_part(a, &m, &x.section, &x.encoding) {
                Ok(bytes) => bytes,
                Err(e) => {
                    eprintln!("Picacho: a packed attachment wasn't opened: {e:#}");
                    // Asked for again the next time it's opened.
                    KEPT.lock().unwrap().tried.remove(&m.id);
                    files.push(x.clone());
                    continue;
                }
            };
            left = left.saturating_sub(bytes.len());
            // RFC 1740: the header comes next to the file.
            let beside = [i.checked_sub(1), Some(i + 1)];
            if beside
                .into_iter()
                .flatten()
                .filter_map(|at| listed.get(at))
                .any(|file| heads(&bytes, &x.name, file))
            {
                continue;
            }
            let inline = (*next.inline).clone();
            let Some(opened) = inside::read_alone(&bytes, OUTER + i, inline, &mut most) else {
                files.push(x.clone());
                continue;
            };
            files.extend(opened.files.into_iter().map(|f| Attachment {
                name: match f.name.as_str() {
                    "attachment" if mac::wrapped(&x.mime, &x.name) => mac::without_hqx(&x.name),
                    _ => f.name,
                },
                section: x.section.clone(),
                encoding: x.encoding.clone(),
                ..f
            }));
            if opened.keep_part {
                files.push(x.clone());
            }
            if opened.inline.bytes() > next.inline.bytes() {
                next.inline = Arc::new(opened.inline);
            }
            let has_text =
                next.html.is_some() || next.body.as_deref().is_some_and(|b| !b.trim().is_empty());
            if !has_text && (opened.html.is_some() || !opened.body.trim().is_empty()) {
                let body = match &opened.html {
                    Some(html) if opened.body.trim().is_empty() => html_to_text(html),
                    _ => opened.body,
                };
                next.snippet = snippet(&body);
                next.body = Some(body).into();
                next.html = opened.html.into();
            }
        }
        next.has_attachments = !files.is_empty();
        next.set_attachments(files);
        self.store.save_messages(std::slice::from_ref(&next))?;
        Ok(next)
    }

    /// Attachment `x` of `m`, downloaded apart from its message: by itself,
    /// or out of the part it's packed in. Callers hold the account's lock.
    pub(super) fn attachment_apart(
        &self,
        a: &Account,
        m: &Mail,
        x: &Attachment,
    ) -> Result<Vec<u8>> {
        if is_nested(x.part) {
            let missing = || anyhow::anyhow!(t!("manage-backend-attachment-not-found"));
            if x.section == TEXT {
                let source = self.text_apart(a, m)?;
                return crate::sync::mime::part_bytes(&mailparse::parse_mail(&source)?, x.part);
            }
            let bytes = self.packed_part(a, m, &x.section, &x.encoding)?;
            return inside::bytes_alone(&bytes, x.part).ok_or_else(missing);
        }
        if a.provider == Provider::Proton {
            return self.proton_attachment(a, m, &x.section);
        }
        if a.tuta() {
            return self.tuta_attachment(a, m, &x.section);
        }
        if a.provider == Provider::Jmap {
            return self.jmap_attachment(a, x);
        }
        if a.native_api() || a.ews() {
            return self.api_attachment(a, m, x);
        }
        self.with_imap(a, |c| {
            let (_, m) = &c.here(m)?;
            self.fetch_attachment(c, m, x)
        })
    }

    /// Part `section` of `m`, decoded, if it's no larger than is opened.
    fn packed_part(
        &self,
        a: &Account,
        m: &Mail,
        section: &str,
        encoding: &str,
    ) -> Result<Arc<Vec<u8>>> {
        let key = format!("{}\n{section}", m.id);
        {
            let mut kept = KEPT.lock().unwrap();
            if let Some((k, bytes, used)) = &mut kept.part
                && *k == key
            {
                *used = Instant::now();
                return Ok(bytes.clone());
            }
        }
        // Its own size isn't known any more: fetched in pieces, up to the
        // limit, where the protocol can.
        let part = Attachment {
            name: "attachment".into(),
            size: MOST_PART,
            mime: "application/octet-stream".into(),
            part: 0,
            section: section.into(),
            encoding: encoding.into(),
        };
        let mut out = Bounded {
            bytes: Vec::new(),
            most: MOST_PART,
        };
        if a.provider == Provider::Proton || a.tuta() {
            out.write_all(&self.attachment_apart(a, m, &part)?)?;
        } else if a.provider == Provider::Jmap {
            self.jmap_attachment_into(a, &part, &mut out)?;
        } else if a.native_api() || a.ews() {
            self.api_attachment_into(a, m, &part, &mut out)?;
        } else {
            self.with_imap(a, |c| {
                let (_, m) = &c.here(m)?;
                self.fetch_attachment_into(c, m, &part, &mut out)
            })?;
        }
        let bytes = Arc::new(out.bytes);
        if bytes.len() <= MOST_KEPT {
            KEPT.lock().unwrap().part = Some((key, bytes.clone(), Instant::now()));
        }
        Ok(bytes)
    }

    /// `m`'s text as it was read apart from its attachments, as MIME.
    fn text_apart(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        if a.provider == Provider::Proton {
            return self.proton_text(a, m);
        }
        if a.tuta() {
            return self.tuta_text(a, m);
        }
        let text = if a.provider == Provider::Jmap {
            self.jmap_text(a, m)?
        } else if a.native_api() || a.ews() {
            self.read_api_parts(a, m)?.text.unwrap_or_default()
        } else {
            self.with_imap(a, |c| self.imap_text(c, m))?
        };
        Ok(text_message(text.as_bytes(), "utf-8"))
    }
}

#[cfg(test)]
#[path = "packed_parts_tests.rs"]
mod tests;
