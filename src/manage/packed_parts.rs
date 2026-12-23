//! winmail.dat, Mac files and uuencoded text in a message too large to
//! download whole (`large`, `api_parts`): the parts that may hold files
//! are downloaded on their own when the message is opened, up to
//! `MOST_UNASKED`, and opened as a downloaded message's are
//! (`sync::mime::inside`). A larger one is listed as it came until it's
//! opened itself (`open_packed`).
//!
//! A part tried is numbered from `OUTER` on, and its files by that number:
//! it isn't downloaded again to be listed, in this session or another, and
//! no two parts' files are numbered alike.
//!
//! A file found is listed with the `section` of the part it's in and a
//! number inside it (`mime::is_nested`), or, for one in the message's
//! text, with `TEXT` for a section. Its bytes come from the part, fetched
//! again.
use super::*;
use crate::sync::mime::{MAX_LEAVES, inside, is_nested, mac, outer_part, tnef};
use std::io::Write as _;
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

/// The section of files in the message's text. No service names a part so.
const TEXT: &str = ":text";
/// The largest part opened: as large as `tnef` and `mac` read.
const MOST_PART: usize = tnef::MAX_BYTES;
/// The most downloaded to list one message's files without being asked.
const MOST_UNASKED: usize = 25 * 1024 * 1024;
/// Where the numbers of the parts opened start: past the parts of a text
/// (`TEXT`), and below those listed as they came (from 10 000).
const OUTER: usize = 1_000;
/// The largest part kept in memory for its next file, and for how long.
const MOST_KEPT: usize = 32 * 1024 * 1024;
const KEEP: Duration = Duration::from_secs(120);

/// The part last downloaded, by its message and section, and when it was
/// last used.
type Kept = (String, Arc<Vec<u8>>, Instant);
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

/// Lets go of the part kept: at once (the app locked), or
/// (`idle_only`) once it wasn't used for a while.
pub(crate) fn forget(idle_only: bool) {
    let mut kept = KEPT.lock().unwrap();
    if !idle_only || kept.as_ref().is_some_and(|p| p.2.elapsed() > KEEP) {
        *kept = None;
    }
}

/// Bytes gathered up to a limit.
struct Bounded {
    bytes: Vec<u8>,
    most: usize,
    /// There was more.
    full: bool,
}
impl std::io::Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len() + bytes.len() > self.most {
            self.full = true;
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

/// Whether part `x` of a message may hold files of its own.
fn may_hold(x: &Attachment) -> bool {
    !x.section.is_empty()
        && !is_nested(x.part)
        && x.size <= MOST_PART
        && (tnef::is_tnef_named(&x.mime, &x.name) || mac::wrapped(&x.mime, &x.name))
}

/// The number of a part tried, itself or that of a file in it.
fn tried(x: &Attachment) -> Option<usize> {
    let outer = outer_part(x.part);
    (!x.section.is_empty() && (OUTER..MAX_LEAVES).contains(&outer)).then_some(outer)
}

fn unpacks(m: &Mail) -> inside::Unpacks {
    let nested = m.attachments().iter().filter(|x| is_nested(x.part));
    inside::Unpacks::after(nested.count())
}

/// Whether `listed` has the files found in `section` already.
fn opened_already(listed: &[Attachment], section: &str) -> bool {
    listed
        .iter()
        .any(|x| is_nested(x.part) && x.section == section)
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
    /// where they can't be downloaded or read, or are too large to be
    /// downloaded unasked. Callers don't hold the account's lock: other
    /// work goes on meanwhile.
    pub(super) fn with_packed_parts(&self, a: &Account, m: Mail) -> Result<Mail> {
        let mut next = m.clone();
        let mut changed = false;
        if m.html.is_none()
            && !m.attachments().iter().any(|x| x.section == TEXT)
            && let Some(body) = m
                .body
                .as_deref()
                .filter(|b| b.contains("begin ") || b.contains("begin-base64 "))
        {
            let source = text_message(body.as_bytes(), "utf-8");
            let read = parse_message(&source, a, &m.id, m.folder, &m.remote_folder, m.uid)?;
            let mut files = text_files(&read);
            if !files.is_empty() {
                next.body = Some(read.body.as_deref().unwrap_or_default().to_owned()).into();
                next.snippet = read.snippet.clone();
                files.extend(m.attachments().iter().cloned());
                next.set_attachments(files);
                changed = true;
            }
        }
        let mut left = MOST_UNASKED;
        let mut most = unpacks(&next);
        for x in m.attachments().iter().filter(|x| may_hold(x)) {
            if tried(x).is_none() && !opened_already(m.attachments(), &x.section) && x.size <= left
            {
                match self.open_part(a, &mut next, x, &mut left, &mut most) {
                    Ok(()) => changed = true,
                    // Listed as it came, and tried again the next time.
                    Err(e) => eprintln!("Picacho: a packed attachment wasn't opened: {e:#}"),
                }
            }
        }
        if !changed {
            return Ok(m);
        }
        self.keep_listing(next)
    }

    /// `m` with the files in its attachment `part` listed in its place, for
    /// a part too large to be opened unasked; `None` where it isn't one, or
    /// holds none that can be read.
    pub fn open_packed(&self, a: &Account, m: &Mail, part: usize) -> Result<Option<Mail>> {
        let _route = crate::sync::proxy::scope(&a.id);
        let mut next = self.store.message(&m.id)?.unwrap_or_else(|| m.clone());
        let listed = next.attachments().to_vec();
        let Some(x) = listed
            .iter()
            .find(|x| x.part == part)
            .filter(|x| may_hold(x) && !opened_already(&listed, &x.section))
        else {
            return Ok(None);
        };
        if self.store.has_raw(&m.id)? {
            return Ok(None);
        }
        let mut most = unpacks(&next);
        self.open_part(a, &mut next, x, &mut { MOST_PART }, &mut most)?;
        // Something else is listed for it, or nothing (a file's header).
        let found = opened_already(next.attachments(), &x.section)
            || next.attachments().len() < listed.len();
        if !found {
            return Ok(None);
        }
        Ok(Some(self.keep_listing(next)?))
    }

    /// Saves `next`'s files and text, its marks and folder as they are now.
    fn keep_listing(&self, mut next: Mail) -> Result<Mail> {
        next.has_attachments = !next.attachments().is_empty();
        Ok(self.store.refresh_message(&next)?.unwrap_or(next))
    }

    /// Downloads part `x` of `next`, at most `left` bytes, and lists what
    /// it holds in its place, or that it was tried. An error where it
    /// can't be downloaded now.
    fn open_part(
        &self,
        a: &Account,
        next: &mut Mail,
        x: &Attachment,
        left: &mut usize,
        most: &mut inside::Unpacks,
    ) -> Result<()> {
        let listed = next.attachments().to_vec();
        let outer = listed
            .iter()
            .filter_map(tried)
            .max()
            .map_or(OUTER, |n| n + 1);
        let at = listed
            .iter()
            .position(|l| l.part == x.part)
            .filter(|_| outer < MAX_LEAVES)
            .with_context(|| t!("manage-backend-attachment-not-found"))?;
        let mut files = listed.clone();
        // Tried: what it's numbered says so.
        files[at].part = outer;
        let Some(bytes) = self.packed_part(a, next, x, *left)? else {
            // Larger than it said.
            *left = 0;
            next.set_attachments(files);
            return Ok(());
        };
        *left -= bytes.len().min(*left);
        // RFC 1740: the header comes next to the file.
        let beside = [at.checked_sub(1), Some(at + 1)];
        let is_header = beside
            .into_iter()
            .flatten()
            .filter_map(|at| listed.get(at))
            .any(|file| heads(&bytes, &x.name, file));
        if is_header {
            files.remove(at);
            next.set_attachments(files);
            return Ok(());
        }
        let inline = (*next.inline).clone();
        let Some(opened) = inside::read_alone(&bytes, outer, inline, most) else {
            next.set_attachments(files);
            return Ok(());
        };
        let found = opened.files.into_iter().map(|f| Attachment {
            name: match f.name.as_str() {
                "attachment" if mac::wrapped(&x.mime, &x.name) => mac::without_hqx(&x.name),
                _ => f.name,
            },
            section: x.section.clone(),
            encoding: x.encoding.clone(),
            ..f
        });
        let end = if opened.keep_part { at } else { at + 1 };
        files.splice(at..end, found);
        next.set_attachments(files);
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
        Ok(())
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
            let bytes = self.packed_part(a, m, x, MOST_PART)?;
            return bytes
                .and_then(|bytes| inside::bytes_alone(&bytes, x.part))
                .ok_or_else(missing);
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

    /// The part of `m` that `x` is or is in, decoded; `None` where it's
    /// larger than `most`.
    fn packed_part(
        &self,
        a: &Account,
        m: &Mail,
        x: &Attachment,
        most: usize,
    ) -> Result<Option<Arc<Vec<u8>>>> {
        let key = format!("{}\n{}", m.id, x.section);
        if let Some((k, bytes, used)) = KEPT.lock().unwrap().as_mut()
            && *k == key
        {
            *used = Instant::now();
            return Ok((bytes.len() <= most).then(|| bytes.clone()));
        }
        // Its own size isn't known any more: fetched in pieces, up to the
        // limit, where the protocol can.
        let part = Attachment {
            name: "attachment".into(),
            size: MOST_PART,
            mime: "application/octet-stream".into(),
            part: 0,
            section: x.section.clone(),
            encoding: x.encoding.clone(),
        };
        let mut out = Bounded {
            bytes: Vec::new(),
            most,
            full: false,
        };
        let fetched = if a.provider == Provider::Proton || a.tuta() {
            self.attachment_apart(a, m, &part)
                .and_then(|bytes| Ok(out.write_all(&bytes)?))
        } else if a.provider == Provider::Jmap {
            self.jmap_attachment_into(a, &part, &mut out).map(|_| ())
        } else if a.native_api() || a.ews() {
            self.api_attachment_into(a, m, &part, &mut out).map(|_| ())
        } else {
            self.with_imap(a, |c| {
                let (_, m) = &c.here(m)?;
                self.fetch_attachment_into(c, m, &part, &mut out)
            })
            .map(|_| ())
        };
        if out.full {
            return Ok(None);
        }
        fetched?;
        let bytes = Arc::new(out.bytes);
        if bytes.len() <= MOST_KEPT {
            *KEPT.lock().unwrap() = Some((key, bytes.clone(), Instant::now()));
        }
        Ok(Some(bytes))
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
