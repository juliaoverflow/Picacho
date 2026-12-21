//! RFC 9979's keywords in the window (`manage::keywords`): a starred
//! message's flag color, in its star and its menu; muting and watching a
//! conversation carried to its messages' keywords; `$new` and `$notify`
//! cleared as a message is opened; and the reader's line for what the
//! server says of a message (sent automatically, imported, checked,
//! through a masked address, unsubscribed from).
use super::*;
use crate::manage::keywords::{FlagColor, Keywords, kept_by};

/// The color a star is drawn in: Picacho's own without a flag color (the
/// one RFC 9979 calls red, as Apple Mail draws it), else the color's hue.
pub(in crate::display::ui) fn star_color(m: &Mail, c: Colors) -> u32 {
    match m.flag_color() {
        None | Some(FlagColor::Red) => STAR,
        Some(color) => color_hue(color).solid(c),
    }
}

fn color_hue(color: FlagColor) -> Hue {
    match color {
        FlagColor::Red => Hue::Red,
        FlagColor::Orange => Hue::Orange,
        FlagColor::Yellow => Hue::Amber,
        FlagColor::Green => Hue::Green,
        FlagColor::Blue => Hue::Blue,
        FlagColor::Purple => Hue::Violet,
        FlagColor::Gray => Hue::Slate,
    }
}

/// What a flag color is called here: the one without bits is the
/// standard star.
pub(in crate::display::ui) fn color_name(color: FlagColor) -> &'static str {
    match color {
        FlagColor::Red => t!("keywords-flag-standard"),
        other => other.label(),
    }
}

impl MailApp {
    /// Whether `m`'s server keeps the keywords set here.
    fn keeps_keywords(&self, account: &str) -> bool {
        self.accounts.iter().any(|a| a.id == account && kept_by(a))
    }
    /// Carries a mute or watch of `m`'s conversation, made here, to its
    /// messages' keywords where their servers keep them (RFC 9979 §7.2,
    /// §7.6): `add` on the conversation's listed messages, `remove` from
    /// those and every cached one carrying it, as unmuting must.
    pub(in crate::display::ui) fn mark_thread(
        &mut self,
        m: &Mail,
        add: Keywords,
        remove: Keywords,
        cx: &mut Context<Self>,
    ) {
        let keys = self.org.conversation_keys(m);
        let entries = self.messages.entries();
        let listed: Vec<String> = self
            .listed_conversation(m)
            .into_iter()
            .map(|i| &entries[i])
            .filter(|e| self.keeps_keywords(e.account()))
            .map(|e| e.id.to_string())
            .collect();
        let others: Vec<String> = self
            .org
            .overlay
            .marks
            .ids(keys.iter().map(String::as_str), remove)
            .into_iter()
            .filter(|id| !listed.contains(id))
            .collect();
        let all: Vec<String> = listed.iter().chain(&others).cloned().collect();
        // Followed here until another app changes it (`follow_marks`).
        if let Some(key) = keys.first() {
            if add.is_empty() {
                self.org.mirrored.remove(key);
            } else if !listed.is_empty() {
                self.org.mirrored.insert(key.clone(), false);
            }
        }
        Arc::make_mut(&mut self.org.overlay.marks).mark(&keys, &all, add, remove);
        let change = Change::Keywords { add, remove };
        if !listed.is_empty() {
            self.apply(listed, change.clone(), cx);
        }
        if others.is_empty() {
            return;
        }
        let accounts = self.accounts.clone();
        self.task(
            cx,
            move |b| {
                let mut by_account: HashMap<String, Vec<Mail>> = HashMap::new();
                for id in &others {
                    if let Some(m) = b.store.message(id)? {
                        by_account.entry(m.account.to_string()).or_default().push(m);
                    }
                }
                for (account, mails) in by_account {
                    if let Some(a) = accounts.iter().find(|a| a.id == account) {
                        b.change_many(a, &mails, change.clone())?;
                    }
                }
                Ok(())
            },
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
            },
        );
    }
    /// Reads again which conversations their messages' keywords mute or
    /// follow (`ThreadMarks`), after a check brought new keywords.
    pub(in crate::display::ui) fn reload_thread_marks(&mut self, cx: &mut Context<Self>) {
        let threads = self.org.overlay.threads.clone();
        self.task(
            cx,
            move |b| {
                Ok(crate::manage::thread_marks::ThreadMarks::load(
                    &b.store, &threads,
                ))
            },
            |this, marks, cx| {
                if let Ok(marks) = marks {
                    this.org.overlay.marks = Arc::new(marks);
                    if this.org.follow_marks() {
                        this.save_org(cx);
                        this.filter(cx);
                    }
                    cx.notify();
                }
            },
        );
    }
    /// Clears `$new` and `$notify` from a message as it's opened (RFC 9979
    /// §7.7: it no longer needs the attention they asked for).
    pub(in crate::display::ui) fn clear_seen_keywords(&mut self, m: &Mail, cx: &mut Context<Self>) {
        let seen = m.keywords().intersection(Keywords::CLEARED_ON_OPEN);
        if seen.is_empty() || !self.keeps_keywords(&m.account) {
            return;
        }
        self.apply(
            vec![m.id.clone()],
            Change::Keywords {
                add: Keywords::NONE,
                remove: seen,
            },
            cx,
        );
    }
    /// The Star Color submenu: a starred message's flag colors (RFC 9979
    /// §3), each named, where its server keeps keywords.
    pub(in crate::display::ui) fn star_color_entries(&self, m: &Mail) -> Vec<Entry> {
        if !m.starred || !self.keeps_keywords(&m.account) {
            return Vec::new();
        }
        let c = self.colors();
        let now = m.flag_color().unwrap_or(FlagColor::Red);
        FlagColor::ALL
            .into_iter()
            .map(|color| Entry::Item {
                label: color_name(color).into(),
                icon: "",
                action: Action::Apply(
                    vec![m.id.clone()],
                    Change::Keywords {
                        add: color.keywords(),
                        remove: Keywords::FLAG_COLOR.without(color.keywords()),
                    },
                ),
                checked: color == now,
                danger: false,
                swatch: Some(match color {
                    FlagColor::Red => STAR,
                    other => color_hue(other).solid(c),
                }),
            })
            .collect()
    }
    /// What the server says of a message beyond its marks, for the reader:
    /// each an icon and a sentence.
    fn keyword_facts(m: &Mail) -> Vec<(&'static str, &'static str)> {
        let k = m.keywords();
        [
            (
                Keywords::IS_TRUSTED,
                "shield",
                t!("keywords-verified-by-provider"),
            ),
            (
                Keywords::AUTOSENT,
                "send",
                t!("keywords-sent-automatically"),
            ),
            (
                Keywords::MASKED_EMAIL,
                "alias",
                t!("keywords-masked-address"),
            ),
            (Keywords::IMPORTED, "download", t!("keywords-imported")),
            (
                Keywords::UNSUBSCRIBED,
                "bell-off",
                t!("keywords-unsubscribed"),
            ),
        ]
        .into_iter()
        .filter(|(bit, ..)| k.contains(*bit))
        .map(|(_, icon, text)| (icon, text))
        .collect()
    }
    /// The reader's line of `keyword_facts`, where there are any.
    pub(in crate::display::ui) fn keyword_line(&self, m: &Mail) -> Option<AnyElement> {
        let facts = Self::keyword_facts(m);
        if facts.is_empty() {
            return None;
        }
        let c = self.colors();
        Some(
            div()
                .id("keyword-facts")
                .debug_selector(|| "keyword-facts".into())
                .mt_3()
                .flex()
                .flex_wrap()
                .gap_3()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .children(facts.into_iter().map(|(icon, text)| {
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(icon_el(icon, 13., c.muted))
                        .child(text)
                }))
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::two_accounts;
    use super::*;
    use std::prelude::v1::test;

    /// On an IMAP account a starred message's menu offers its seven flag
    /// colors, the one it has checked; muting its conversation marks its
    /// listed messages `$muted` at once, unmuting takes it off; and opening
    /// `$new` mail clears the mark.
    #[gpui::test]
    fn star_colors_and_mutes_in_the_window(cx: &mut gpui::TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        view.update_in(cx, |this, _, cx| {
            let id = this.messages.entries()[0].id.to_string();
            this.messages.update(&id, |m| {
                m.starred = true;
                m.set_keywords(FlagColor::Purple.keywords().union(Keywords::NEW));
            });
            let m = this.messages.find(&id).unwrap().to_mail();
            let entries = this.star_color_entries(&m);
            let labels: Vec<(String, bool)> = entries
                .iter()
                .filter_map(|e| match e {
                    Entry::Item { label, checked, .. } => Some((label.to_string(), *checked)),
                    Entry::Separator => None,
                })
                .collect();
            assert_eq!(labels.len(), 7);
            assert_eq!(labels[0], ("Standard".to_owned(), false));
            assert_eq!(labels[5], ("Purple".to_owned(), true));

            this.mark_thread(&m, Keywords::MUTED, Keywords::FOLLOWED, cx);
            let muted = this.messages.find(&id).unwrap().to_mail();
            assert!(muted.keywords().muted() && this.org.is_muted(&muted));
            this.mark_thread(&muted, Keywords::NONE, Keywords::MUTED, cx);
            let unmuted = this.messages.find(&id).unwrap().to_mail();
            assert!(!unmuted.keywords().contains(Keywords::MUTED));
            assert!(!this.org.is_muted(&unmuted));

            this.clear_seen_keywords(&unmuted, cx);
            let opened = this.messages.find(&id).unwrap().to_mail();
            assert!(!opened.keywords().contains(Keywords::NEW));
            assert_eq!(opened.flag_color(), Some(FlagColor::Purple));
        });
    }

    /// A star takes its flag's color, and Picacho's own without one; an
    /// unstarred message has none whatever its bits.
    #[test]
    fn stars_take_their_flag_color() {
        let c = Colors::new(false, Accent::Green);
        let mut m = Mail {
            starred: true,
            ..Default::default()
        };
        assert_eq!(star_color(&m, c), STAR);
        m.set_keywords(FlagColor::Blue.keywords());
        assert_eq!(star_color(&m, c), Hue::Blue.solid(c));
        assert_eq!(m.flag_color(), Some(FlagColor::Blue));
        m.starred = false;
        assert_eq!(m.flag_color(), None);
        m.set_keywords(
            Keywords::IS_TRUSTED
                .union(Keywords::UNSUBSCRIBED)
                .union(Keywords::MUTED),
        );
        let icons: Vec<&str> = MailApp::keyword_facts(&m)
            .into_iter()
            .map(|(i, _)| i)
            .collect();
        assert_eq!(icons, ["shield", "bell-off"]);
    }
}
