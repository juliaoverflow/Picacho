//! Patch series sent as `git send-email` sends them: the patches `git
//! format-patch` writes (read from its files, or from running it in a
//! repository), numbered `[PATCH v2 1/3]`, each a message of its own sent
//! as written (`Draft::verbatim`), threaded under a cover letter (`0/3`)
//! or the first patch, and that under the message answered, if any.
//!
//! A patch by someone other than the sender starts with their `From:`
//! line, so `git am` keeps them as its author.

use anyhow::{Context as _, Result, bail, ensure};
use mailparse::MailHeaderMap as _;
use std::path::Path;
use std::time::Duration;

use crate::manage::model::Draft;

/// The most patches in a series.
pub const MAX_PATCHES: usize = 300;
/// The most bytes read for a series, from files or from Git.
pub const MAX_BYTES: usize = 32 << 20;
/// How long `git format-patch` may take.
const GIT_TIMEOUT: Duration = Duration::from_secs(60);
/// The most of Git's error output kept to say what went wrong.
const GIT_ERROR_BYTES: usize = 4096;

/// Git's placeholders in the cover letter it writes.
const SUBJECT_HERE: &str = "*** SUBJECT HERE ***";
const BLURB_HERE: &str = "*** BLURB HERE ***";

/// One message `git format-patch` wrote.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Patch {
    /// Who wrote it: its From, decoded ("Ann <ann@example.org>").
    pub author: String,
    /// Its subject without the `[PATCH …]` before it.
    pub title: String,
    /// Everything after its headers: the commit message, `---`, the
    /// diffstat, the diff and Git's signature.
    pub body: String,
    /// Addresses its To and Cc name (`format.to`, `--cc`).
    pub to: Vec<String>,
    pub cc: Vec<String>,
    /// Git's cover letter (`0/N`), not a patch.
    pub cover: bool,
}

/// What `parse` found: the patches, in order, and the cover letter Git
/// wrote, if it did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parsed {
    pub patches: Vec<Patch>,
    pub cover: Option<Patch>,
}

impl Parsed {
    /// The addresses the patches were written for, each once: (To, Cc).
    pub fn recipients(&self) -> (Vec<String>, Vec<String>) {
        let mut seen = std::collections::HashSet::new();
        let mut take = |list: &mut Vec<String>, from: &[String]| {
            for a in from {
                if seen.insert(address_of(a)) {
                    list.push(a.clone());
                }
            }
        };
        let (mut to, mut cc) = (Vec::new(), Vec::new());
        for p in self.cover.iter().chain(&self.patches) {
            take(&mut to, &p.to);
        }
        for p in self.cover.iter().chain(&self.patches) {
            take(&mut cc, &p.cc);
        }
        (to, cc)
    }
    /// The cover letter's subject and text as Git wrote them, its
    /// placeholders taken out; else a short log of the patches.
    pub fn cover_text(&self) -> (String, String) {
        match &self.cover {
            Some(c) => {
                let subject = if c.title.trim() == SUBJECT_HERE {
                    String::new()
                } else {
                    c.title.clone()
                };
                (subject, c.body.replacen(BLURB_HERE, "", 1))
            }
            None => (String::new(), format!("\n\n{}", shortlog(&self.patches))),
        }
    }
}

/// The lines `git shortlog` writes for `patches`: each author with how
/// many, then their titles, authors in order of their name.
pub fn shortlog(patches: &[Patch]) -> String {
    let mut authors: Vec<(String, Vec<&str>)> = Vec::new();
    for p in patches {
        let name = name_of(&p.author);
        match authors.iter_mut().find(|(n, _)| *n == name) {
            Some((_, titles)) => titles.push(&p.title),
            None => authors.push((name, vec![&p.title])),
        }
    }
    authors.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = String::new();
    for (name, titles) in authors {
        out.push_str(&format!("{name} ({}):\n", titles.len()));
        for t in titles {
            out.push_str(&format!("  {t}\n"));
        }
        out.push('\n');
    }
    out
}

/// A From line's name, else its address.
fn name_of(mailbox: &str) -> String {
    match mailparse::addrparse(mailbox)
        .ok()
        .and_then(|l| l.extract_single_info())
    {
        Some(info) => info.display_name.unwrap_or(info.addr),
        None => mailbox.trim().to_owned(),
    }
}

/// A mailbox's address, lowercased, to compare.
fn address_of(mailbox: &str) -> String {
    match mailparse::addrparse(mailbox)
        .ok()
        .and_then(|l| l.extract_single_info())
    {
        Some(info) => info.addr.to_lowercase(),
        None => mailbox.trim().to_lowercase(),
    }
}

/// The line Git starts each message of `--stdout` (an mbox) with:
/// `From <commit> Mon Sep 17 00:00:00 2001`, whatever the commit's date.
fn starts_message(line: &str) -> bool {
    let line = line.trim_end_matches(['\r', '\n']);
    let Some(rest) = line.strip_prefix("From ") else {
        return false;
    };
    let Some((hash, date)) = rest.split_once(' ') else {
        return false;
    };
    matches!(hash.len(), 40 | 64)
        && hash.bytes().all(|b| b.is_ascii_hexdigit())
        && date == "Mon Sep 17 00:00:00 2001"
}

/// The patches in `text`: Git's mbox (`--stdout`, or the files it writes
/// one patch to each), or a single message with its headers.
pub fn parse(text: &str) -> Result<Parsed> {
    let parsed = split(text)?;
    ensure!(!parsed.patches.is_empty(), t!("patch-series-not-a-patch"));
    Ok(parsed)
}

/// `parse`, which may find only a cover letter.
fn split(text: &str) -> Result<Parsed> {
    ensure!(text.len() <= MAX_BYTES, t!("patch-series-too-large"));
    let mut pieces: Vec<&str> = Vec::new();
    let mut start = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if starts_message(line) {
            if let Some(s) = start {
                pieces.push(&text[s..at]);
            }
            start = Some(at + line.len());
        }
        at += line.len();
    }
    match start {
        Some(s) => pieces.push(&text[s..]),
        None if text.trim_start().starts_with("From:")
            || text.trim_start().starts_with("Subject:") =>
        {
            pieces.push(text.trim_start())
        }
        None => bail!(t!("patch-series-not-a-patch")),
    }
    let mut parsed = Parsed::default();
    for piece in pieces {
        let patch = message(piece)?;
        if patch.cover {
            if parsed.cover.is_none() && parsed.patches.is_empty() {
                parsed.cover = Some(patch);
            }
            continue;
        }
        parsed.patches.push(patch);
        ensure!(
            parsed.patches.len() <= MAX_PATCHES,
            t!("patch-series-too-many", most = MAX_PATCHES)
        );
    }
    Ok(parsed)
}

/// One message of Git's.
fn message(text: &str) -> Result<Patch> {
    let mail =
        mailparse::parse_mail(text.as_bytes()).with_context(|| t!("patch-series-not-a-patch"))?;
    let header = |name: &str| mail.headers.get_first_value(name).unwrap_or_default();
    let subject = header("Subject");
    ensure!(!subject.trim().is_empty(), t!("patch-series-not-a-patch"));
    let (numbers, title) = split_subject(&subject);
    let body = mail
        .get_body_raw()
        .with_context(|| t!("patch-series-not-a-patch"))?;
    let body = String::from_utf8(body).map_err(|_| anyhow::anyhow!(t!("patch-series-not-utf8")))?;
    let list = |name: &str| -> Vec<String> {
        mail.headers
            .get_all_values(name)
            .iter()
            .flat_map(|v| split_addresses(v))
            .collect()
    };
    let cover = numbers == Some(0) || title.trim() == SUBJECT_HERE;
    Ok(Patch {
        author: header("From").trim().to_owned(),
        title: title.trim().to_owned(),
        body,
        to: list("To"),
        cc: list("Cc"),
        cover,
    })
}

/// A header's addresses, each as written.
fn split_addresses(value: &str) -> Vec<String> {
    let Ok(list) = mailparse::addrparse(value) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in list.iter() {
        let infos = match entry {
            mailparse::MailAddr::Single(info) => vec![info.clone()],
            mailparse::MailAddr::Group(g) => g.addrs.clone(),
        };
        for info in infos {
            out.push(match info.display_name {
                Some(name) if !name.is_empty() => {
                    if name.contains([',', '"', '<', '>', ';', '\\', '@', ':']) {
                        format!("\"{}\" <{}>", name.replace(['"', '\\'], ""), info.addr)
                    } else {
                        format!("{name} <{}>", info.addr)
                    }
                }
                _ => info.addr,
            });
        }
    }
    out
}

/// A subject's `[…]` groups taken off its start, as `git am` takes them:
/// the patch's number, when one says `n/m`, and the title.
fn split_subject(subject: &str) -> (Option<usize>, &str) {
    let mut rest = subject.trim_start();
    let mut number = None;
    while let Some(inner) = rest.strip_prefix('[') {
        let Some(end) = inner.find(']') else { break };
        let group = &inner[..end];
        if let Some(n) = group
            .split_whitespace()
            .last()
            .and_then(|w| w.split_once('/'))
            .and_then(|(n, _)| n.parse().ok())
        {
            number = Some(n);
        }
        rest = inner[end + 1..].trim_start();
    }
    (number, rest)
}

/// A series as it is sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Series {
    /// What goes in the brackets before the numbers: "PATCH", "RFC PATCH".
    pub prefix: String,
    /// Its version: 1 says none, 2 and on `v2`.
    pub version: u32,
    /// The cover letter's subject and text, sent first as `0/N`.
    pub cover: Option<(String, String)>,
    pub patches: Vec<Patch>,
}

impl Series {
    /// The subjects its messages go with, the cover letter's first: `[PATCH
    /// v2 01/12] Title`, numbers as wide as the count; a lone patch with no
    /// cover letter unnumbered, as Git writes it.
    pub fn subjects(&self) -> Vec<String> {
        let count = self.patches.len();
        let numbered = count > 1 || self.cover.is_some();
        let width = count.to_string().len();
        let mut words: Vec<String> = self.prefix.split_whitespace().map(str::to_owned).collect();
        if self.version > 1 {
            words.push(format!("v{}", self.version));
        }
        let tag = |n: usize| -> String {
            let mut w = words.clone();
            if numbered {
                w.push(format!("{n:0width$}/{count}"));
            }
            if w.is_empty() {
                String::new()
            } else {
                format!("[{}] ", w.join(" "))
            }
        };
        let mut out = Vec::with_capacity(count + 1);
        if let Some((subject, _)) = &self.cover {
            out.push(format!("{}{}", tag(0), subject.trim()));
        }
        for (i, p) in self.patches.iter().enumerate() {
            out.push(format!("{}{}", tag(i + 1), p.title));
        }
        out
    }

    /// The messages to send, in order: each `base` (its account, sender
    /// and recipients) with its subject and text, Message-IDs from
    /// `new_id`, every one after the first answering the first, and the
    /// first answering `answers` (its Message-ID and References), if
    /// given. `sender` is who sends it ("Name <address>").
    pub fn drafts(
        &self,
        base: &Draft,
        sender: &str,
        answers: Option<(&str, &str)>,
        mut new_id: impl FnMut() -> String,
    ) -> Vec<Draft> {
        let sender_address = address_of(sender);
        let sender_name = name_of(sender);
        let mut texts: Vec<String> = Vec::with_capacity(self.patches.len() + 1);
        if let Some((_, text)) = &self.cover {
            texts.push(text.clone());
        }
        for p in &self.patches {
            // Another's patch names them first, for `git am` (as send-email).
            let theirs = !p.author.trim().is_empty()
                && (address_of(&p.author) != sender_address || name_of(&p.author) != sender_name);
            texts.push(if theirs {
                format!("From: {}\n\n{}", p.author.trim(), p.body)
            } else {
                p.body.clone()
            });
        }
        let (mut reply_id, mut references) = match answers {
            Some((id, refs)) => (id.to_owned(), format!("{refs} {id}").trim().to_owned()),
            None => (String::new(), String::new()),
        };
        let mut out = Vec::with_capacity(texts.len());
        for (i, (subject, body)) in self.subjects().into_iter().zip(texts).enumerate() {
            let id = new_id();
            out.push(Draft {
                id: format!("{}-{}", base.id, i),
                subject,
                body,
                formatted: false,
                html: String::new(),
                verbatim: true,
                message_id: id.clone(),
                reply_id: reply_id.clone(),
                references: references.clone(),
                attachments: Vec::new(),
                ..base.clone()
            });
            if i == 0 {
                references = format!("{references} {id}").trim().to_owned();
                reply_id = id;
            }
        }
        out
    }
}

/// Message-IDs chosen for a series' first message, and the one its
/// service sent it with, where that writes its own (Tuta) or might
/// (Proton): the rest of the series answers that one.
static SENT_IDS: std::sync::Mutex<Vec<(String, Option<String>)>> =
    std::sync::Mutex::new(Vec::new());
/// The most Message-IDs `SENT_IDS` keeps.
const SENT_IDS_KEPT: usize = 16;

/// Asks the service sending a message with Message-ID `id` what it sent
/// it with (`sent_id_wanted`, `note_sent_id`).
fn want_sent_id(id: &str) {
    let mut all = SENT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|(kept, _)| kept != id);
    if all.len() >= SENT_IDS_KEPT {
        all.remove(0);
    }
    all.push((id.to_owned(), None));
}

/// Whether the Message-ID a message went with is wanted for `id`.
pub fn sent_id_wanted(id: &str) -> bool {
    let all = SENT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    !id.is_empty() && all.iter().any(|(kept, _)| kept == id)
}

/// The message chosen `id` went with `sent` (`<…@…>`).
pub fn note_sent_id(id: &str, sent: &str) {
    let mut all = SENT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, found)) = all.iter_mut().find(|(kept, _)| kept == id) {
        *found = Some(sent.trim().to_owned());
    }
}

/// The Message-ID the message chosen `id` went with, if its service said
/// it wrote another; forgotten once asked.
fn take_sent_id(id: &str) -> Option<String> {
    let mut all = SENT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    let at = all.iter().position(|(kept, _)| kept == id)?;
    all.remove(at)
        .1
        .filter(|sent| !sent.is_empty() && sent != id)
}

/// `drafts` after the first answering `sent` where they answered `chosen`.
fn rethread(drafts: &mut [Draft], chosen: &str, sent: &str) {
    for d in drafts {
        if d.reply_id == chosen {
            d.reply_id = sent.to_owned();
        }
        d.references = d
            .references
            .split_whitespace()
            .map(|r| if r == chosen { sent } else { r })
            .collect::<Vec<_>>()
            .join(" ");
    }
}

/// Sends `drafts` from `from` on with `send`, in order, stopping at the
/// first that doesn't go: how many have gone, and why it stopped. The
/// first's Message-ID, should its service write another, is what the
/// rest answer (they are changed to say so, for a later try).
pub fn send_from(
    drafts: &mut [Draft],
    from: usize,
    mut send: impl FnMut(&Draft) -> Result<()>,
) -> (usize, Option<anyhow::Error>) {
    for i in from..drafts.len() {
        let first = i == 0 && drafts.len() > 1;
        let chosen = drafts[i].message_id.clone();
        if first {
            want_sent_id(&chosen);
        }
        let sent = send(&drafts[i]);
        let real = if first { take_sent_id(&chosen) } else { None };
        if let Err(e) = sent {
            return (i, Some(e));
        }
        if let Some(real) = real {
            rethread(&mut drafts[1..], &chosen, &real);
        }
    }
    (drafts.len(), None)
}

/// Whether `range` is what `git format-patch` is given: revisions
/// (`origin/main..`, `v1.2..topic`) or a count (`-3`), never other options.
pub fn valid_range(range: &str) -> bool {
    let words: Vec<&str> = range.split_whitespace().collect();
    !words.is_empty()
        && words.len() <= 8
        && words.iter().all(|w| match w.strip_prefix('-') {
            Some(n) => !n.is_empty() && n.len() <= 6 && n.bytes().all(|b| b.is_ascii_digit()),
            None => !w.chars().any(char::is_control),
        })
}

/// `git format-patch --stdout --cover-letter` of `range` in `repository`:
/// Git's mbox, for `parse`.
pub fn from_git(repository: &Path, range: &str) -> Result<String> {
    use std::io::Read as _;
    use std::process::{Command, Stdio};
    ensure!(valid_range(range), t!("patch-series-range-invalid"));
    ensure!(repository.is_dir(), t!("patch-series-not-a-repository"));
    let mut command = Command::new("git");
    command
        // The repository's own settings choose nothing run but Git.
        .args(["-c", "core.fsmonitor=false", "-C"])
        .arg(repository)
        .args(["format-patch", "--stdout", "--cover-letter", "--no-color"])
        .args(range.split_whitespace())
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_PAGER", "cat")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // No console window flashing up.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            anyhow::anyhow!(t!("patch-series-no-git"))
        } else {
            anyhow::Error::new(e).context(t!("patch-series-git-failed"))
        }
    })?;
    let stdout = child.stdout.take().context("no output")?;
    let stderr = child.stderr.take().context("no output")?;
    // Read on threads of their own: Git blocks on a full pipe.
    let out = crate::sys::thread::spawn(move || {
        let mut buf = Vec::new();
        let read = stdout.take(MAX_BYTES as u64 + 1).read_to_end(&mut buf);
        read.map(|_| buf)
    });
    let err = crate::sys::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr.take(GIT_ERROR_BYTES as u64).read_to_end(&mut buf);
        buf
    });
    let deadline = web_time::Instant::now() + GIT_TIMEOUT;
    let stop = |child: &mut std::process::Child| {
        let _ = child.kill();
        let _ = child.wait();
    };
    while !out.is_finished() {
        if web_time::Instant::now() >= deadline {
            stop(&mut child);
            bail!(t!("patch-series-git-too-long"));
        }
        crate::sys::thread::sleep(Duration::from_millis(20));
    }
    let out = out.join().map_err(|_| anyhow::anyhow!("git's output"))??;
    if out.len() > MAX_BYTES {
        stop(&mut child);
        bail!(t!("patch-series-too-large"));
    }
    // Its output closed: it is ending.
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if web_time::Instant::now() >= deadline {
            stop(&mut child);
            bail!(t!("patch-series-git-too-long"));
        }
        crate::sys::thread::sleep(Duration::from_millis(20));
    };
    let err = String::from_utf8_lossy(&err.join().unwrap_or_default()).into_owned();
    if !status.success() {
        let said = err
            .lines()
            .map(str::trim)
            .rfind(|l| !l.is_empty())
            .unwrap_or_default()
            .to_owned();
        bail!(t!("patch-series-git-said", error = said));
    }
    ensure!(out.len() <= MAX_BYTES, t!("patch-series-too-large"));
    ensure!(!out.is_empty(), t!("patch-series-range-empty"));
    String::from_utf8(out).map_err(|_| anyhow::anyhow!(t!("patch-series-not-utf8")))
}

/// The patches in files `git format-patch` wrote, in the order of their
/// names (`0001-…`, `0002-…`); its `0000-cover-letter.patch` is the cover.
pub fn from_files(paths: &[std::path::PathBuf]) -> Result<Parsed> {
    let mut paths = paths.to_vec();
    paths.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    let mut all = Parsed::default();
    let mut total = 0usize;
    for path in &paths {
        let size = crate::sys::fs::metadata(path)
            .with_context(|| t!("patch-series-cant-read", name = file_name(path)))?
            .len() as usize;
        total = total.saturating_add(size);
        ensure!(total <= MAX_BYTES, t!("patch-series-too-large"));
        let bytes = crate::sys::fs::read(path)
            .with_context(|| t!("patch-series-cant-read", name = file_name(path)))?;
        let text = String::from_utf8(bytes).map_err(|_| {
            anyhow::anyhow!(t!("patch-series-file-not-utf8", name = file_name(path)))
        })?;
        let parsed = split(&text)
            .with_context(|| t!("patch-series-file-not-a-patch", name = file_name(path)))?;
        if all.cover.is_none() && all.patches.is_empty() {
            all.cover = parsed.cover;
        }
        all.patches.extend(parsed.patches);
        ensure!(
            all.patches.len() <= MAX_PATCHES,
            t!("patch-series-too-many", most = MAX_PATCHES)
        );
    }
    ensure!(!all.patches.is_empty(), t!("patch-series-not-a-patch"));
    Ok(all)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "patch_series_tests.rs"]
mod tests;
