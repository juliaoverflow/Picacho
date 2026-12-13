//! What a plugin may draw: a tree of a few kinds of nodes Picacho draws
//! itself, in its own style. A plugin never draws pixels or markup, so it
//! can't pass for Picacho's own controls outside its panel, and every text
//! is plain. Read leniently (a node of a kind not known here is left out,
//! so newer plugins still show on older Picacho) but bounded: depth, nodes,
//! and each text's length.
use serde::Deserialize;

use super::manifest::one_line;

const MAX_NODES: usize = 200;
const MAX_DEPTH: usize = 4;
const MAX_TEXT: usize = 2000;
const MAX_LABEL: usize = 80;
const MAX_URL: usize = 2048;
const MAX_OPTIONS: usize = 12;
/// The longest id of an input or action.
pub const MAX_KEY: usize = 64;
/// The most badges one message gets from a plugin, and their length.
pub const MAX_BADGES: usize = 3;
const MAX_BADGE: usize = 24;

/// A badge's or text's color, from the theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextStyle {
    #[default]
    Body,
    Muted,
    Strong,
    Mono,
}

/// One choice of a `Select`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

/// A node of a panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Heading(String),
    Text {
        text: String,
        style: TextStyle,
        tone: Tone,
    },
    /// A label and its value on a row.
    Field {
        label: String,
        value: String,
    },
    Badge {
        text: String,
        tone: Tone,
    },
    /// Opens `url` (http or https) in the browser when pressed.
    Link {
        text: String,
        url: String,
    },
    /// Sends the plugin `action` with the panel's inputs when pressed.
    Button {
        text: String,
        action: String,
        primary: bool,
    },
    Input {
        id: String,
        label: String,
        value: String,
        multiline: bool,
        placeholder: String,
    },
    Select {
        id: String,
        label: String,
        options: Vec<Choice>,
        value: String,
    },
    Divider,
    /// Its children side by side, wrapping.
    Row(Vec<Node>),
    Section {
        title: String,
        children: Vec<Node>,
    },
}

/// A panel as the plugin last drew it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Panel {
    pub nodes: Vec<Node>,
    /// Nodes left out: unknown, malformed, or past the bounds.
    pub dropped: usize,
}

impl Panel {
    /// The inputs and selects in it, with their first values.
    pub fn inputs(&self) -> Vec<(&str, &str)> {
        fn walk<'a>(nodes: &'a [Node], out: &mut Vec<(&'a str, &'a str)>) {
            for n in nodes {
                match n {
                    Node::Input { id, value, .. } | Node::Select { id, value, .. } => {
                        out.push((id, value))
                    }
                    Node::Row(children) | Node::Section { children, .. } => walk(children, out),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.nodes, &mut out);
        out
    }
    /// Whether it has a button sending `action`.
    pub fn has_action(&self, action: &str) -> bool {
        fn walk(nodes: &[Node], action: &str) -> bool {
            nodes.iter().any(|n| match n {
                Node::Button { action: a, .. } => a == action,
                Node::Row(children) | Node::Section { children, .. } => walk(children, action),
                _ => false,
            })
        }
        walk(&self.nodes, action)
    }
}

/// A badge on a message's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    pub text: String,
    pub tone: Tone,
}

#[derive(Deserialize)]
struct BadgeFile {
    text: String,
    #[serde(default)]
    tone: Tone,
}

/// `value`'s badges, at most `MAX_BADGES`, each one short line.
pub fn badges(value: serde_json::Value) -> Vec<Badge> {
    let Ok(list) = serde_json::from_value::<Vec<serde_json::Value>>(value) else {
        return Vec::new();
    };
    list.into_iter()
        .filter_map(|v| serde_json::from_value::<BadgeFile>(v).ok())
        .map(|b| Badge {
            text: one_line(&b.text, MAX_BADGE),
            tone: b.tone,
        })
        .filter(|b| !b.text.is_empty())
        .take(MAX_BADGES)
        .collect()
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum NodeFile {
    Heading {
        text: String,
    },
    Text {
        text: String,
        #[serde(default)]
        style: TextStyle,
        #[serde(default)]
        tone: Tone,
    },
    Field {
        label: String,
        value: String,
    },
    Badge {
        text: String,
        #[serde(default)]
        tone: Tone,
    },
    Link {
        text: String,
        url: String,
    },
    Button {
        text: String,
        action: String,
        #[serde(default)]
        primary: bool,
    },
    Input {
        id: String,
        #[serde(default)]
        label: String,
        #[serde(default)]
        value: String,
        #[serde(default)]
        multiline: bool,
        #[serde(default)]
        placeholder: String,
    },
    Select {
        id: String,
        #[serde(default)]
        label: String,
        options: Vec<OptionFile>,
        #[serde(default)]
        value: String,
    },
    Divider,
    Row {
        children: Vec<serde_json::Value>,
    },
    Section {
        #[serde(default)]
        title: String,
        children: Vec<serde_json::Value>,
    },
}

#[derive(Deserialize)]
struct OptionFile {
    value: String,
    label: String,
}

/// Text kept as written but for controls (other than new lines), at most
/// `max` characters.
fn text(s: &str, max: usize) -> String {
    s.trim()
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .take(max)
        .collect()
}

fn key(s: &str) -> Option<String> {
    let s = s.trim();
    (!s.is_empty() && s.len() <= MAX_KEY && !s.chars().any(char::is_control)).then(|| s.to_owned())
}

/// Whether `url` may be opened from a panel: http or https, with a host.
pub fn openable(url: &str) -> bool {
    url.len() <= MAX_URL
        && url::Url::parse(url)
            .is_ok_and(|u| matches!(u.scheme(), "https" | "http") && u.host_str().is_some())
}

/// A panel from the plugin's `nodes`.
pub fn panel(nodes: Vec<serde_json::Value>) -> Panel {
    let mut panel = Panel::default();
    let mut budget = MAX_NODES;
    panel.nodes = read_nodes(nodes, 1, &mut budget, &mut panel.dropped);
    panel
}

fn read_nodes(
    values: Vec<serde_json::Value>,
    depth: usize,
    budget: &mut usize,
    dropped: &mut usize,
) -> Vec<Node> {
    let mut out = Vec::new();
    for value in values {
        if *budget == 0 {
            *dropped += 1;
            continue;
        }
        match read_node(value, depth, budget, dropped) {
            Some(node) => {
                *budget -= 1;
                out.push(node);
            }
            None => *dropped += 1,
        }
    }
    out
}

fn read_node(
    value: serde_json::Value,
    depth: usize,
    budget: &mut usize,
    dropped: &mut usize,
) -> Option<Node> {
    let file: NodeFile = serde_json::from_value(value).ok()?;
    Some(match file {
        NodeFile::Heading { text: t } => Node::Heading(one_line(&t, MAX_LABEL)),
        NodeFile::Text {
            text: t,
            style,
            tone,
        } => Node::Text {
            text: text(&t, MAX_TEXT),
            style,
            tone,
        },
        NodeFile::Field { label, value } => Node::Field {
            label: one_line(&label, MAX_LABEL),
            value: text(&value, MAX_TEXT),
        },
        NodeFile::Badge { text: t, tone } => Node::Badge {
            text: one_line(&t, MAX_LABEL),
            tone,
        },
        NodeFile::Link { text: t, url } => {
            let url = url.trim().to_owned();
            if !openable(&url) {
                return None;
            }
            Node::Link {
                text: one_line(&t, MAX_LABEL),
                url,
            }
        }
        NodeFile::Button {
            text: t,
            action,
            primary,
        } => Node::Button {
            text: one_line(&t, MAX_LABEL),
            action: key(&action)?,
            primary,
        },
        NodeFile::Input {
            id,
            label,
            value,
            multiline,
            placeholder,
        } => Node::Input {
            id: key(&id)?,
            label: one_line(&label, MAX_LABEL),
            value: text(&value, MAX_TEXT),
            multiline,
            placeholder: one_line(&placeholder, MAX_LABEL),
        },
        NodeFile::Select {
            id,
            label,
            options,
            value,
        } => {
            let options: Vec<Choice> = options
                .into_iter()
                .take(MAX_OPTIONS)
                .filter_map(|o| {
                    Some(Choice {
                        value: key(&o.value)?,
                        label: one_line(&o.label, MAX_LABEL),
                    })
                })
                .collect();
            let first = options.first()?.value.clone();
            let value = if options.iter().any(|o| o.value == value) {
                value
            } else {
                first
            };
            Node::Select {
                id: key(&id)?,
                label: one_line(&label, MAX_LABEL),
                options,
                value,
            }
        }
        NodeFile::Divider => Node::Divider,
        NodeFile::Row { children } | NodeFile::Section { children, .. } if depth >= MAX_DEPTH => {
            *dropped += children.len();
            return None;
        }
        NodeFile::Row { children } => Node::Row(read_nodes(children, depth + 1, budget, dropped)),
        NodeFile::Section { title, children } => Node::Section {
            title: one_line(&title, MAX_LABEL),
            children: read_nodes(children, depth + 1, budget, dropped),
        },
    })
}
