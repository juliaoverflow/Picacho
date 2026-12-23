//! Whether a message a service gives back is the one it was given, for a
//! copy that's to take an original's place. A service that keeps the source
//! gives the same bytes; one that makes the message anew from its pieces
//! (`same` is written for those) may change how it's put together, but not
//! what it says or carries.
use super::{MAX_LEAVES, collect_leaves, html_to_text, removal::hash, strip};
use mailparse::{MailHeaderMap as _, ParsedMail};

/// Whether `stored` holds everything `sent` does: each file and picture
/// byte for byte, each text word for word, the invitation, the notes on
/// files removed, and who, when, about what and in which conversation.
pub(crate) fn same(sent: &[u8], stored: &[u8]) -> bool {
    if sent.trim_ascii_end() == stored.trim_ascii_end() {
        return true;
    }
    let (Ok(sent), Ok(stored)) = (mailparse::parse_mail(sent), mailparse::parse_mail(stored))
    else {
        return false;
    };
    let (mut ours, mut theirs) = (Vec::new(), Vec::new());
    collect_leaves(&sent, &mut ours);
    collect_leaves(&stored, &mut theirs);
    if ours.len() >= MAX_LEAVES || theirs.len() >= MAX_LEAVES || !same_fields(&sent, &stored) {
        return false;
    }
    // Each part there stands for one sent.
    let mut theirs: Vec<Option<Kept>> = theirs.into_iter().map(|l| Some(Kept::of(l))).collect();
    ours.into_iter().map(Kept::of).all(|part| {
        // Nothing in it: some services leave such a text out.
        if matches!(&part, Kept::Text(words) if words.is_empty()) {
            return true;
        }
        theirs
            .iter_mut()
            .find(|t| t.as_ref() == Some(&part))
            .is_some_and(|t| t.take().is_some())
    })
}

/// What must be kept of a part.
#[derive(PartialEq)]
enum Kept {
    /// A text's words, of HTML what it shows.
    Text(Vec<String>),
    Note(Vec<String>),
    Calendar(Vec<String>),
    File([u8; 32]),
    Unreadable,
}

impl Kept {
    fn of(part: &ParsedMail<'_>) -> Self {
        let mime = part.ctype.mimetype.to_ascii_lowercase();
        let words = |text: &str| text.split_whitespace().map(str::to_owned).collect();
        let text = || part.get_body().ok();
        let kept = if strip::is_removed(&mime) {
            text().map(|t| Self::Note(words(&t)))
        } else if mime == "text/calendar" {
            // Named or not: its lines, folded or not.
            text().map(|t| {
                let whole = t
                    .replace("\r\n", "\n")
                    .replace("\n ", "")
                    .replace("\n\t", "");
                Self::Calendar(whole.lines().map(|l| l.trim_end().to_owned()).collect())
            })
        } else if mime.starts_with("text/") && !strip::is_attachment(part) {
            text().map(|t| match mime.as_str() {
                "text/html" => Self::Text(words(&html_to_text(&t))),
                _ => Self::Text(words(&t)),
            })
        } else {
            part.get_body_raw().ok().map(|b| Self::File(hash(&b)))
        };
        kept.unwrap_or(Self::Unreadable)
    }
}

fn same_fields(sent: &ParsedMail<'_>, stored: &ParsedMail<'_>) -> bool {
    let value = |mail: &ParsedMail<'_>, name: &str| {
        let all = mail.headers.get_all_values(name);
        let words: Vec<String> = all
            .iter()
            .flat_map(|v| v.split_whitespace())
            .map(str::to_owned)
            .collect();
        words
    };
    let people = |mail: &ParsedMail<'_>, name: &str| -> Vec<String> {
        let all = mail.headers.get_all_values(name).join(", ");
        let Ok(list) = mailparse::addrparse(&all) else {
            return value(mail, name);
        };
        list.iter()
            .flat_map(|a| match a {
                mailparse::MailAddr::Single(one) => vec![one.addr.to_lowercase()],
                mailparse::MailAddr::Group(g) => {
                    g.addrs.iter().map(|one| one.addr.to_lowercase()).collect()
                }
            })
            .collect()
    };
    let date = |mail: &ParsedMail<'_>| {
        let date = mail.headers.get_first_value("Date")?;
        mailparse::dateparse(&date).ok()
    };
    sent.headers.iter().all(|h| {
        let name = h.get_key().to_ascii_lowercase();
        match name.as_str() {
            "from" | "to" | "cc" | "bcc" | "reply-to" => {
                people(sent, &name) == people(stored, &name)
            }
            "date" => date(sent) == date(stored),
            "subject" | "message-id" | "in-reply-to" | "references" => {
                value(sent, &name) == value(stored, &name)
            }
            name if name.starts_with("list-") => value(sent, name) == value(stored, name),
            _ => true,
        }
    })
}

#[cfg(test)]
#[path = "stored_tests.rs"]
mod tests;
