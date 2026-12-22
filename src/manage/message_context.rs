//! What kind of message its sender says it is (RFC 3458's Message-Context):
//! voice mail, a fax, a page, a multimedia message.
//!
//! Only a hint (§6, §7): it puts an icon beside the message and lets
//! searches find it, and changes nothing about how it is shown.
use crate::manage::model::Draft;
use serde::{Deserialize, Serialize};

pub const HEADER: &str = "Message-Context";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageContext {
    /// Nothing said, or nothing known (§6.2.6).
    #[default]
    None,
    Voice,
    Fax,
    Pager,
    Multimedia,
    /// Ordinary mail.
    Text,
}
/// Kept as the header writes it.
impl Serialize for MessageContext {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.header_value().unwrap_or("none"))
    }
}
/// A kind this version doesn't know is none: a message's row is never lost
/// over it.
impl<'de> Deserialize<'de> for MessageContext {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(d)?;
        Ok(value.as_str().map(Self::parse).unwrap_or_default())
    }
}

impl MessageContext {
    const NAMED: [(Self, &'static str); 5] = [
        (Self::Voice, "voice-message"),
        (Self::Fax, "fax-message"),
        (Self::Pager, "pager-message"),
        (Self::Multimedia, "multimedia-message"),
        (Self::Text, "text-message"),
    ];
    pub fn is_none(&self) -> bool {
        *self == Self::None
    }
    pub fn parse(value: &str) -> Self {
        let value = value.trim();
        Self::NAMED
            .iter()
            .find(|(_, name)| name.eq_ignore_ascii_case(value))
            .map_or(Self::None, |(c, _)| *c)
    }
    /// The header's value; none where there is nothing to say.
    pub fn header_value(self) -> Option<&'static str> {
        Self::NAMED
            .iter()
            .find(|(c, _)| *c == self)
            .map(|(_, name)| *name)
    }
    /// Its icon, for the kinds that aren't ordinary mail.
    fn icon(self) -> Option<&'static str> {
        Some(match self {
            Self::Voice => "voicemail",
            Self::Fax => "print",
            Self::Pager => "message-square-text",
            Self::Multimedia => "images",
            Self::None | Self::Text => return None,
        })
    }
    /// That icon, with what the kind is called.
    pub fn mark(self) -> Option<(&'static str, &'static str)> {
        let name = match self {
            Self::Voice => t!("message-context-voice"),
            Self::Fax => t!("message-context-fax"),
            Self::Pager => t!("message-context-pager"),
            Self::Multimedia => t!("message-context-multimedia"),
            Self::None | Self::Text => return None,
        };
        Some((self.icon()?, name))
    }
    /// The kind `has:` finds by `word`.
    pub fn searched(word: &str) -> Option<Self> {
        Some(match word {
            "voice-message" | "voice" | "voicemail" => Self::Voice,
            "fax-message" | "fax" => Self::Fax,
            "pager-message" | "pager" | "page" | "sms" => Self::Pager,
            "multimedia-message" | "multimedia" | "mms" => Self::Multimedia,
            _ => return None,
        })
    }
}

/// What `d` is sent as: a voice message where a recording made in the
/// composer is all there is to it, else what the mail it forwards was.
pub fn of_draft(d: &Draft) -> MessageContext {
    let recording = !d.voice_note.is_empty()
        && matches!(d.attachments.as_slice(), [only]
            if only.file_name().is_some_and(|n| n.to_string_lossy() == d.voice_note));
    if recording && !d.forwarding && !says_something(d) {
        return MessageContext::Voice;
    }
    d.context
}

/// Sets on `d`, read from its copy on a server, what made it `context`: its
/// one file as a recording, where it is a voice message.
pub fn read_back(d: &mut Draft, context: MessageContext) {
    if context != MessageContext::Voice {
        d.context = context;
    } else if let [only] = d.attachments.as_slice() {
        d.voice_note = only
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
    }
}

/// Whether `d` has words of its writer's own, beside its signature and what
/// it quotes.
fn says_something(d: &Draft) -> bool {
    let written = crate::manage::protected_reply::without_quote(&d.body);
    let signature: Vec<&str> = d.signature.lines().map(str::trim).collect();
    written
        .lines()
        .map(str::trim)
        .any(|l| !l.is_empty() && l != "--" && !signature.contains(&l))
}

#[cfg(test)]
#[path = "message_context_tests.rs"]
mod tests;
