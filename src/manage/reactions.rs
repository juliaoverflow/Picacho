//! Emoji reactions to mail: RFC 9078's `Content-Disposition: reaction`
//! part and Gmail's `text/vnd.google.email-reaction+json` part, read from
//! a message's source (`sync::mime::reaction`), kept on its row
//! (`Mail::reaction`) and found again by the Message-ID they react to
//! (`Store::reactions_to`). A reaction sent from here carries both forms
//! (`sync::smtp::reaction`), so Gmail and RFC 9078's readers each see it
//! as one, and every other app as a short reply.
//!
//! Gmail's limits on offering reactions are kept (`offered`): not on
//! mailing lists, automatic mail, mail to more than `MOST_RECIPIENTS`, mail
//! that doesn't name you in To or Cc, nor once you've sent `MOST_OWN`.
use crate::manage::backend::Backend;
use crate::manage::backend::headless_drafts::{Answering, DraftText};
use crate::manage::model::{Account, Draft, Folder, Mail};
use crate::manage::shared_str::SharedStr;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use unicode_properties::{EmojiStatus, GeneralCategory, UnicodeEmoji, UnicodeGeneralCategory};

/// A message that is a reaction: the message it reacts to and its emoji.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reaction {
    /// The Message-ID of the message reacted to (its In-Reply-To), `<…>`.
    pub to: SharedStr,
    /// One emoji sequence each, once each, in the order sent.
    pub emoji: Box<[SharedStr]>,
}

/// The emoji offered first, RFC 9078's base set among them.
pub const QUICK: [&str; 8] = ["👍", "👎", "😀", "☹️", "😢", "❤️", "🎉", "🙏"];
/// The most emoji one reaction carries that are kept.
pub const MOST_EMOJI: usize = 20;
/// Gmail's: a message to more people than this (To and Cc) takes none.
pub const MOST_RECIPIENTS: usize = 20;
/// Gmail's: the most reactions one person sends to one message.
pub const MOST_OWN: usize = 20;
/// The longest emoji sequence taken, in bytes: the longest Unicode
/// recommends (a family with skin tones) takes 35.
const MOST_EMOJI_BYTES: usize = 64;
/// The most emoji a ZWJ sequence joins.
const MOST_JOINED: usize = 8;

const ZWJ: char = '\u{200D}';
const VS15: char = '\u{FE0E}';
const VS16: char = '\u{FE0F}';
const KEYCAP: char = '\u{20E3}';
const TAG_END: char = '\u{E007F}';

/// Whether `text` is exactly one emoji sequence (UTS #51 ED-17): a single
/// emoji, with its presentation selector or skin tone, a keycap, a flag,
/// a tag sequence, or a ZWJ sequence of those. Code points not assigned
/// yet in the pictographic planes count as emoji (as Unicode's
/// Extended_Pictographic reserves them), so newer emoji aren't refused
/// (RFC 9078 §3). Lone ASCII, skin tones and joiners are not emoji.
pub fn is_emoji(text: &str) -> bool {
    if text.is_empty() || text.len() > MOST_EMOJI_BYTES {
        return false;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    for _ in 0..MOST_JOINED {
        let Some(end) = element(&chars, at) else {
            return false;
        };
        match chars.get(end) {
            None => return true,
            Some(&ZWJ) if end + 1 < chars.len() => at = end + 1,
            _ => return false,
        }
    }
    false
}

/// How `cluster`, a grapheme cluster, is to be shown: as an emoji (true),
/// or as text (UTS #51 §4: ❤, ™ or ↗ without a selector asking for the
/// emoji). None when it isn't one.
pub fn presentation(cluster: &str) -> Option<bool> {
    let mut chars = cluster.chars();
    let first = chars.next()?;
    let alone = chars.next().is_none();
    if !pictograph(first) {
        return is_emoji(cluster).then_some(true);
    }
    let text_by_default = matches!(
        first.emoji_status(),
        EmojiStatus::EmojiOther
            | EmojiStatus::EmojiModifierBase
            | EmojiStatus::EmojiOtherAndEmojiComponent
    );
    Some(!cluster.contains(VS15) && !(alone && text_by_default))
}

/// Where the emoji (a ZWJ sequence's element) starting at `at` ends.
fn element(chars: &[char], at: usize) -> Option<usize> {
    let first = *chars.get(at)?;
    if matches!(first, '0'..='9' | '#' | '*') {
        let mut end = at + 1;
        if chars.get(end) == Some(&VS16) {
            end += 1;
        }
        return (chars.get(end) == Some(&KEYCAP)).then_some(end + 1);
    }
    if regional(first) {
        return chars.get(at + 1).filter(|c| regional(**c)).map(|_| at + 2);
    }
    if !pictograph(first) {
        return None;
    }
    let mut end = at + 1;
    match chars.get(end) {
        Some(&VS16) => end += 1,
        Some(&c) if skin_tone(c) && modifier_base(first) => end += 1,
        _ => {}
    }
    // A tag sequence (a subdivision's flag): tags, then their end.
    if chars.get(end).is_some_and(|c| tag(*c)) {
        while chars.get(end).is_some_and(|c| tag(*c)) {
            end += 1;
        }
        (chars.get(end) == Some(&TAG_END)).then_some(end + 1)
    } else {
        Some(end)
    }
}

fn regional(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}
fn skin_tone(c: char) -> bool {
    matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}
fn tag(c: char) -> bool {
    matches!(c, '\u{E0020}'..='\u{E007E}')
}
fn modifier_base(c: char) -> bool {
    matches!(
        c.emoji_status(),
        EmojiStatus::EmojiModifierBase | EmojiStatus::EmojiPresentationAndModifierBase
    )
}
/// An emoji character that can stand alone or start a sequence.
fn pictograph(c: char) -> bool {
    if c.is_ascii() || skin_tone(c) || regional(c) || tag(c) || c == ZWJ || c == VS16 {
        return false;
    }
    c.is_emoji_char()
        || (matches!(c, '\u{1F000}'..='\u{1FFFD}')
            && c.general_category() == GeneralCategory::Unassigned)
}

/// Whether `m` may be reacted to from `a`, of whose addresses `own` lists
/// the aliases it receives at besides, having sent it `sent` already:
/// Gmail's limits (see the module).
pub fn offered(m: &Mail, a: &Account, own: &[String], sent: usize) -> bool {
    if m.pending
        || m.message_id.trim().is_empty()
        || m.reaction().is_some()
        || matches!(m.folder, Folder::Drafts | Folder::Junk | Folder::Trash)
        || !m.list_id().is_empty()
        || !m.list_unsubscribe.is_empty()
        || m.automatic()
        || sent >= MOST_OWN
    {
        return false;
    }
    let mut addressed = Vec::new();
    for list in [m.to.as_str(), m.cc()] {
        for (_, email) in crate::sync::smtp::recipients(list).unwrap_or_default() {
            let email = email.to_lowercase();
            if !addressed.contains(&email) {
                addressed.push(email);
            }
        }
    }
    if addressed.len() > MOST_RECIPIENTS {
        return false;
    }
    let mine: Vec<&str> = std::iter::once(a.email.as_str())
        .chain(a.identities.iter().map(|i| i.email.as_str()))
        .chain(own.iter().map(String::as_str))
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .collect();
    addressed.iter().any(|email| {
        mine.iter().any(|o| {
            o.eq_ignore_ascii_case(email) || crate::manage::subaddress::tag_of(email, o).is_some()
        })
    })
}

/// One emoji a message was reacted with, and by whom.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reacted {
    pub emoji: String,
    /// The names of those who reacted with it, in the order they did.
    pub people: Vec<String>,
    /// You did too.
    pub mine: bool,
}

/// What the reader shows of a message's reactions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reactions {
    /// Each emoji once, in the order first used.
    pub emoji: Vec<Reacted>,
    /// How many reactions you sent it.
    pub sent: usize,
}

/// `reactions` (the rows reacting to one message; copies of a message in
/// several folders count once) gathered by emoji. A sender reacting with
/// the same emoji again counts once. Yours are those in Sent or from one
/// of `own`, the account's addresses.
pub fn gather(reactions: &[Mail], own: &[&str]) -> Reactions {
    let mut out = Reactions::default();
    let mut seen = std::collections::HashSet::new();
    let mut counted = std::collections::HashSet::new();
    for m in reactions {
        let Some(r) = m.reaction() else {
            continue;
        };
        let key = if m.message_id.is_empty() {
            m.id.clone()
        } else {
            m.message_id.clone()
        };
        if !seen.insert(key) {
            continue;
        }
        let mine = m.folder == Folder::Sent || own.iter().any(|o| o.eq_ignore_ascii_case(&m.from));
        if mine {
            out.sent += 1;
        }
        let who = if mine {
            String::new()
        } else {
            m.from.to_lowercase()
        };
        for emoji in r.emoji.iter() {
            if !counted.insert((who.clone(), emoji.to_string())) {
                continue;
            }
            let i = match out.emoji.iter().position(|e| e.emoji == **emoji) {
                Some(i) => i,
                None => {
                    out.emoji.push(Reacted {
                        emoji: emoji.to_string(),
                        ..Default::default()
                    });
                    out.emoji.len() - 1
                }
            };
            let entry = &mut out.emoji[i];
            if mine {
                entry.mine = true;
            } else {
                let name = if m.sender.trim().is_empty() {
                    m.from.to_string()
                } else {
                    m.sender.to_string()
                };
                entry.people.push(name);
            }
        }
    }
    out
}

/// `id` in angle brackets, as Message-ID and In-Reply-To write it.
pub fn bracketed(id: &str) -> String {
    let id = id
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim();
    if id.is_empty() {
        String::new()
    } else {
        format!("<{id}>")
    }
}

impl Backend {
    /// The reactions kept for `m` in its account (`gather`).
    pub fn reactions_to(&self, a: &Account, m: &Mail) -> Result<Reactions> {
        let target = bracketed(&m.message_id);
        if target.is_empty() {
            return Ok(Reactions::default());
        }
        let rows = self.store.reactions_to(&a.id, &target)?;
        let own: Vec<&str> = std::iter::once(a.email.as_str())
            .chain(a.identities.iter().map(|i| i.email.as_str()))
            .collect();
        Ok(gather(&rows, &own))
    }

    /// Reacts to `m` with `emoji` (`reaction_draft`).
    pub fn send_reaction(&self, a: &Account, m: &Mail, emoji: &str) -> Result<()> {
        self.send(a, &self.reaction_draft(a, m, emoji)?)
    }

    /// The reaction to `m` with `emoji`, from the address it came to, to
    /// everyone it went to (as Gmail does): a reply carrying the reaction
    /// both ways (`Draft::reaction`), without signature, quote or receipts.
    pub fn reaction_draft(&self, a: &Account, m: &Mail, emoji: &str) -> Result<Draft> {
        ensure!(is_emoji(emoji), t!("manage-reactions-not-an-emoji"));
        let mut d = self.write_draft(
            a,
            Some(Answering {
                mail: m,
                all: true,
                quote: None,
            }),
            DraftText::default(),
        )?;
        d.body = emoji.to_owned();
        d.formatted = false;
        d.html.clear();
        d.signature.clear();
        d.signature_html.clear();
        d.read_receipt = Some(false);
        d.delivery_receipt = Some(false);
        // A reaction doesn't mark the message answered.
        d.original.clear();
        d.reaction = emoji.to_owned();
        Ok(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::Provider;

    #[test]
    fn signs_are_text_until_a_selector_says_otherwise() {
        for emoji in ["😀", "❤️", "↗️", "☝🏽", "1️⃣", "🇫🇷", "👩‍💻", "❤‍🔥", "\u{1FAEF}"]
        {
            assert_eq!(presentation(emoji), Some(true), "{emoji:?}");
        }
        for text in ["❤", "↗", "™", "©", "✔", "😀\u{FE0E}", "❤\u{FE0E}"] {
            assert_eq!(presentation(text), Some(false), "{text:?}");
        }
        for neither in ["", "a", "1", "é", "♞", "漢", "🇫", "ᚠ"] {
            assert_eq!(presentation(neither), None, "{neither:?}");
        }
    }

    #[test]
    fn emoji_sequences_are_told_from_other_text() {
        for yes in [
            "👍",
            "☹",
            "☹️",
            "👍🏽",
            "❤️",
            "🇫🇷",
            "1️⃣",
            "#⃣",
            "👩‍💻",
            "👨‍👩‍👧‍👦",
            "🏴󠁧󠁢󠁳󠁣󠁴󠁿",
            "🫨",
            "\u{1FAEF}",
        ] {
            assert!(is_emoji(yes), "{yes:?}");
        }
        for no in [
            "",
            "A",
            "1",
            "#",
            "👍👍",
            "👍 ",
            "🏽",
            "🇫",
            "\u{200D}",
            "😀🏻",
            "👩‍",
            "👩‍‍👨",
            ":)",
            "👍\u{FE0E}",
        ] {
            assert!(!is_emoji(no), "{no:?}");
        }
        assert!(!is_emoji(&"👍".repeat(20)));
    }

    fn mail(to: &str) -> Mail {
        let mut m = Mail {
            id: "a:1".into(),
            from: "ana@example.com".into(),
            sender: "Ana".into(),
            to: to.into(),
            message_id: "<1@example.com>".into(),
            ..Mail::default()
        };
        m.set_cc("");
        m
    }

    #[test]
    fn reactions_are_offered_within_gmails_limits() {
        let mut a = Account::new(Provider::Imap);
        a.email = "me@example.com".into();
        assert!(offered(&mail("me@example.com"), &a, &[], 0));
        assert!(offered(&mail("Me+news@Example.com"), &a, &[], 0));
        assert!(!offered(&mail("me@example.com"), &a, &[], MOST_OWN));
        // Not addressed to you (a Bcc, a list).
        assert!(!offered(&mail("bo@example.com"), &a, &[], 0));
        // Unless to an alias of yours.
        assert!(offered(
            &mail("alias@relay.example"),
            &a,
            &["alias@relay.example".into()],
            0
        ));
        let many: Vec<String> = (0..MOST_RECIPIENTS)
            .map(|i| format!("p{i}@example.com"))
            .collect();
        assert!(!offered(
            &mail(&format!("me@example.com, {}", many.join(", "))),
            &a,
            &[],
            0
        ));
        let mut list = mail("me@example.com");
        list.set_list_id("team.example.com");
        assert!(!offered(&list, &a, &[], 0));
        let mut reaction = mail("me@example.com");
        reaction.set_reaction(Some(Reaction {
            to: "<0@example.com>".into(),
            emoji: vec!["👍".into()].into(),
        }));
        assert!(!offered(&reaction, &a, &[], 0));
    }

    #[test]
    fn reactions_gather_by_emoji_and_person() {
        let reacting = |id: &str, from: &str, folder: Folder, emoji: &[&str]| {
            let mut m = Mail {
                id: id.into(),
                from: from.into(),
                sender: from.split('@').next().unwrap_or_default().into(),
                folder,
                message_id: format!("<{id}@x>"),
                ..Mail::default()
            };
            m.set_reaction(Some(Reaction {
                to: "<1@example.com>".into(),
                emoji: emoji.iter().map(|e| SharedStr::from(*e)).collect(),
            }));
            m
        };
        let rows = vec![
            reacting("r1", "bo@example.com", Folder::Inbox, &["👍"]),
            // Its copy under another label.
            reacting("r1", "bo@example.com", Folder::All, &["👍"]),
            reacting("r2", "bo@example.com", Folder::Inbox, &["👍", "🎉"]),
            reacting("r3", "cy@example.com", Folder::Inbox, &["👍"]),
            reacting("r4", "me@example.com", Folder::Sent, &["🎉"]),
        ];
        let g = gather(&rows, &["me@example.com"]);
        assert_eq!(g.sent, 1);
        assert_eq!(
            g.emoji,
            vec![
                Reacted {
                    emoji: "👍".into(),
                    people: vec!["bo".into(), "cy".into()],
                    mine: false
                },
                Reacted {
                    emoji: "🎉".into(),
                    people: vec!["bo".into()],
                    mine: true
                },
            ]
        );
    }

    /// A reaction answers everyone, from the address the message came to,
    /// with nothing but the emoji, and leaves the message unanswered.
    #[test]
    fn a_reaction_is_a_bare_reply_to_everyone() {
        use crate::manage::model::Identity;
        let dir = crate::sys::temp_dir().join(format!("picacho-react-{}", uuid::Uuid::new_v4()));
        let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = crate::manage::store::Store::open_with_keys(&dir, keys).unwrap();
        let b = Backend::new(std::sync::Arc::new(store));
        let mut a = Account::new(Provider::Imap);
        a.email = "me@example.com".into();
        a.identities.push(Identity {
            id: "sales".into(),
            email: "sales@example.com".into(),
            ..Identity::default()
        });
        b.store.save_account(&a).unwrap();
        let options = crate::manage::composing::ComposeOptions {
            signature: "Me".into(),
            ..Default::default()
        };
        b.store
            .set_preference(
                crate::manage::composing::PREFERENCE,
                &serde_json::to_string(&options).unwrap(),
            )
            .unwrap();
        let mut m = mail("sales@example.com, Cy <cy@example.com>");
        m.account = a.id.as_str().into();
        m.subject = "Lunch".into();
        m.body = Some("Friday?".to_owned()).into();
        let d = b.reaction_draft(&a, &m, "👍").unwrap();
        assert_eq!(d.subject, "Re: Lunch");
        assert_eq!(d.identity, "sales");
        assert_eq!(d.to, "Ana <ana@example.com>");
        assert_eq!(d.cc, "Cy <cy@example.com>");
        assert_eq!(d.reply_id, "<1@example.com>");
        assert_eq!((d.body.as_str(), d.reaction.as_str()), ("👍", "👍"));
        assert!(d.signature.is_empty() && d.original.is_empty() && !d.formatted);
        assert_eq!(
            (d.read_receipt, d.delivery_receipt),
            (Some(false), Some(false))
        );
        assert!(b.reaction_draft(&a, &m, "nice").is_err());
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn message_ids_are_bracketed_once() {
        assert_eq!(bracketed(" <a@b> "), "<a@b>");
        assert_eq!(bracketed("a@b"), "<a@b>");
        assert_eq!(bracketed("<>"), "");
    }
}
