//! A message's security label (RFC 7444's SIO-Label): how sensitive its
//! sender says it is, as words and colors to show (the marking) and as a
//! label for software (ESS, X.411, XML), and how servers changed it on the
//! way (SIO-Label-History).
//!
//! It is the sender's claim, signed by no one: shown, printed and carried
//! into answers, never a reason to trust a message more, to open or refuse
//! it, or to protect it less.
//!
//! What the composer offers is the organization's to set
//! (`policy::Policy::security_labels`), each written as the header itself.
use crate::manage::model::{Account, Draft};
use crate::sync::mime::parameters;
use serde::{Deserialize, Serialize};

pub const HEADER: &str = "SIO-Label";
pub const HISTORY_HEADER: &str = "SIO-Label-History";
/// The longest marking kept, in characters.
pub const MAX_MARKING: usize = 200;
/// The longest label for software kept (base64, usually); a longer one is
/// left out, the marking still shown.
pub const MAX_LABEL: usize = 8 * 1024;
/// The longest label type kept: `:ess`, or a URI.
pub const MAX_TYPE: usize = 256;
/// The most labels an organization may offer.
pub const MAX_CONFIGURED: usize = 64;
/// The most changes read from a message's trace.
pub const MAX_HISTORY: usize = 20;
/// The longest text kept of a change (who made it, when, why).
const MAX_HISTORY_TEXT: usize = 300;
/// The least contrast (WCAG's ratio) a marking is drawn with in its own
/// colors: below it, large bold text can't be read.
const MIN_CONTRAST: f32 = 3.0;

/// RFC 7444 §4's color names, with CSS's values and spelling of fuchsia
/// beside the RFC's.
const COLORS: [(&str, u32); 18] = [
    ("aqua", 0x00ffff),
    ("black", 0x000000),
    ("blue", 0x0000ff),
    ("fuschia", 0xff00ff),
    ("fuchsia", 0xff00ff),
    ("gray", 0x808080),
    ("green", 0x008000),
    ("lime", 0x00ff00),
    ("maroon", 0x800000),
    ("navy", 0x000080),
    ("olive", 0x808000),
    ("purple", 0x800080),
    ("red", 0xff0000),
    ("silver", 0xc0c0c0),
    ("teal", 0x008080),
    ("white", 0xffffff),
    ("yellow", 0xffff00),
    ("orange", 0xffa500),
];

/// A label as a message or the organization's policy gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityLabel {
    /// The words to show; empty where there is only `label`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub marking: String,
    /// The marking's colors (0xRRGGBB), where given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fg: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg: Option<u32>,
    /// What `label` is: `:ess`, `:x411`, `:xml` or a URI. Empty without one.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// The label for software, as written.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// The message had more than one, which RFC 7444 §4 forbids: this is
    /// the topmost.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub repeated: bool,
}

/// `text` without control characters and those that reorder or hide what
/// is around them, runs of white space made one space, at most `max`
/// characters.
fn clean(text: &str, max: usize) -> String {
    let shown: String = text
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| {
            !c.is_control()
                && !matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
                    | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
        })
        .collect();
    let shown = shown.split_whitespace().collect::<Vec<_>>().join(" ");
    if shown.chars().count() <= max {
        return shown;
    }
    let mut cut: String = shown.chars().take(max - 1).collect();
    cut.push('…');
    cut
}

/// A color by RFC 7444 §4: `#rrggbb` or one of its names.
fn color(value: &str) -> Option<u32> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        return (hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| u32::from_str_radix(hex, 16).ok())
            .flatten();
    }
    COLORS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(value))
        .map(|(_, c)| *c)
}

type Parameters = [(String, String)];

fn parameter<'a>(given: &'a Parameters, name: &str) -> &'a str {
    given
        .iter()
        .find(|(n, _)| n == name)
        .map_or("", |(_, v)| v.as_str())
}

impl SecurityLabel {
    /// The label a field's value holds, or none where it has neither a
    /// marking nor a typed label (RFC 7444 §4).
    pub fn parse(value: &[u8]) -> Option<Self> {
        Self::from_parameters(&parameters::read(value), "")
    }
    fn from_parameters(given: &Parameters, prefix: &str) -> Option<Self> {
        let get = |name: &str| parameter(given, &format!("{prefix}{name}"));
        let mut out = Self {
            marking: clean(get("marking"), MAX_MARKING),
            ..Self::default()
        };
        // Colors go with a marking, and each of type and label with the
        // other.
        if !out.marking.is_empty() {
            out.fg = color(get("fgcolor"));
            out.bg = color(get("bgcolor"));
        }
        let (kind, label) = (get("type").trim(), get("label").trim());
        if !kind.is_empty()
            && !label.is_empty()
            && kind.len() <= MAX_TYPE
            && label.len() <= MAX_LABEL
            && !label.chars().any(char::is_control)
            && clean(kind, MAX_TYPE) == kind
        {
            out.kind = kind.to_owned();
            out.label = label.to_owned();
        }
        (!out.marking.is_empty() || !out.label.is_empty()).then_some(out)
    }
    /// The label of a message with these SIO-Label fields, topmost first.
    pub fn of_message<T: AsRef<[u8]>>(values: &[T]) -> Option<Self> {
        let mut out = values.iter().find_map(|v| Self::parse(v.as_ref()))?;
        out.repeated = values.len() > 1;
        Some(out)
    }
    /// The field's value, folded, in ASCII.
    pub fn header_value(&self) -> String {
        let hex = |c: Option<u32>| c.map(|c| format!("#{:06x}", c & 0xffffff));
        let (fg, bg) = (hex(self.fg), hex(self.bg));
        let mut given: Vec<(&str, &str)> = Vec::new();
        if !self.marking.is_empty() {
            given.push(("marking", &self.marking));
            given.extend(fg.as_deref().map(|c| ("fgcolor", c)));
            given.extend(bg.as_deref().map(|c| ("bgcolor", c)));
        }
        if !self.label.is_empty() {
            given.push(("type", &self.kind));
            given.push(("label", &self.label));
        }
        parameters::write(HEADER, &given)
    }
    /// The colors it is drawn in, (text, background): its own, black on
    /// white where it says none, the text black or white where its own
    /// can't be read on its background.
    pub fn colors(&self) -> (u32, u32) {
        let (fg, bg) = (self.fg.unwrap_or(0), self.bg.unwrap_or(0xffffff));
        let contrast = |a: u32, b: u32| {
            let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
            crate::manage::summarize::css::contrast(rgb(a), rgb(b))
        };
        if contrast(fg, bg) >= MIN_CONTRAST {
            return (fg, bg);
        }
        let black = contrast(0, bg) >= contrast(0xffffff, bg);
        (if black { 0 } else { 0xffffff }, bg)
    }
    /// The kind of label for software it has, as shown.
    pub fn type_name(&self) -> &str {
        match self.kind.to_ascii_lowercase().as_str() {
            ":ess" => "ESS",
            ":x411" => "X.411",
            ":xml" => "XML",
            _ => &self.kind,
        }
    }
    /// What it is shown as: its marking, or that it has a label of its type.
    pub fn title(&self) -> String {
        if self.marking.is_empty() {
            t!("security-label-unmarked", type = self.type_name())
        } else {
            self.marking.clone()
        }
    }
    /// The security-classification an ESS or X.411 label holds (RFC 2634
    /// §3.2).
    pub fn classification(&self) -> Option<u64> {
        use base64::Engine as _;
        if !matches!(self.kind.to_ascii_lowercase().as_str(), ":ess" | ":x411") {
            return None;
        }
        let text: String = self.label.split_whitespace().collect();
        let ber = base64::engine::general_purpose::STANDARD
            .decode(text)
            .ok()?;
        let (tag, set, _) = element(&ber)?;
        let mut rest = (tag == 0x31).then_some(set)?;
        while !rest.is_empty() {
            let (tag, content, after) = element(rest)?;
            if tag == 0x02 {
                return (!content.is_empty() && content.len() <= 8 && content[0] < 0x80)
                    .then(|| content.iter().fold(0, |n: u64, b| (n << 8) | u64::from(*b)));
            }
            rest = after;
        }
        None
    }
    /// The classification in words: X.411's six, or its number, which only
    /// the label's own policy explains.
    pub fn classification_name(&self) -> Option<String> {
        Some(match self.classification()? {
            0 => t!("security-label-class-unmarked").to_owned(),
            1 => t!("security-label-class-unclassified").to_owned(),
            2 => t!("security-label-class-restricted").to_owned(),
            3 => t!("security-label-class-confidential").to_owned(),
            4 => t!("security-label-class-secret").to_owned(),
            5 => t!("security-label-class-top-secret").to_owned(),
            n => t!("security-label-class-number", number = n.to_string()),
        })
    }
    /// Whether both say the same: their labels for software where both
    /// have one, else their markings.
    pub fn same_as(&self, other: &Self) -> bool {
        let packed = |s: &str| s.split_whitespace().collect::<String>();
        if !self.label.is_empty() && !other.label.is_empty() {
            return self.kind.eq_ignore_ascii_case(&other.kind)
                && packed(&self.label) == packed(&other.label);
        }
        !self.marking.is_empty() && self.marking.to_lowercase() == other.marking.to_lowercase()
    }
}

/// A BER element at the start of `ber` (one-byte tag, definite length):
/// its tag, content and what follows.
fn element(ber: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, rest) = ber.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (len, rest) = match first {
        0..=0x7f => (usize::from(first), rest),
        0x81..=0x82 => {
            let n = usize::from(first & 0x7f);
            let len = rest
                .get(..n)?
                .iter()
                .fold(0, |len, b| (len << 8) | usize::from(*b));
            (len, &rest[n..])
        }
        _ => return None,
    };
    (tag & 0x1f != 0x1f).then_some(())?;
    Some((tag, rest.get(..len)?, &rest[len..]))
}

/// What a server on the way did to a message's label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Add,
    Replace,
    Delete,
}

/// One change a server says it made to a message's label (RFC 7444 §5).
/// Trace information: shown, never acted on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelChange {
    pub change: Change,
    pub by: String,
    /// When, as written.
    pub at: String,
    pub comment: String,
    pub before: Option<SecurityLabel>,
    pub after: Option<SecurityLabel>,
}

/// The changes SIO-Label-History fields record, newest first as they come,
/// those without what RFC 7444 §5 requires left out.
pub fn history<T: AsRef<[u8]>>(values: &[T]) -> Vec<LabelChange> {
    values
        .iter()
        .take(MAX_HISTORY)
        .filter_map(|v| {
            let given = parameters::read(v.as_ref());
            let text = |name| clean(parameter(&given, name), MAX_HISTORY_TEXT);
            let (by, at) = (text("changed-by"), text("changed-at"));
            let change = match parameter(&given, "change").to_ascii_lowercase().as_str() {
                "add" => Change::Add,
                "replace" => Change::Replace,
                "delete" => Change::Delete,
                _ => return None,
            };
            (!by.is_empty() && !at.is_empty()).then(|| LabelChange {
                before: SecurityLabel::from_parameters(&given, "")
                    .filter(|_| change != Change::Add),
                after: SecurityLabel::from_parameters(&given, "new-")
                    .filter(|_| change != Change::Delete),
                change,
                by,
                at,
                comment: text("changed-comment"),
            })
        })
        .collect()
}

impl LabelChange {
    /// The change in words.
    pub fn line(&self) -> String {
        let title = |l: &Option<SecurityLabel>| {
            l.as_ref().map_or_else(
                || t!("security-label-unknown").to_owned(),
                SecurityLabel::title,
            )
        };
        let (by, at) = (self.by.clone(), self.at.clone());
        let mut line = match self.change {
            Change::Add => t!(
                "security-label-added",
                label = title(&self.after),
                by = by,
                date = at
            ),
            Change::Replace => t!(
                "security-label-replaced",
                before = title(&self.before),
                label = title(&self.after),
                by = by,
                date = at
            ),
            Change::Delete => t!(
                "security-label-deleted",
                label = title(&self.before),
                by = by,
                date = at
            ),
        };
        if !self.comment.is_empty() {
            line.push_str(&format!(" ({})", self.comment));
        }
        line
    }
}

/// Starts `d`, an answer to mail labelled `original`, with the label
/// offered that says the same. The original's is noted either way, so the
/// composer can say where the answer's differs.
pub fn start_answer(d: &mut Draft, original: Option<&SecurityLabel>, offered: &[SecurityLabel]) {
    let Some(original) = original.filter(|_| !offered.is_empty()) else {
        return;
    };
    d.security_label = offered.iter().find(|l| l.same_as(original)).cloned();
    d.answered_label = Some(original.clone());
}

/// Gives `d` the label of what it answers where none offered says the same.
pub fn keep_original(d: &mut Draft) {
    if d.security_label.is_none() {
        d.security_label = d.answered_label.clone().map(|l| SecurityLabel {
            repeated: false,
            ..l
        });
    }
}

/// The name of the service `d` would go through, where that service writes
/// the message itself and has no place for a label: Proton's and Tuta's.
pub fn uncarried_by(a: &Account, d: &Draft) -> Option<String> {
    let proton = a.provider == crate::manage::model::Provider::Proton;
    let own_server =
        d.send_as.trim().is_empty() && a.identity(&d.identity).is_some_and(|i| i.smtp.is_some());
    ((proton || a.tuta()) && a.api_sending() && !own_server).then(|| {
        if proton {
            "Proton".to_owned()
        } else {
            a.service_label().to_owned()
        }
    })
}

/// Refuses to send `d` from `a` where its label would be lost.
pub fn check_carried(a: &Account, d: &Draft) -> anyhow::Result<()> {
    if d.security_label.is_some()
        && let Some(service) = uncarried_by(a, d)
    {
        anyhow::bail!(t!("security-label-cant-be-sent", service = service));
    }
    Ok(())
}

#[cfg(test)]
#[path = "security_label_tests.rs"]
mod tests;
