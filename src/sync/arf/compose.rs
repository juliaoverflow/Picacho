//! Writing an abuse report (RFC 5965) for a message someone reports by hand,
//! to a recipient who arranged nothing beforehand (RFC 6650 §5): its three
//! parts, in place of a draft's body (`Draft::abuse_report`). Whom it goes to
//! and what is known of the message are `manage::abuse_reports`'.
use anyhow::Result;
use lettre::message::header::{self, ContentTransferEncoding, ContentType};
use lettre::message::{Body, Message, MessageBuilder, MultiPart, SinglePart};
use std::fmt::Write as _;
use std::net::IpAddr;

/// The longest line a message part that may not be encoded can have (RFC
/// 5322 §2.1.1).
const MAX_LINE: usize = 998;
/// The most characters of the reported subject quoted in the text part.
const MAX_SUBJECT: usize = 200;

/// What an abuse report says, and the message it is about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AbuseReport {
    /// The domain it is sent to, and so about.
    pub domain: String,
    /// The envelope sender (empty for `<>`), where the receiving server
    /// noted it.
    pub mail_from: Option<String>,
    /// The address the message came to.
    pub rcpt_to: String,
    /// When the receiving server took it in (RFC 5322's date-time).
    pub arrival_date: String,
    /// The server it came from, as the receiving server saw it.
    pub source_ip: Option<IpAddr>,
    /// What Picacho's own checks found, as `Authentication-Results` lists
    /// it (`dkim=pass header.d=example.com; spf=…`).
    pub results: String,
    /// The reported message's subject and Message-ID.
    pub subject: String,
    pub message_id: String,
    /// The reported message, or its header block alone (`whole`).
    pub original: Vec<u8>,
    pub whole: bool,
}

/// The header block of `raw`, its last line's end included.
pub fn header_block(raw: &[u8]) -> &[u8] {
    match memchr::memmem::find(raw, b"\r\n\r\n") {
        Some(end) => &raw[..end + 2],
        None => raw,
    }
}

/// Whether `raw` can go as it is: a message/rfc822 part takes no encoding
/// (RFC 2046 §5.2.1), so neither NULs nor lines longer than mail allows.
pub fn fits(raw: &[u8]) -> bool {
    !raw.contains(&0)
        && raw
            .split(|&b| b == b'\n')
            .all(|line| line.strip_suffix(b"\r").unwrap_or(line).len() <= MAX_LINE)
}

/// One line of what someone else wrote: no line breaks or other controls,
/// at most `most` characters.
fn one_line(text: &str, most: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(most)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// `address` as a path (RFC 5321 §4.1.2), where it can be written as one.
fn path(address: &str) -> Option<String> {
    let plain = address.bytes().all(|b| b.is_ascii_graphic()) && !address.contains(['<', '>']);
    (plain && (address.is_empty() || address.contains('@'))).then(|| format!("<{address}>"))
}

impl AbuseReport {
    /// The message/feedback-report part (§3): the required fields, and those
    /// RFC 6650 §5.4 asks for where they are known.
    pub(super) fn fields(&self) -> String {
        let mut out = format!(
            "Feedback-Type: abuse\r\nUser-Agent: Picacho/{}\r\nVersion: 1\r\n",
            env!("CARGO_PKG_VERSION")
        );
        let mut field = |name: &str, value: &str| {
            let _ = write!(out, "{name}: {value}\r\n");
        };
        if let Some(from) = self.mail_from.as_deref().and_then(path) {
            field("Original-Mail-From", &from);
        }
        if let Some(to) = path(&self.rcpt_to).filter(|to| to != "<>") {
            field("Original-Rcpt-To", &to);
        }
        if !self.arrival_date.is_empty() {
            field("Arrival-Date", &self.arrival_date);
        }
        // RFC 5321 §4.1.3's address literals.
        match self.source_ip {
            Some(IpAddr::V4(ip)) => field("Source-IP", &ip.to_string()),
            Some(IpAddr::V6(ip)) => field("Source-IP", &format!("IPv6:{ip}")),
            None => {}
        }
        if !self.results.is_empty() {
            // Folded between results, which keeps lines short.
            let results = self.results.replace("; ", ";\r\n\t");
            field(
                "Authentication-Results",
                &format!("picacho;\r\n\t{results}"),
            );
        }
        field("Reported-Domain", &self.domain);
        out
    }

    /// The part people read (RFC 6650 §5.4: everything needed is in it too).
    /// In English whatever the interface's language: it goes to abuse desks
    /// anywhere.
    pub(super) fn text(&self) -> String {
        let mut out = format!(
            "This is an abuse report about an unwanted message sent to {}.\r\n\
             Please act on it if it came through your service.\r\n\r\n",
            self.rcpt_to
        );
        let mut line = |name: &str, value: &str| {
            if !value.is_empty() {
                let _ = write!(out, "{name}: {value}\r\n");
            }
        };
        line("Reported domain", &self.domain);
        line("Received", &self.arrival_date);
        let ip = self.source_ip.map(|ip| ip.to_string()).unwrap_or_default();
        line("From server", &ip);
        line(
            "Envelope sender",
            &self.mail_from.as_deref().and_then(path).unwrap_or_default(),
        );
        line("Envelope recipient", &self.rcpt_to);
        line("Checks", &self.results);
        line("Subject", &one_line(&self.subject, MAX_SUBJECT));
        line("Message-ID", &one_line(&self.message_id, MAX_LINE / 2));
        out.push_str(if self.whole {
            "\r\nThe whole message is attached.\r\n"
        } else {
            "\r\nThe message's complete headers are attached, without its text.\r\n"
        });
        out.push_str(
            "\r\nA person sent this report by hand, about this one message.\r\n\
             Reply to this message with questions, or to ask for no more reports.\r\n",
        );
        out
    }

    fn original_part(&self) -> SinglePart {
        let kind = if self.whole {
            "message/rfc822"
        } else {
            "text/rfc822-headers"
        };
        SinglePart::builder()
            .header(ContentType::parse(kind).expect("a valid content type"))
            .header(header::ContentDisposition::inline())
            .body(as_it_is(self.original.clone()))
    }
}

/// A body in the encoding its bytes are already in.
fn as_it_is(bytes: Vec<u8>) -> Body {
    let encoding = if bytes.is_ascii() {
        ContentTransferEncoding::SevenBit
    } else {
        ContentTransferEncoding::EightBit
    };
    Body::dangerous_pre_encoded(bytes, encoding)
}

/// `builder` (its headers made) with `report` as its body.
pub(crate) fn message(builder: MessageBuilder, report: &AbuseReport) -> Result<Message> {
    anyhow::ensure!(
        fits(&report.original),
        t!("abuse-report-message-doesnt-fit")
    );
    let fields = SinglePart::builder()
        .header(ContentType::parse("message/feedback-report").expect("a valid content type"))
        .body(as_it_is(report.fields().into_bytes()));
    let kind = format!(
        "multipart/report; report-type=feedback-report; boundary=\"{}\"",
        uuid::Uuid::new_v4().simple()
    );
    Ok(builder.multipart(
        MultiPart::builder()
            .header(ContentType::parse(&kind).expect("a valid content type"))
            .singlepart(SinglePart::plain(report.text()))
            .singlepart(fields)
            .singlepart(report.original_part()),
    )?)
}

#[cfg(test)]
#[path = "compose_tests.rs"]
mod tests;
