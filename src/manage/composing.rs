//! Application-wide composing preferences, saved as one Store preference.
use crate::i18n::dates::Local as _;
use serde::{Deserialize, Serialize};

/// Where a reply to the open message is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyPlacement {
    /// Below the message in the reader, like a conversation.
    #[default]
    Inline,
    /// In a compose window of its own.
    Window,
}

/// Where new messages open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComposeOpen {
    /// A panel floating over the lower right of the main window.
    #[default]
    Floating,
    /// Filling the main window.
    Maximized,
    /// A separate window.
    Window,
}

/// Where a reply is written: above the quoted message (top-posting) or
/// below it (bottom-posting, as many mailing lists ask).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyStyle {
    #[default]
    AboveQuote,
    BelowQuote,
}

/// Where the signature goes in a reply or forward written above the quoted
/// or forwarded message. Replies written below the quote are always signed
/// below what was written, at the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignaturePlacement {
    /// Below what was written, above the quote.
    #[default]
    AboveQuote,
    /// At the very end, below the quote.
    BelowQuote,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ComposeOptions {
    pub reply_placement: ReplyPlacement,
    pub open_in: ComposeOpen,
    /// New messages start formatted (bold, lists, links…) rather than plain.
    pub formatted: bool,
    /// The reader's Reply button answers everyone.
    pub default_reply_all: bool,
    /// Replies and forwards include the original message.
    pub quote_original: bool,
    pub signature: String,
    /// Signatures of particular mailboxes and sending addresses, in place
    /// of `signature`: by account id, or by an address (lowercase) the
    /// account sends as. Written in Markdown, so formatted messages show
    /// them formatted (bold, links, pictures by address), or in HTML
    /// (`is_html`), which formatted messages send as written.
    pub account_signatures: std::collections::BTreeMap<String, String>,
    /// Reusable messages (canned responses), inserted from the composer.
    pub templates: Vec<Template>,
    /// Reusable bits of text, put where the caret is.
    pub snippets: Vec<Snippet>,
    /// Add the signature to replies and forwards, not only new messages.
    pub signature_on_replies: bool,
    /// Replies are written above the quoted message, or below it.
    pub reply_style: ReplyStyle,
    /// Where the signature goes in what is written above a quote.
    pub signature_placement: SignaturePlacement,
    /// The signature follows a "-- " line (RFC 3676 §4.3), which lets
    /// mail apps tell it from the message (and leave it out of quotes).
    pub signature_delimiter: bool,
    /// Seconds a sent message waits, with an Undo, before it leaves. 0 sends
    /// at once.
    pub undo_send_seconds: u32,
    /// Ask before sending a message that mentions an attachment without one.
    pub attachment_reminder: bool,
    /// Ask before sending a message without a subject.
    pub warn_empty_subject: bool,
    /// Ask before sending to anyone outside the organization: addresses
    /// not at `internal_domains`, or, with none set, not at the sending
    /// address's domain (never for public services like Gmail).
    pub warn_external_recipients: bool,
    /// The organization's domains (lowercase ASCII, as
    /// `send_checks::parse_domains` keeps them); their subdomains count.
    pub internal_domains: Vec<String>,
    /// Ask before a reply goes to this many people or more (a Reply All
    /// to a crowd); 0 never asks.
    pub confirm_reply_to: u32,
    /// Pasting copied rich text keeps its formatting; otherwise it pastes as
    /// plain text. Either way the composer offers the other just after.
    pub paste_formatted: bool,
    /// The formatted composer underlines words spelled wrong.
    pub spellcheck: bool,
    /// Markdown typed in the formatted composer formats as it is typed:
    /// "- " starts a list, "> " a quote, `**bold**` is bold.
    pub markdown_shortcuts: bool,
    /// How large pictures attached to new messages are sent (each
    /// message can choose otherwise).
    pub image_size: ImageSize,
    /// Pictures are sent without their metadata (where a photo was taken,
    /// the camera, comments), even those not made smaller.
    pub strip_picture_details: bool,
    /// Where attachments too large to send go instead, shared as links.
    pub cloud: CloudStorage,
    /// Code blocks in formatted messages are sent colored by language, in
    /// a box of `code_theme`'s colors.
    pub highlight_code: bool,
    pub code_theme: crate::manage::typeset::CodeTheme,
    /// LaTeX math in formatted messages (`$…$`, `$$…$$`, `\(…\)`,
    /// `\[…\]`) is sent drawn as pictures.
    pub render_math: bool,
    /// The format, signature and encryption chosen otherwise for
    /// particular recipients, domains and senders, in order: for each
    /// recipient the first rule that says something decides
    /// (`compose_rules`). Entries that can't be read are left out, not
    /// the whole preference.
    #[serde(deserialize_with = "crate::manage::compose_rules::deserialize_rules")]
    pub recipient_rules: Vec<crate::manage::compose_rules::ComposeRule>,
}

/// How large attached pictures (photos) are sent: as they are, or made
/// smaller first, their longest side at most this many pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageSize {
    Actual,
    #[default]
    Large,
    Medium,
    Small,
}

impl ImageSize {
    pub const ALL: [ImageSize; 4] = [
        ImageSize::Actual,
        ImageSize::Large,
        ImageSize::Medium,
        ImageSize::Small,
    ];
    /// The longest side a picture is sent at, `None` for as it is.
    pub fn max_side(self) -> Option<u32> {
        match self {
            ImageSize::Actual => None,
            ImageSize::Large => Some(2048),
            ImageSize::Medium => Some(1280),
            ImageSize::Small => Some(640),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            ImageSize::Actual => t!("manage-composing-image-size-actual"),
            ImageSize::Large => t!("manage-composing-image-size-large"),
            ImageSize::Medium => t!("manage-composing-image-size-medium"),
            ImageSize::Small => t!("manage-composing-image-size-small"),
        }
    }
}

/// The kind of storage large attachments are shared from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloudKind {
    /// None set up.
    #[default]
    None,
    /// A Nextcloud (or ownCloud) server: files go to its WebDAV, and it
    /// makes each a public link.
    Nextcloud,
    /// Any WebDAV folder; links are its files' addresses under
    /// `public_url` (a folder the web server shows), or their own.
    WebDav,
    /// The Google Drive of a Gmail account (`account`), signed in to as it
    /// is, with access to the files Picacho puts there.
    GoogleDrive,
    /// The OneDrive of an Outlook account using Microsoft Graph.
    OneDrive,
    /// A Dropbox, connected in the browser (Picacho's own registration
    /// with Dropbox); its refresh token is in the keychain.
    Dropbox,
    /// A bucket of Amazon S3 or any service speaking its API (Cloudflare
    /// R2, Backblaze B2, Wasabi, MinIO, Ceph…): `url` its endpoint, `user`
    /// the access key's id, the secret key in the keychain. Links are
    /// signed (they work for at most a week) unless `public_url` says
    /// where the bucket is seen publicly.
    S3,
    /// iCloud Drive: Picacho's own folder in it where the app is signed
    /// with its iCloud container (macOS, iPhone and iPad), else, on a Mac,
    /// the iCloud Drive folder itself; iCloud makes the links.
    ICloudDrive,
    /// The Proton Drive of a Proton account (`account`), over its own
    /// session: files encrypted here, shared with public links.
    ProtonDrive,
    /// The Tuta Drive of a Tuta account (`account`), over its own session:
    /// files encrypted here, shared with public links that can need a
    /// password (`link_password`).
    TutaDrive,
}

impl CloudKind {
    /// Storage reached through a mail account's own sign-in.
    pub fn uses_account(self) -> bool {
        matches!(
            self,
            CloudKind::GoogleDrive
                | CloudKind::OneDrive
                | CloudKind::ProtonDrive
                | CloudKind::TutaDrive
        )
    }
    /// Storage signed in to with an address, a user name and a password
    /// (or access key) typed in Settings.
    pub fn uses_password(self) -> bool {
        matches!(
            self,
            CloudKind::Nextcloud | CloudKind::WebDav | CloudKind::S3
        )
    }
    /// The storage's name, where it is a service's.
    pub fn service_name(self) -> Option<&'static str> {
        match self {
            CloudKind::GoogleDrive => Some("Google Drive"),
            CloudKind::OneDrive => Some("OneDrive"),
            CloudKind::Dropbox => Some("Dropbox"),
            CloudKind::ICloudDrive => Some("iCloud Drive"),
            CloudKind::ProtonDrive => Some("Proton Drive"),
            CloudKind::TutaDrive => Some("Tuta Drive"),
            _ => None,
        }
    }
    /// Whether this device can use it: iCloud Drive is Apple's, and the
    /// organization's policy may allow only some storages, or none
    /// (`manage::policy`). Tuta Drive needs a build that offers Tuta.
    pub fn available_here(self) -> bool {
        (self != CloudKind::ICloudDrive || cfg!(any(target_os = "macos", target_os = "ios")))
            && (self != CloudKind::TutaDrive || crate::sync::tuta::available())
            && crate::manage::policy::current().cloud_allowed(self)
    }
}

/// Where attachments too large for the outgoing server go, shared as
/// links in the message instead, once set up. The password is in the keychain
/// (`outgoing::CLOUD_SECRET`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CloudStorage {
    pub kind: CloudKind,
    /// Nextcloud: the server's address. WebDAV: the folder's address.
    pub url: String,
    pub user: String,
    /// The folder files go in, inside the storage.
    pub folder: String,
    /// WebDAV: the address the folder's files are seen at publicly, if
    /// not their WebDAV address.
    pub public_url: String,
    /// Days a Nextcloud, OneDrive, Dropbox, Proton Drive or Tuta Drive
    /// link works for; 0 for no end (Proton Drive: at most 90). S3's signed
    /// links: at most 7 (0 is 7).
    pub expire_days: u32,
    /// Google Drive, OneDrive, Proton Drive and Tuta Drive: the mail
    /// account (its id) whose storage it is.
    pub account: String,
    /// Tuta Drive: links need the password kept in the keychain
    /// (`outgoing::CLOUD_LINK_SECRET`).
    pub link_password: bool,
    /// S3: the bucket.
    pub bucket: String,
    /// S3: the region requests are signed for; empty to tell it from the
    /// endpoint (AWS's, R2's), else `us-east-1`.
    pub region: String,
}

impl CloudStorage {
    pub fn configured(&self) -> bool {
        match self.kind {
            CloudKind::None => false,
            k if k.uses_account() => !self.account.is_empty(),
            // Connected: the Dropbox account's name is kept.
            CloudKind::Dropbox => !self.user.trim().is_empty(),
            CloudKind::ICloudDrive => true,
            CloudKind::S3 => !self.url.trim().is_empty() && !self.bucket.trim().is_empty(),
            _ => !self.url.trim().is_empty(),
        }
    }
    /// Where large files go, as Settings and the composer name it: the
    /// service (with the account), the bucket, or the server.
    pub fn host_label(&self, account_email: impl FnOnce(&str) -> Option<String>) -> String {
        let server = || {
            let text = self.url.trim();
            url::Url::parse(text)
                .ok()
                .and_then(|u| u.host_str().map(str::to_owned))
                .unwrap_or_else(|| text.to_owned())
        };
        match self.kind {
            k if k.uses_account() => {
                let name = k.service_name().unwrap_or_default();
                match account_email(&self.account) {
                    Some(email) if !email.is_empty() => format!("{name} ({email})"),
                    _ => name.to_owned(),
                }
            }
            CloudKind::Dropbox if !self.user.trim().is_empty() => {
                format!("Dropbox ({})", self.user.trim())
            }
            CloudKind::S3 => format!("{} ({})", self.bucket.trim(), server()),
            k => k.service_name().map(str::to_owned).unwrap_or_else(server),
        }
    }
}

/// A reusable bit of text (Markdown), put where the caret is from the "/"
/// menu or the templates menu, its placeholders filled in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snippet {
    pub name: String,
    pub body: String,
}

impl Default for ComposeOptions {
    fn default() -> Self {
        Self {
            reply_placement: ReplyPlacement::Inline,
            open_in: ComposeOpen::Floating,
            formatted: true,
            default_reply_all: false,
            quote_original: true,
            signature: String::new(),
            account_signatures: Default::default(),
            templates: Vec::new(),
            snippets: Vec::new(),
            signature_on_replies: true,
            reply_style: ReplyStyle::AboveQuote,
            signature_placement: SignaturePlacement::AboveQuote,
            signature_delimiter: true,
            undo_send_seconds: 5,
            attachment_reminder: true,
            warn_empty_subject: true,
            warn_external_recipients: false,
            internal_domains: Vec::new(),
            confirm_reply_to: 10,
            paste_formatted: false,
            spellcheck: true,
            markdown_shortcuts: true,
            image_size: ImageSize::Large,
            strip_picture_details: true,
            cloud: CloudStorage::default(),
            highlight_code: true,
            code_theme: crate::manage::typeset::CodeTheme::default(),
            // `$` is common in mail (prices): math only when asked for.
            render_math: false,
            recipient_rules: Vec::new(),
        }
    }
}

impl ComposeOptions {
    /// How formatted messages' code and math are sent.
    pub fn typeset(&self) -> crate::manage::typeset::Options {
        crate::manage::typeset::Options {
            highlight: self.highlight_code,
            theme: self.code_theme,
            math: self.render_math,
        }
    }
}

pub const PREFERENCE: &str = "compose_options";

/// A signature as it goes in a draft: the text the body shows, and for an
/// HTML signature its HTML, which formatted messages send in its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signature {
    pub text: String,
    pub html: String,
}
impl Signature {
    /// A signature as written in Settings: HTML when it is (`is_html`),
    /// otherwise Markdown (or plain text), as the body shows it.
    pub fn from_setting(written: &str) -> Self {
        let written = written.trim();
        if is_html(written) {
            Self {
                text: signature_text(written),
                html: written.to_owned(),
            }
        } else {
            Self {
                text: written.to_owned(),
                html: String::new(),
            }
        }
    }
    /// What the body gets for it: the `-- ` line (RFC 3676 §4.3), when
    /// `delimited`, and the text, after a blank line; nothing for no
    /// signature.
    pub fn block(&self, delimited: bool) -> String {
        if self.text.is_empty() {
            String::new()
        } else {
            format!("\n\n{}", self.part(delimited))
        }
    }
    /// The signature as a part of the body: its text, after the `-- `
    /// line when `delimited`.
    pub fn part(&self, delimited: bool) -> String {
        if delimited {
            format!("{DELIMITER}{}", self.text)
        } else {
            self.text.clone()
        }
    }
}

/// A part of a new message's body, in the order the body has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// Where the writer writes, with any text already written in (a
    /// suggested reply).
    Written(String),
    /// The quoted message, or the forwarded one with its header, starting
    /// at its first line.
    Quote(String),
    /// The signature.
    Signature,
}

/// The parts of an answer's body, in order: what is written, the
/// signature and the quote (`quote` empty for none), as `options` place
/// them. Forwards are always written above the forwarded message.
pub fn arrange(
    options: &ComposeOptions,
    written: String,
    quote: String,
    signed: bool,
    forward: bool,
) -> Vec<Part> {
    let quote = (!quote.is_empty()).then_some(Part::Quote(quote));
    let signature = signed.then_some(Part::Signature);
    let written = Some(Part::Written(written));
    let order = if quote.is_none() {
        [written, signature, None]
    } else if options.writes_below_quote(forward) {
        [quote, written, signature]
    } else if options.signature_below_quote(forward) {
        [written, quote, signature]
    } else {
        [written, signature, quote]
    };
    order.into_iter().flatten().collect()
}

/// The text (or Markdown) of `parts`, a blank line between each.
pub fn render_parts(parts: &[Part], signature: &Signature, delimited: bool) -> String {
    parts
        .iter()
        .map(|p| match p {
            Part::Written(text) | Part::Quote(text) => text.clone(),
            Part::Signature => signature.part(delimited),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Where the writer writes in `body`: after a reply's quote when the body
/// starts with one (written below the quote), past the blank line after
/// it; otherwise at the start.
pub fn writing_offset(body: &str) -> usize {
    let mut lines = body.split_inclusive('\n').peekable();
    let Some(first) = lines.next() else { return 0 };
    if !introduces_quote(first) {
        return 0;
    }
    let mut at = first.len();
    let mut quoted = false;
    while let Some(line) = lines.next_if(|l| l.starts_with('>')) {
        at += line.len();
        quoted = true;
    }
    if !quoted {
        return 0;
    }
    // The blank line between the quote and what is written below it.
    if let Some(blank) = lines.next_if(|l| l.trim_end_matches(['\r', '\n']).is_empty()) {
        at += blank.len();
    }
    at.min(body.len())
}

/// The part of `body` the writer wrote: from `writing_offset` to the
/// signature's `-- ` line, a quote or a forwarded message after it, or the
/// end.
#[cfg(test)]
pub fn written_range(body: &str) -> std::ops::Range<usize> {
    written_range_signed(body, "")
}

/// `written_range`, stopping too at `signature` (the draft's signature
/// text), where it is in the body without its `-- ` line.
pub fn written_range_signed(body: &str, signature: &str) -> std::ops::Range<usize> {
    let start = writing_offset(body);
    let mut end = body.len();
    let mut offset = start;
    for line in body[start..].split_inclusive('\n') {
        let text = line.trim_end_matches(['\n', '\r']);
        if text == DELIMITER.trim_end_matches('\n')
            || introduces_quote(text)
            || starts_forward(text)
        {
            end = offset;
            break;
        }
        offset += line.len();
    }
    if let Some(at) = signature_text_at(&body[start..end], signature) {
        end = start + at;
    }
    start..end
}

/// Where `signature` (its text, not empty) starts in `body` as lines of
/// their own, after a blank line or at the start: the first such.
pub fn signature_text_at(body: &str, signature: &str) -> Option<usize> {
    let signature = signature.trim();
    if signature.is_empty() {
        return None;
    }
    body.match_indices(signature).map(|(i, _)| i).find(|&i| {
        let before = &body[..i];
        let after = &body[i + signature.len()..];
        (before.trim().is_empty() || before.ends_with("\n\n"))
            && (after.is_empty() || after.starts_with('\n'))
    })
}

/// The line that starts a signature (RFC 3676 §4.3).
pub const DELIMITER: &str = "-- \n";

/// Whether a signature is written in HTML rather than Markdown: it starts
/// and ends with a tag, and has an element's end, a line break or a
/// picture (so an address in angle brackets isn't taken for HTML).
pub fn is_html(signature: &str) -> bool {
    let s = signature.trim();
    let lower = s.to_ascii_lowercase();
    s.starts_with('<')
        && s.ends_with('>')
        && (lower.contains("</")
            || lower.contains("<br")
            || lower.contains("<img")
            || lower.contains("<hr"))
}

/// An HTML signature's text, for the body and the plain-text version.
pub fn signature_text(html: &str) -> String {
    let text = crate::sync::mime::html_to_text(html);
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    // Blank lines at either end, and runs of them, come from block
    // elements; one is kept between paragraphs.
    let mut out: Vec<&str> = Vec::new();
    for line in lines {
        if line.trim().is_empty() && out.last().is_none_or(|l| l.trim().is_empty()) {
            continue;
        }
        out.push(line);
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// `body` with signature `old` (a `Signature::block`) swapped for `new`,
/// after the sender changed: where `old` is in the body unchanged, it is
/// replaced; where there was none, `new` goes above the quoted or
/// forwarded message (`below_quote` false), or at the end. `None` when the
/// signature there was changed by hand, which stays.
pub fn swap_signature(body: &str, old: &str, new: &str, below_quote: bool) -> Option<String> {
    if old == new {
        return None;
    }
    if !old.is_empty() {
        // The whole signature, to its line's end: the last such when it
        // goes at the end, below any copy in a forwarded message.
        let whole = |&i: &usize| {
            body[i + old.len()..].is_empty() || body[i + old.len()..].starts_with('\n')
        };
        let mut found = body.match_indices(old).map(|(i, _)| i).filter(whole);
        let at = if below_quote {
            found.last()
        } else {
            found.next()
        }?;
        let mut out = body.to_owned();
        out.replace_range(at..at + old.len(), new);
        return Some(out);
    }
    if new.is_empty() {
        return None;
    }
    // A signature written by hand, or another's, is left alone.
    if body.contains(&format!("\n{DELIMITER}")) || body.starts_with(DELIMITER) {
        return None;
    }
    let end = body.trim_end().len();
    let at = if below_quote {
        end
    } else {
        // Above a quote below what was written; a body that starts with
        // the quote is written below it, and signed at the end.
        match writing_offset(body) {
            0 => quote_start(body).unwrap_or(end),
            _ => end,
        }
    };
    let mut out = body.to_owned();
    out.insert_str(at, new);
    Some(out)
}

/// `swap_signature` for a signature (`old`, a `Signature::part`) found as
/// lines of their own wherever they are, not only after a blank line, as
/// text made from a formatted draft has it: replaced by `new` (a part
/// too), or taken out with the line breaks before it. `None` when it
/// isn't there unchanged.
pub fn swap_signature_lines(body: &str, old: &str, new: &str, below_quote: bool) -> Option<String> {
    let old = old.trim_end_matches('\n');
    if old.trim().is_empty() || old == new {
        return None;
    }
    let whole = |&i: &usize| {
        (i == 0 || body[..i].ends_with('\n'))
            && (body[i + old.len()..].is_empty() || body[i + old.len()..].starts_with('\n'))
    };
    let mut found = body.match_indices(old).map(|(i, _)| i).filter(whole);
    let at = if below_quote {
        found.last()
    } else {
        found.next()
    }?;
    let mut out = body.to_owned();
    if new.is_empty() {
        let start = body[..at].trim_end_matches('\n').len();
        out.replace_range(start..at + old.len(), "");
    } else {
        out.replace_range(at..at + old.len(), new);
    }
    Some(out)
}

/// Where a reply's quote or a forwarded message starts in `body`: the
/// line after a blank one that introduces it (`introduces_quote`,
/// `starts_forward`).
pub(crate) fn quote_start(body: &str) -> Option<usize> {
    // Each line break that ends a blank line (overlapping: "\n\n\n").
    let after_blank = || {
        body.as_bytes()
            .windows(2)
            .enumerate()
            .filter(|(_, pair)| pair == b"\n\n")
            .map(|(i, _)| i)
    };
    let forwarded =
        after_blank().find(|&i| body[i + 2..].lines().next().is_some_and(starts_forward));
    let quoted =
        after_blank().find(|&i| body[i + 2..].lines().next().is_some_and(introduces_quote));
    match (forwarded, quoted) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// The "On …, … wrote:" line Picacho writes before a reply's quote, in each
/// language it has: its text before the date and name, and after them.
fn attributions() -> &'static [(String, String)] {
    static ALL: std::sync::LazyLock<Vec<(String, String)>> = std::sync::LazyLock::new(|| {
        let mut all = crate::i18n::in_every_language(|| {
            let line = t!("outgoing-wrote", date = "\u{1}", name = "\u{2}");
            let first = line.find(['\u{1}', '\u{2}']).unwrap_or(0);
            let last = line.rfind(['\u{1}', '\u{2}']).map_or(line.len(), |i| i + 1);
            (
                line[..first].trim_start().to_owned(),
                line[last..].trim_end().to_owned(),
            )
        });
        // A line naming only the date and name would match any line.
        all.retain(|(before, after)| !before.is_empty() || !after.is_empty());
        // Once each: a translation under way may write English's.
        let mut seen = std::collections::HashSet::new();
        all.retain(|line| seen.insert(line.clone()));
        all
    });
    &ALL
}

/// Whether `line` introduces a reply's quote, as Picacho writes it (in any
/// of its languages): "On Mon, Nov 23, Ana wrote:".
pub fn introduces_quote(line: &str) -> bool {
    let line = line.trim();
    attributions().iter().any(|(before, after)| {
        line.len() > before.len() + after.len()
            && line.starts_with(before.as_str())
            && line.ends_with(after.as_str())
    })
}

/// Whether `line` starts a forwarded message's header, as Picacho writes it
/// (in any of its languages): "---------- Forwarded message ----------".
pub fn starts_forward(line: &str) -> bool {
    static ALL: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
        let mut all =
            crate::i18n::in_every_language(|| t!("outgoing-forwarded-message").trim().to_owned());
        let mut seen = std::collections::HashSet::new();
        all.retain(|marker| seen.insert(marker.clone()));
        all
    });
    let line = line.trim();
    ALL.iter().any(|marker| line == marker)
}

/// What a template's placeholders stand for, as it is inserted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Placeholders {
    /// The first recipient's name (as written in To, or in Contacts) and
    /// address.
    pub name: String,
    pub email: String,
    /// The sender's.
    pub my_name: String,
    pub my_email: String,
    /// Today, the time now and the weekday, as the computer writes them.
    pub date: String,
    pub time: String,
    pub weekday: String,
    /// The message's subject.
    pub subject: String,
}

/// The placeholders templates can use, with what each stands for (in the
/// language shown), for Settings to list.
pub fn placeholders() -> [(&'static str, &'static str); 11] {
    [
        ("{name}", t!("templates-placeholder-name")),
        ("{first_name}", t!("templates-placeholder-first-name")),
        ("{last_name}", t!("templates-placeholder-last-name")),
        ("{email}", t!("templates-placeholder-email")),
        ("{my_name}", t!("templates-placeholder-my-name")),
        ("{my_first_name}", t!("templates-placeholder-my-first-name")),
        ("{my_email}", t!("templates-placeholder-my-email")),
        ("{date}", t!("templates-placeholder-date")),
        ("{time}", t!("templates-placeholder-time")),
        ("{weekday}", t!("templates-placeholder-weekday")),
        ("{subject}", t!("templates-placeholder-subject")),
    ]
}

/// `text` with its placeholders (`placeholders()`, any case, spaces inside
/// the braces allowed) filled in. Other text in braces stays as it is.
pub fn fill_placeholders(text: &str, p: &Placeholders) -> String {
    fill_placeholders_with(text, p, &[], false)
}

/// `fill_placeholders`, with `extra` values by name too (a mail merge's
/// columns, `merge::key`), which come first. With `html`, the values are
/// escaped for HTML (`text` is HTML).
pub fn fill_placeholders_with(
    text: &str,
    p: &Placeholders,
    extra: &[(String, String)],
    html: bool,
) -> String {
    let first = |name: &str| name.split_whitespace().next().unwrap_or("").to_owned();
    let last = |name: &str| {
        let words: Vec<&str> = name.split_whitespace().collect();
        if words.len() > 1 {
            words.last().copied().unwrap_or("").to_owned()
        } else {
            String::new()
        }
    };
    let value = |key: &str| -> Option<String> {
        if let Some((_, v)) = extra.iter().find(|(k, _)| k == key) {
            return Some(v.clone());
        }
        Some(match key {
            "name" => p.name.clone(),
            "first_name" | "firstname" => first(&p.name),
            "last_name" | "lastname" => last(&p.name),
            "email" => p.email.clone(),
            "my_name" | "myname" => p.my_name.clone(),
            "my_first_name" => first(&p.my_name),
            "my_email" => p.my_email.clone(),
            "date" => p.date.clone(),
            "time" => p.time.clone(),
            "weekday" | "day" => p.weekday.clone(),
            "subject" => p.subject.clone(),
            _ => return None,
        })
    };
    let escape = |v: String| {
        if !html {
            return v;
        }
        v.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let filled = after.find('}').and_then(|close| {
            let key = after[..close]
                .trim()
                .to_lowercase()
                .replace([' ', '-'], "_");
            value(&key).map(|v| (v, close))
        });
        match filled {
            Some((v, close)) => {
                out.push_str(&escape(v));
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A reusable message: its name in menus, and the subject and text it
/// puts in a draft. Its subject and text may use `placeholders()`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Template {
    pub name: String,
    pub subject: String,
    pub body: String,
}

impl ComposeOptions {
    /// The signature for a message sent from `account` as `address`: the
    /// address's own, the account's, or everyone's.
    pub fn signature_for(&self, account: &str, address: &str) -> &str {
        let address = address.trim().to_lowercase();
        [address.as_str(), account]
            .iter()
            .filter(|k| !k.is_empty())
            .find_map(|k| self.account_signatures.get(*k))
            .map(String::as_str)
            .unwrap_or(&self.signature)
            .trim()
    }
    /// `signature_for`, as it goes in a draft.
    pub fn signature(&self, account: &str, address: &str) -> Signature {
        Signature::from_setting(self.signature_for(account, address))
    }
    /// Whether an answer (a forward when `forward`) is written below the
    /// quote: replies written so; forwards never.
    pub fn writes_below_quote(&self, forward: bool) -> bool {
        !forward && self.reply_style == ReplyStyle::BelowQuote
    }
    /// Whether an answer's signature goes at the end, below the quote: as
    /// chosen, and always for replies written below the quote.
    pub fn signature_below_quote(&self, forward: bool) -> bool {
        self.writes_below_quote(forward)
            || self.signature_placement == SignaturePlacement::BelowQuote
    }
}

#[cfg(test)]
#[test]
fn html_signatures_are_told_from_markdown() {
    assert!(is_html("<p><b>Sam</b><br>Acme</p>"));
    assert!(is_html("<table><tr><td>Sam</td></tr></table>"));
    assert!(!is_html("<sam@example.com>"));
    assert!(!is_html("**Sam**"));
    let s = Signature::from_setting("<div><b>Sam Lee</b><br>Acme Inc.</div>");
    assert_eq!(s.text, "Sam Lee\nAcme Inc.");
    assert!(s.html.starts_with("<div>"));
    assert_eq!(s.block(true), "\n\n-- \nSam Lee\nAcme Inc.");
    assert_eq!(s.block(false), "\n\nSam Lee\nAcme Inc.");
    let md = Signature::from_setting("**Sam**");
    assert!(md.html.is_empty());
    assert_eq!(Signature::default().block(true), "");
    assert_eq!(Signature::default().block(false), "");
}

#[cfg(test)]
#[test]
fn signatures_swap_when_the_sender_changes() {
    let work = "\n\n-- \nWork";
    let home = "\n\n-- \nHome";
    let body = format!("Hi{work}\n\nOn Monday, Ana wrote:\n> hello");
    assert_eq!(
        swap_signature(&body, work, home, false).unwrap(),
        "Hi\n\n-- \nHome\n\nOn Monday, Ana wrote:\n> hello"
    );
    // To none, and back above the quote.
    let none = swap_signature(&body, work, "", false).unwrap();
    assert_eq!(none, "Hi\n\nOn Monday, Ana wrote:\n> hello");
    assert_eq!(
        swap_signature(&none, "", home, false).unwrap(),
        "Hi\n\n-- \nHome\n\nOn Monday, Ana wrote:\n> hello"
    );
    // Or back at the end, below it.
    assert_eq!(
        swap_signature(&none, "", home, true).unwrap(),
        "Hi\n\nOn Monday, Ana wrote:\n> hello\n\n-- \nHome"
    );
    assert_eq!(
        swap_signature("Hi ", "", home, false).unwrap(),
        "Hi\n\n-- \nHome "
    );
    // Changed by hand: left alone.
    assert_eq!(
        swap_signature("Hi\n\n-- \nWork, at home", work, home, false),
        None
    );
    assert_eq!(swap_signature("Hi\n\n-- \nMine", "", home, false), None);
    // Written below the quote: signed at the end, even when asked above.
    let below = "On Monday, Ana wrote:\n> hello\n\nHi";
    assert_eq!(
        swap_signature(below, "", home, false).unwrap(),
        "On Monday, Ana wrote:\n> hello\n\nHi\n\n-- \nHome"
    );
    // Without the "-- " line.
    assert_eq!(
        swap_signature("Hi\n\nWork", "\n\nWork", "\n\nHome", false).unwrap(),
        "Hi\n\nHome"
    );
}

#[cfg(test)]
#[test]
fn signatures_swap_in_text_made_from_formatted_drafts() {
    // One line break before it, a trailing one after.
    let body = "Hi\n-- \nSam\n";
    assert_eq!(
        swap_signature_lines(body, "-- \nSam", "-- \nSam Lee\nAcme", false).unwrap(),
        "Hi\n-- \nSam Lee\nAcme\n"
    );
    assert_eq!(
        swap_signature_lines(body, "-- \nSam", "", false).unwrap(),
        "Hi\n"
    );
    // Only as lines of their own, and unchanged.
    assert_eq!(
        swap_signature_lines("Hi -- \nSam", "-- \nSam", "x", false),
        None
    );
    assert_eq!(
        swap_signature_lines("Hi\n-- \nSamuel", "-- \nSam", "x", false),
        None
    );
    assert_eq!(swap_signature_lines(body, "", "x", false), None);
}

#[cfg(test)]
#[test]
fn answers_are_arranged_as_chosen() {
    let sig = Signature::from_setting("Sam");
    let quote = "On Monday, Ana wrote:\n> hello".to_owned();
    let body = |o: &ComposeOptions, forward: bool, delimited: bool| {
        render_parts(
            &arrange(o, String::new(), quote.clone(), true, forward),
            &sig,
            delimited,
        )
    };
    let mut o = ComposeOptions::default();
    // Above the quote, signed above it: as Picacho always wrote them.
    assert_eq!(
        body(&o, false, true),
        "\n\n-- \nSam\n\nOn Monday, Ana wrote:\n> hello"
    );
    assert_eq!(
        body(&o, false, false),
        "\n\nSam\n\nOn Monday, Ana wrote:\n> hello"
    );
    o.signature_placement = SignaturePlacement::BelowQuote;
    assert_eq!(
        body(&o, false, true),
        "\n\nOn Monday, Ana wrote:\n> hello\n\n-- \nSam"
    );
    o.signature_placement = SignaturePlacement::AboveQuote;
    o.reply_style = ReplyStyle::BelowQuote;
    let below = body(&o, false, true);
    assert_eq!(below, "On Monday, Ana wrote:\n> hello\n\n\n\n-- \nSam");
    // The writer starts on the line after the blank one below the quote.
    let at = writing_offset(&below);
    assert_eq!(&below[..at], "On Monday, Ana wrote:\n> hello\n\n");
    assert_eq!(written_range(&below), at..at + 2);
    // Unsigned, the body ends where the writer writes.
    let unsigned = render_parts(
        &arrange(&o, String::new(), quote.clone(), false, false),
        &sig,
        true,
    );
    assert_eq!(writing_offset(&unsigned), unsigned.len());
    // Forwards are written above the forwarded message.
    assert!(body(&o, true, true).starts_with("\n\n-- \nSam\n\nOn Monday"));
    // New messages: a blank line to write on, then the signature.
    assert_eq!(
        render_parts(
            &arrange(&o, String::new(), String::new(), true, false),
            &sig,
            true
        ),
        "\n\n-- \nSam"
    );
    assert_eq!(writing_offset("\n\n-- \nSam"), 0);
}

#[cfg(test)]
#[test]
fn the_written_part_stops_at_signature_and_quote() {
    let top = "Hi there\n\n-- \nSam\n\nOn Monday, Ana wrote:\n> hello";
    assert_eq!(&top[written_range(top)], "Hi there\n\n");
    let top_below = "Hi\n\nOn Monday, Ana wrote:\n> hello\n\n-- \nSam";
    assert_eq!(&top_below[written_range(top_below)], "Hi\n\n");
    let bottom = "On Monday, Ana wrote:\n> hello\n> again\n\nHi\nthere\n\n-- \nSam";
    assert_eq!(&bottom[written_range(bottom)], "Hi\nthere\n\n");
    // Without its "-- " line, the draft's signature is found by its text.
    let bare = "Hi there\n\nSam\nAcme\n\nOn Monday, Ana wrote:\n> hello";
    assert_eq!(&bare[written_range(bare)], "Hi there\n\nSam\nAcme\n\n");
    assert_eq!(
        &bare[written_range_signed(bare, "Sam\nAcme")],
        "Hi there\n\n"
    );
    let bottom_bare = "On Monday, Ana wrote:\n> hello\n\nHi\n\nSam";
    assert_eq!(
        &bottom_bare[written_range_signed(bottom_bare, "Sam")],
        "Hi\n\n"
    );
    // Only as lines of their own, after a blank line.
    assert_eq!(signature_text_at("Thanks, Sam", "Sam"), None);
    assert_eq!(signature_text_at("Hi\nSam\n", "Sam"), None);
    assert_eq!(signature_text_at("Sam", "Sam"), Some(0));
    // A first line that only reads like an introduction isn't one.
    assert_eq!(writing_offset("On my way, I wrote:\nno quote"), 0);
}

#[cfg(test)]
#[test]
fn templates_fill_their_placeholders() {
    let p = Placeholders {
        name: "Ana María López".into(),
        email: "ana@example.org".into(),
        my_name: "Sam Lee".into(),
        my_email: "sam@example.com".into(),
        date: "24 November 2026".into(),
        time: "10:30".into(),
        weekday: "Tuesday".into(),
        subject: "Your order".into(),
    };
    assert_eq!(
        fill_placeholders(
            "Hi {first_name}, re {Subject} ({ last name }) on {weekday} {date}. {unknown} {x — {my_first_name}",
            &p
        ),
        "Hi Ana, re Your order (López) on Tuesday 24 November 2026. {unknown} {x — Sam"
    );
    assert_eq!(
        fill_placeholders("{name} <{email}>, {my_name} {my_email} {time}", &p),
        "Ana María López <ana@example.org>, Sam Lee sam@example.com 10:30"
    );
    assert_eq!(fill_placeholders("no braces {", &p), "no braces {");
    let unnamed = Placeholders::default();
    assert_eq!(fill_placeholders("Hi {first_name}", &unnamed), "Hi ");
}

#[cfg(test)]
#[test]
fn signatures_go_by_address_then_account() {
    let mut o = ComposeOptions {
        signature: "Everyone".into(),
        ..ComposeOptions::default()
    };
    o.account_signatures.insert("acct".into(), "Work".into());
    o.account_signatures
        .insert("me@alias.test".into(), "Alias".into());
    assert_eq!(o.signature_for("acct", "Me@Alias.test"), "Alias");
    assert_eq!(o.signature_for("acct", "other@x.test"), "Work");
    assert_eq!(o.signature_for("home", ""), "Everyone");
}

/// Words that suggest the writer meant to attach something.
pub fn mentions_attachment(body: &str) -> bool {
    // Quoted text is someone else's; only what was written now counts.
    // Lines quoted, and their introductions, are skipped wherever they
    // are (a reply may be written below them); a forwarded message ends it.
    let written: String = body
        .lines()
        .take_while(|l| !starts_forward(l))
        .filter(|l| !introduces_quote(l) && !l.trim_start().starts_with('>'))
        .collect::<Vec<_>>()
        .join("\n")
        .to_lowercase();
    [
        "attached",
        "attachment",
        "enclosed",
        "i've attached",
        "see attached",
    ]
    .iter()
    .any(|w| written.contains(w))
}

/// Send Later's choices at `now`: (label, when). Later today (in three
/// hours, rounded to the hour) while the day has room for it, tomorrow
/// morning and afternoon, and next Monday morning.
pub fn later_choices<Tz: chrono::TimeZone>(now: chrono::DateTime<Tz>) -> Vec<(String, i64)> {
    use chrono::{Datelike, Days, Timelike};
    let at = |days: u64, hour: u32| -> Option<i64> {
        let date = now.date_naive().checked_add_days(Days::new(days))?;
        let time = date.and_hms_opt(hour, 0, 0)?;
        now.timezone()
            .from_local_datetime(&time)
            .earliest()
            .map(|t| t.timestamp())
    };
    let mut out = Vec::new();
    if now.hour() < 17
        && let Some(t) = at(0, now.hour() + 3)
    {
        out.push((t!("manage-composing-later-today").to_owned(), t));
    }
    out.extend(at(1, 8).map(|t| (t!("manage-composing-tomorrow-morning").to_owned(), t)));
    out.extend(at(1, 13).map(|t| (t!("manage-composing-tomorrow-afternoon").to_owned(), t)));
    // Next Monday (a week on, if today is Monday); tomorrow already covers
    // a Sunday.
    let to_monday = (7 - now.weekday().num_days_from_monday()) as u64;
    if to_monday > 1 {
        out.extend(at(to_monday, 8).map(|t| (t!("manage-composing-monday-morning").to_owned(), t)));
    }
    out
}

/// Snooze's choices at `now`: (label, when). Later today (in three hours)
/// and this evening while the day has room, tomorrow morning, this weekend
/// (Saturday morning, unless it is the weekend already) and next week
/// (Monday morning).
pub fn snooze_choices<Tz: chrono::TimeZone>(now: chrono::DateTime<Tz>) -> Vec<(String, i64)> {
    use chrono::{Datelike, Days, Timelike};
    let at = |days: u64, hour: u32| -> Option<i64> {
        let date = now.date_naive().checked_add_days(Days::new(days))?;
        now.timezone()
            .from_local_datetime(&date.and_hms_opt(hour, 0, 0)?)
            .earliest()
            .map(|t| t.timestamp())
    };
    let mut out = Vec::new();
    if now.hour() < 18 {
        out.extend(
            at(0, now.hour() + 3).map(|t| (t!("manage-composing-later-today").to_owned(), t)),
        );
    }
    if now.hour() < 17 {
        out.extend(at(0, 19).map(|t| (t!("manage-composing-this-evening").to_owned(), t)));
    }
    out.extend(at(1, 8).map(|t| (t!("manage-composing-tomorrow").to_owned(), t)));
    let weekday = now.weekday().num_days_from_monday() as u64;
    if weekday < 4 {
        out.extend(at(5 - weekday, 8).map(|t| (t!("manage-composing-this-weekend").to_owned(), t)));
    }
    out.extend(at(7 - weekday, 8).map(|t| (t!("manage-composing-next-week").to_owned(), t)));
    out.dedup_by_key(|(_, t)| *t);
    out
}

/// When a scheduled message goes, as a sentence part: "today at 15:00",
/// "tomorrow at 8:00", "Mon, Nov 24 at 8:00".
pub fn describe_later<Tz: chrono::TimeZone>(when: i64, now: chrono::DateTime<Tz>) -> String
where
    Tz::Offset: std::fmt::Display,
{
    use chrono::Days;
    let Some(at) =
        chrono::DateTime::from_timestamp(when, 0).map(|t| t.with_timezone(&now.timezone()))
    else {
        return t!("manage-composing-later").to_owned();
    };
    let time = at.local(t!("dates-later-time"));
    let day = at.date_naive();
    let today = now.date_naive();
    if day == today {
        t!("manage-composing-today-at", time = time)
    } else if Some(day) == today.checked_add_days(Days::new(1)) {
        t!("manage-composing-tomorrow-at", time = time)
    } else {
        t!(
            "manage-composing-at",
            day = at.local(t!("dates-weekday-month-day")),
            time = time
        )
    }
}

// What an answer says from the message it answers: shared by the
// window's composer (`display::compose`) and drafts written without a
// window (`backend::headless_drafts`).

/// "Re: …" or "Fwd: …", without stacking prefixes.
pub fn reply_subject(subject: &str, forward: bool) -> String {
    let lower = subject.trim_start().to_lowercase();
    if forward {
        if lower.starts_with("fwd:") || lower.starts_with("fw:") {
            subject.to_string()
        } else {
            format!("Fwd: {subject}")
        }
    } else if lower.starts_with("re:") {
        subject.to_string()
    } else {
        format!("Re: {subject}")
    }
}

/// To and Cc for a reply: the sender (or where they asked replies to go);
/// for Reply All also everyone else on To and Cc, never yourself. `own`
/// holds your addresses: the account's first, then the alias it was sent
/// to. Only the account's marks mail as your own sent message: addy.io
/// forwards mail as if it came from the alias. `mailboxes` are your
/// addresses whose plus addresses (`you+tag@domain`) are yours too: the
/// account's and its other addresses (never an alias's: `alias+…` is how
/// some services route mail to others).
pub fn reply_recipients(
    m: &crate::manage::model::Mail,
    all: bool,
    own: &[&str],
    mailboxes: &[&str],
) -> (String, String) {
    let own: Vec<&str> = own.iter().copied().filter(|o| !o.is_empty()).collect();
    let mailboxes: Vec<&str> = mailboxes
        .iter()
        .copied()
        .filter(|o| crate::manage::subaddress::taggable(o))
        .collect();
    let tagged = |email: &str| {
        mailboxes
            .iter()
            .any(|o| crate::manage::subaddress::tag_of(email, o).is_some())
    };
    let mut seen: std::collections::HashSet<String> =
        own.iter().map(|o| o.to_lowercase()).collect();
    let format = |name: Option<String>, email: &str| match name {
        Some(n) if !n.is_empty() && n != email => {
            if n.contains([',', '"']) {
                format!("\"{}\" <{email}>", n.replace('"', ""))
            } else {
                format!("{n} <{email}>")
            }
        }
        _ => email.to_string(),
    };
    let mut to = vec![];
    // Replying to your own sent message answers its recipients, also one
    // sent from a plus address of the account's.
    let from_you = own.first().is_some_and(|o| {
        m.from.eq_ignore_ascii_case(o) || crate::manage::subaddress::tag_of(&m.from, o).is_some()
    });
    if from_you {
        for (name, email) in crate::sync::smtp::recipients(&m.to).unwrap_or_default() {
            if !tagged(&email) && seen.insert(email.to_lowercase()) {
                to.push(format(name, &email));
            }
        }
    } else {
        // Alias services and mailing lists name their reply address in
        // Reply-To; the sender is then left out, as mail clients do.
        let reply_to = crate::sync::smtp::recipients(&m.reply_to).unwrap_or_default();
        if !reply_to.is_empty() {
            seen.insert(m.from.to_lowercase());
            for (name, email) in reply_to {
                if !tagged(&email) && seen.insert(email.to_lowercase()) {
                    to.push(format(name, &email));
                }
            }
        } else if !m.from.is_empty() {
            seen.insert(m.from.to_lowercase());
            to.push(format(Some(m.sender.to_string()), &m.from));
        }
    }
    let mut cc = vec![];
    if all {
        for list in [m.to.as_str(), m.cc()] {
            for (name, email) in crate::sync::smtp::recipients(list).unwrap_or_default() {
                if !tagged(&email) && seen.insert(email.to_lowercase()) {
                    cc.push(format(name, &email));
                }
            }
        }
    }
    (to.join(", "), cc.join(", "))
}

/// The sendable alias a message was addressed to, if any.
pub fn alias_addressed<'a>(
    m: &crate::manage::model::Mail,
    aliases: &'a [crate::manage::forwarding::SendAlias],
) -> Option<&'a crate::manage::forwarding::SendAlias> {
    aliases
        .iter()
        .find(|a| addressed(m).contains(&a.email.to_lowercase()))
}

/// The account's other address a message was sent to (To or Cc), if any.
pub fn identity_addressed<'a>(
    m: &crate::manage::model::Mail,
    a: &'a crate::manage::model::Account,
) -> Option<&'a crate::manage::model::Identity> {
    if a.identities.is_empty() {
        return None;
    }
    let addressed = addressed(m);
    a.identities
        .iter()
        .find(|i| addressed.contains(&i.email.to_lowercase()))
}

/// The addresses a message was sent to, lowercase: To and Cc, then the one
/// it was delivered to (Delivered-To, RFC 9228), which names the person's
/// own address also when they got it by Bcc or through a list.
fn addressed(m: &crate::manage::model::Mail) -> Vec<String> {
    let mut out: Vec<String> = [m.to.as_str(), m.cc()]
        .into_iter()
        .flat_map(|list| crate::sync::smtp::recipients(list).unwrap_or_default())
        .map(|(_, email)| email.to_lowercase())
        .collect();
    if !m.delivered_to().is_empty() {
        out.push(m.delivered_to().to_owned());
    }
    out
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone as _;

    #[test]
    fn send_later_offers_sensible_times() {
        let tz = chrono::FixedOffset::east_opt(3600).unwrap();
        // Wednesday, November 19 2025, 10:20.
        let now = tz.with_ymd_and_hms(2025, 11, 19, 10, 20, 0).unwrap();
        let at = |d: u32, h: u32, m: u32| {
            tz.with_ymd_and_hms(2025, 11, d, h, m, 0)
                .unwrap()
                .timestamp()
        };
        let choices = super::later_choices(now);
        let labels: Vec<&str> = choices.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Later today",
                "Tomorrow morning",
                "Tomorrow afternoon",
                "Monday morning"
            ]
        );
        assert_eq!(choices[0].1, at(19, 13, 0));
        assert_eq!(choices[1].1, at(20, 8, 0));
        assert_eq!(choices[3].1, at(24, 8, 0));
        // In the evening, later today isn't offered.
        let evening = tz.with_ymd_and_hms(2025, 11, 19, 20, 0, 0).unwrap();
        assert_eq!(super::later_choices(evening)[0].0, "Tomorrow morning");
        assert_eq!(super::describe_later(at(19, 15, 0), now), "today at 15:00");
        assert_eq!(super::describe_later(at(20, 8, 0), now), "tomorrow at 8:00");
        assert_eq!(
            super::describe_later(at(24, 8, 0), now),
            "Mon, Nov 24 at 8:00"
        );
    }

    use super::*;

    #[test]
    fn snooze_offers_sensible_times() {
        let tz = chrono::FixedOffset::east_opt(0).unwrap();
        // Wednesday, November 19 2025, 10:20.
        let now = tz.with_ymd_and_hms(2025, 11, 19, 10, 20, 0).unwrap();
        let labels: Vec<String> = snooze_choices(now).into_iter().map(|(l, _)| l).collect();
        assert_eq!(
            labels,
            [
                "Later today",
                "This evening",
                "Tomorrow",
                "This weekend",
                "Next week"
            ]
        );
        // Saturday evening: no weekend, no later today.
        let saturday = tz.with_ymd_and_hms(2025, 11, 22, 21, 0, 0).unwrap();
        let labels: Vec<String> = snooze_choices(saturday)
            .into_iter()
            .map(|(l, _)| l)
            .collect();
        assert_eq!(labels, ["Tomorrow", "Next week"]);
    }

    #[test]
    fn older_or_partial_preferences_take_defaults() {
        let o: ComposeOptions = serde_json::from_str(r#"{"signature":"— Sam"}"#).unwrap();
        assert_eq!(o.signature, "— Sam");
        assert_eq!(o.reply_placement, ReplyPlacement::Inline);
        assert_eq!(o.undo_send_seconds, 5);
        assert_eq!(o.reply_style, ReplyStyle::AboveQuote);
        assert_eq!(o.signature_placement, SignaturePlacement::AboveQuote);
        assert!(o.signature_delimiter);
        // Send-time guardrails added later take their defaults.
        assert!(!o.warn_external_recipients);
        assert!(o.internal_domains.is_empty());
        assert_eq!(o.confirm_reply_to, 10);
        let o: ComposeOptions = serde_json::from_str(
            r#"{"reply_style":"below_quote","signature_placement":"below_quote","signature_delimiter":false}"#,
        )
        .unwrap();
        assert_eq!(o.reply_style, ReplyStyle::BelowQuote);
        assert_eq!(o.signature_placement, SignaturePlacement::BelowQuote);
        assert!(!o.signature_delimiter);
        // Lists saved by builds that had quick replies are still read.
        let o: ComposeOptions =
            serde_json::from_str(r#"{"quick_replies":["Thanks!"],"signature":"x"}"#).unwrap();
        assert_eq!(o.signature, "x");
    }

    #[test]
    fn attachment_reminder_ignores_quoted_text() {
        assert!(mentions_attachment("Hi, the report is attached."));
        assert!(!mentions_attachment(
            "Thanks!\n\nOn Mon, Ana wrote:\n> see the attached file"
        ));
        assert!(!mentions_attachment("Thanks!\n> attachment below"));
        // Written below the quote, it counts; the quote still doesn't.
        assert!(mentions_attachment(
            "On Mon, Ana wrote:\n> hi\n\nThe file is attached."
        ));
        assert!(!mentions_attachment(
            "On Mon, Ana wrote:\n> see attached\n\nThanks!"
        ));
    }
}
