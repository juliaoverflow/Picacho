//! A theme's emoji font (`font.emoji`, `manage::emoji_fonts`): fetched when
//! the theme in use asks for another, and what the editor and Settings show
//! of it.
use super::super::theme_editor::{FontChoice, FontRole, ThemeAction};
use super::super::*;
use crate::display::emoji;
use crate::manage::emoji_fonts::{Choice, SILLYMOJI, SILLYMOJI_EXTENDED, SYSTEM};
use std::sync::atomic::AtomicU64;

/// Shown in the editor, in the font chosen.
const SAMPLE: &str = "😀 🥹 😎 👋🏽 🌵 🦎 🌮 🚀 🎉 ❤️ 1️⃣ 🏳️‍🌈";
/// After `SAMPLE` for a font with more than emoji.
const EXTENDED_SAMPLE: &str = " ♞ 🂡 🀄 🨀 ᚠ";

/// Why the theme's emoji font isn't used.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Problem {
    NotDownloaded,
    NotInstalled,
    NoEmoji,
}

#[derive(Default)]
pub(in crate::display::ui) struct ThemeEmoji {
    /// What was last fetched; None before the first theme is applied, or to
    /// fetch it again.
    choice: Option<Choice>,
    /// Counts the fetches: one started before the choice changed is let go.
    fetch: u64,
    fetching: bool,
    received: Arc<AtomicU64>,
    problem: Option<Problem>,
    /// The installed fonts that have emoji, once read.
    installed: Option<Vec<String>>,
}

/// The chosen font's face, downloaded first if need be; None for the
/// system's.
fn fetch(
    store: &Store,
    choice: &Choice,
    received: &AtomicU64,
) -> Result<Option<Arc<emoji::Face>>, Problem> {
    let face = match choice {
        Choice::System => return Ok(None),
        // Tests don't download.
        Choice::Ours(_) if cfg!(test) => return Ok(None),
        Choice::Installed(name) => {
            let font = crate::display::html::installed_font(name).ok_or(Problem::NotInstalled)?;
            emoji::Face::new(font)
        }
        Choice::Ours(font) => {
            let bytes = font.read(store, received).map_err(|e| {
                eprintln!("Picacho: no emoji font: {e:#}");
                Problem::NotDownloaded
            })?;
            emoji::Face::from_bytes(bytes)
        }
    };
    face.map(|face| Some(Arc::new(face)))
        .ok_or(Problem::NoEmoji)
}

impl MailApp {
    /// Draws emoji in the font of the theme in use, once it's read or
    /// downloaded. The system's are drawn when it can't be.
    pub(in crate::display::ui) fn apply_theme_emoji(&mut self, cx: &mut Context<Self>) {
        // The browser draws a page's emoji itself.
        if cfg!(target_family = "wasm") {
            return;
        }
        let theme = self.theme_in_use();
        let choice = Choice::named(theme.as_ref().and_then(|t| t.font.emoji.as_deref()));
        if self.emoji.choice.as_ref() == Some(&choice) {
            return;
        }
        self.emoji.choice = Some(choice.clone());
        self.emoji.fetch += 1;
        self.emoji.fetching = true;
        self.emoji.problem = None;
        self.emoji.received = Arc::default();
        let ticket = self.emoji.fetch;
        let received = self.emoji.received.clone();
        cx.notify();
        self.task(
            cx,
            move |b| Ok(fetch(&b.store, &choice, &received)),
            move |this, fetched, cx| {
                if this.emoji.fetch != ticket {
                    return;
                }
                this.emoji.fetching = false;
                let fetched = fetched.unwrap_or(Err(Problem::NotDownloaded));
                this.emoji.problem = fetched.as_ref().err().copied();
                emoji::set(fetched.unwrap_or_default());
                emoji::refresh(cx);
                cx.notify();
            },
        );
        self.follow_emoji_download(ticket, cx);
    }

    /// Fetches the font again: after it couldn't be, or on Reload.
    pub(in crate::display::ui) fn retry_theme_emoji(&mut self, cx: &mut Context<Self>) {
        self.emoji.choice = None;
        self.apply_theme_emoji(cx);
    }

    fn follow_emoji_download(&self, ticket: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let fetching = this.update(cx, |this, cx| {
                    let fetching = this.emoji.fetching && this.emoji.fetch == ticket;
                    if fetching {
                        cx.notify();
                    }
                    fetching
                });
                if !fetching.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Finds the installed emoji fonts, off this thread, for the editor's
    /// list, which has only Picacho's own and the system's until then.
    pub(in crate::display::ui) fn find_emoji_fonts(&self, w: &mut Window, cx: &mut Context<Self>) {
        if self.emoji.installed.is_some() || cfg!(target_family = "wasm") {
            return;
        }
        cx.spawn_in(w, async move |this, cx| {
            let names = cx
                .background_executor()
                .spawn(async { crate::display::html::emoji_families() })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.emoji.installed = Some(names);
                this.refresh_font_lists(Some(FontRole::Emoji), w, cx);
            });
        })
        .detach();
    }

    /// What the editor's list of emoji fonts offers.
    pub(in crate::display::ui) fn emoji_choices(&self, current: Option<&str>) -> Vec<FontChoice> {
        let ours = [SILLYMOJI.name, SILLYMOJI_EXTENDED.name];
        let mut choices: Vec<FontChoice> =
            ours.into_iter().map(|n| FontChoice::shown(n, n)).collect();
        choices.push(FontChoice::shown(SYSTEM, t!("emoji-system")));
        let installed = self.emoji.installed.iter().flatten().map(String::as_str);
        for name in installed.chain(current) {
            if !choices.iter().any(|c| c.name.eq_ignore_ascii_case(name)) {
                choices.push(FontChoice::shown(name, name));
            }
        }
        choices
    }

    /// Emoji in the font being chosen, for the editor.
    pub(in crate::display::ui) fn emoji_sample(&self) -> Option<Div> {
        if self.emoji.fetching || self.emoji.problem.is_some() {
            return None;
        }
        let extended = self.emoji.choice == Some(Choice::Ours(&SILLYMOJI_EXTENDED));
        let more = if extended { EXTENDED_SAMPLE } else { "" };
        Some(
            div()
                .debug_selector(|| "emoji-sample".into())
                .text_size(self.colors().ts(20.))
                .line_height(relative(1.5))
                .child(format!("{SAMPLE}{more}")),
        )
    }

    /// How the download goes, or why the system's emoji are used instead.
    pub(in crate::display::ui) fn emoji_note(&self, cx: &Context<Self>) -> Option<Div> {
        let c = self.colors();
        let note = |text: String| {
            div()
                .flex_1()
                .min_w_0()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let choice = self.emoji.choice.as_ref()?;
        let received = self.emoji.received.load(Ordering::Relaxed);
        if let (true, Choice::Ours(font), 1..) = (self.emoji.fetching, choice, received) {
            let percent = (received * 100)
                .checked_div(font.size)
                .unwrap_or(0)
                .min(100);
            return Some(note(t!("emoji-downloading", percent = percent)));
        }
        let problem = self.emoji.problem?;
        let name = match choice {
            Choice::Ours(font) => font.name,
            Choice::System => SYSTEM,
            Choice::Installed(name) => name,
        };
        Some(
            div()
                .debug_selector(|| "emoji-problem".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(icon_el("warning", 14., c.warning))
                .child(note(match problem {
                    Problem::NotDownloaded => t!("emoji-not-downloaded", font = name),
                    Problem::NotInstalled => t!("emoji-not-installed", font = name),
                    Problem::NoEmoji => t!("emoji-none-in-font", font = name),
                }))
                .when(problem == Problem::NotDownloaded, |d| {
                    d.child(self.small_button(
                        "emoji-retry".into(),
                        t!("emoji-try-again"),
                        "refresh",
                        Action::CustomTheme(ThemeAction::RetryEmoji),
                        cx,
                    ))
                }),
        )
    }
}
