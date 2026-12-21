//! A change to messages (`Change`), sent to their server by
//! `Backend::change_many` and the providers, and made to the copies here.
use super::*;
use crate::manage::keywords::Keywords;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Change {
    Read(bool),
    Star(bool),
    Move(Folder),
    /// Moves mail into one of the account's own server folders, by name.
    MoveTo(String),
    /// Adds (true) or removes a label: a Gmail label or an IMAP keyword.
    Label(String, bool),
    /// Marks what was done with it, for this and other mail apps.
    Mark(Mark),
    /// Pins it to the top of its folder (true) or unpins it, apart from
    /// its star: `$Pinned` over IMAP, `$pinned` over JMAP, Exchange's own
    /// pin over Graph and EWS. Sent by `Backend::set_pinned`, which keeps
    /// pins on this computer for servers that can't.
    Pin(bool),
    /// Adds and removes RFC 9979 keywords (`manage::keywords`): a flag's
    /// color, a muted or followed conversation, an unsubscribe tried,
    /// `$new` and `$notify` cleared once read. Kept where the server keeps
    /// keywords (IMAP, JMAP, zero-access mail); elsewhere on this computer.
    Keywords {
        add: Keywords,
        remove: Keywords,
    },
}
/// What was done with a message, kept as flags on the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Mark {
    /// Replied to: \\Answered.
    Answered,
    /// Forwarded: $Forwarded (RFC 5550).
    Forwarded,
    /// A read receipt was sent, or declined: $MDNSent (RFC 3503).
    ReceiptHandled,
}
impl Mark {
    /// The flag on the server, and whether it is a keyword (which servers
    /// keep only where PERMANENTFLAGS allows new ones).
    pub(super) fn flag(self) -> (&'static str, bool) {
        match self {
            Self::Answered => ("\\Answered", false),
            Self::Forwarded => ("$Forwarded", true),
            Self::ReceiptHandled => ("$MDNSent", true),
        }
    }
}
impl Change {
    /// Whether this moves mail to another mailbox.
    pub fn moves(&self) -> bool {
        matches!(self, Self::Move(_) | Self::MoveTo(_))
    }
    /// Whether `m` is already in the mailbox this change moves mail to.
    pub fn moved_already(&self, m: &Mail) -> bool {
        match self {
            Self::Move(folder) => m.folder == *folder,
            Self::MoveTo(name) => m.folder == Folder::Other && m.remote_folder == name,
            _ => false,
        }
    }
    /// Applies the change to a copy of a message. A pin belongs to the
    /// folder it was made in: moved mail isn't pinned where it goes.
    pub fn apply(&self, m: &mut Mail) {
        match self {
            Self::Read(read) => m.unread = !read,
            Self::Star(star) => {
                m.starred = *star;
                // RFC 9979 §3.2: a flag's color goes with the flag.
                if !star {
                    m.set_keywords(m.keywords().without(Keywords::FLAG_COLOR));
                }
            }
            Self::Pin(pin) => m.set_pinned(*pin),
            Self::Keywords { add, remove } => {
                m.set_keywords(m.keywords().without(*remove).union(*add));
            }
            Self::Move(folder) => {
                m.folder = *folder;
                m.set_pinned(false);
            }
            Self::MoveTo(name) => {
                m.folder = Folder::Other;
                m.remote_folder = name.as_str().into();
                m.set_pinned(false);
            }
            Self::Label(label, add) => {
                let mut labels: Vec<String> = m
                    .labels()
                    .iter()
                    .filter(|l| *l != label)
                    .map(|l| l.to_string())
                    .collect();
                if *add {
                    labels.push(label.clone());
                    labels.sort();
                }
                m.set_labels(labels);
            }
            Self::Mark(Mark::Answered) => m.answered = true,
            Self::Mark(Mark::Forwarded) => m.forwarded = true,
            Self::Mark(Mark::ReceiptHandled) => m.mdn_sent = true,
        }
    }
    /// Whether `m` already shows this change (so it needn't be sent again).
    pub fn shown_by(&self, m: &Mail) -> bool {
        match self {
            Self::Read(read) => m.unread != *read,
            Self::Star(star) => m.starred == *star,
            Self::Pin(pin) => m.pinned() == *pin,
            Self::Keywords { add, remove } => {
                let k = m.keywords();
                (add.is_empty() || k.contains(*add)) && !k.intersects(*remove)
            }
            Self::Label(label, add) => m.has_label(label) == *add,
            Self::Mark(Mark::Answered) => m.answered,
            Self::Mark(Mark::Forwarded) => m.forwarded,
            Self::Mark(Mark::ReceiptHandled) => m.mdn_sent,
            Self::Move(_) | Self::MoveTo(_) => self.moved_already(m),
        }
    }
}
