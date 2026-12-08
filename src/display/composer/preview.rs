//! The formatted message's Preview as it will be sent: its equations
//! drawn (Settings → Composing → Render LaTeX math), made off the UI
//! thread once for each version of the message, and its code blocks
//! colored by the preview's own highlighter in the chosen code colors.
use super::*;
use crate::manage::typeset::{self, code::TokenStyle};
use std::sync::Arc;

/// What colors the preview's code blocks: the text view keeps a block's
/// highlights while it is handed the same `Arc`.
pub(super) type PreviewHighlighter = dyn Fn(&gpui_base::text::CodeBlock) -> Vec<(std::ops::Range<usize>, HighlightStyle)>
    + Send
    + Sync;

/// The preview's made HTML: a hash of the HTML and settings it was made
/// from, and it once made.
#[derive(Default)]
pub(super) struct TypesetPreview {
    key: u64,
    html: Option<SharedString>,
    /// The editor's HTML, by the editor and its revision: written out
    /// once a change, not each frame the preview is drawn.
    written: Option<((gpui::EntityId, u64), SharedString)>,
}

impl Composer {
    /// The formatted message as the preview shows it: its equations drawn,
    /// once made; until then (and with math off) as written.
    pub(super) fn typeset_preview(&self, cx: &mut Context<Self>) -> SharedString {
        use std::hash::{Hash as _, Hasher as _};
        let at = (self.rich.entity_id(), self.rich.read(cx).revision);
        let written = self
            .typeset_preview
            .borrow()
            .written
            .as_ref()
            .filter(|(seen, _)| *seen == at)
            .map(|(_, html)| html.clone());
        let html: SharedString = match written {
            Some(html) => html,
            None => {
                let html: SharedString = self.rich.read(cx).html().into();
                self.typeset_preview.borrow_mut().written = Some((at, html.clone()));
                html
            }
        };
        let options = self.options.typeset();
        if !options.math {
            return html;
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        html.hash(&mut hasher);
        options.math.hash(&mut hasher);
        let key = hasher.finish();
        let mut cached = self.typeset_preview.borrow_mut();
        if cached.key == key {
            return cached.html.clone().unwrap_or(html);
        }
        // Made off this thread: drawing equations takes a moment each.
        cached.key = key;
        cached.html = None;
        let source = html.to_string();
        let made = cx
            .background_executor()
            .spawn(async move { typeset::preview_html(&source, options) });
        cx.spawn(async move |this, cx| {
            let made = made.await;
            let _ = this.update(cx, |this, cx| {
                let mut cached = this.typeset_preview.borrow_mut();
                if cached.key == key {
                    cached.html = Some(made.into());
                    drop(cached);
                    cx.notify();
                }
            });
        })
        .detach();
        html
    }

    /// The preview's code highlighter, in the code colors chosen (or, where
    /// they wouldn't read on the app's colors, `typeset::preview_theme`'s),
    /// made once for each.
    pub(super) fn preview_highlighter(&self) -> Arc<PreviewHighlighter> {
        let dark = luminance(self.colors.surface) < 0.5;
        let theme = typeset::preview_theme(self.options.code_theme, dark);
        let mut kept = self.preview_highlighter.borrow_mut();
        if let Some((t, h)) = kept.as_ref()
            && *t == theme
        {
            return h.clone();
        }
        let highlighter: Arc<PreviewHighlighter> = Arc::new(move |block| {
            let language = block.lang();
            let code = block.code();
            typeset::preview_spans(language.as_deref(), &code, theme)
                .into_iter()
                .map(|(range, style)| (range, highlight_style(&style)))
                .collect()
        });
        *kept = Some((theme, highlighter.clone()));
        highlighter
    }
}

/// How bright a `0xRRGGBB` color is (relative luminance, 0 to 1).
fn luminance(color: u32) -> f32 {
    let [_, r, g, b] = color.to_be_bytes();
    crate::manage::richtext::Color::rgb(r, g, b).luminance()
}

/// A token's look, in the text view's terms.
fn highlight_style(style: &TokenStyle) -> HighlightStyle {
    HighlightStyle {
        color: style.color.map(|c| {
            let rgba: Rgba = rgb(u32::from_be_bytes([0, c.r, c.g, c.b]));
            rgba.into()
        }),
        font_weight: style.bold.then_some(FontWeight::BOLD),
        font_style: style.italic.then_some(FontStyle::Italic),
        underline: style.underline.then(|| UnderlineStyle {
            thickness: px(1.),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn tokens_look_as_sent() {
        let s = highlight_style(&TokenStyle {
            color: Some(crate::manage::richtext::Color::rgb(255, 0, 0)),
            bold: true,
            italic: false,
            underline: true,
        });
        let red: Hsla = rgb(0xff0000).into();
        assert_eq!(s.color, Some(red));
        assert_eq!(s.font_weight, Some(FontWeight::BOLD));
        assert_eq!(s.font_style, None);
        assert!(s.underline.is_some());
        assert!(luminance(0x242831) < 0.5 && luminance(0xffffff) > 0.5);
    }
}
