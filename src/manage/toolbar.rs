//! Toolbar layouts: which of a message's actions each toolbar shows, in
//! what order, and (on a desktop) whether their names show beside their
//! icons. Settings → Appearance → Toolbars changes them; what is left off
//! a toolbar stays in the message's menu (its More button, where it has
//! one). Saved as one Store preference; a toolbar never changed keeps
//! following Picacho's default for it, so a later default reaches it.
use super::store::Store;
use serde::{Deserialize, Serialize};

pub const PREFERENCE: &str = "toolbar-layouts";

/// The toolbars that can be laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bar {
    /// Above the open message, in the window (and a desktop's wide
    /// layouts on a tablet).
    Reader,
    /// Below the open message on a phone or tablet, within a thumb's reach.
    MobileReader,
}
impl Bar {
    #[cfg(test)]
    pub const ALL: [Self; 2] = [Self::Reader, Self::MobileReader];
    pub fn label(self) -> &'static str {
        match self {
            Self::Reader => t!("toolbar-bar-reader"),
            Self::MobileReader => t!("toolbar-bar-mobile-reader"),
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Reader => "reader",
            Self::MobileReader => "mobile-reader",
        }
    }
    /// Picacho's own layout of this toolbar.
    pub fn default_tools(self) -> Vec<Tool> {
        use Tool::*;
        match self {
            Self::Reader => vec![
                Reply, ReplyAll, ReplyList, Forward, Spacer, Print, OpenWindow, Archive, Snooze,
                FollowUp, AddToTasks, ToggleRead, Trash,
            ],
            Self::MobileReader => vec![Archive, Trash, MoveToFolder, Snooze, FollowUp, Reply, More],
        }
    }
    /// Every tool this toolbar can show, in the order Settings offers them.
    pub fn offered(self) -> &'static [Tool] {
        use Tool::*;
        match self {
            Self::Reader => &[
                Reply,
                ReplyAll,
                ReplyList,
                Forward,
                Redirect,
                EditAsNew,
                Archive,
                Trash,
                Spam,
                MoveToFolder,
                Snooze,
                FollowUp,
                AddToTasks,
                ToggleRead,
                Star,
                Print,
                OpenWindow,
                ShowOriginal,
                ReadAloud,
                More,
                Spacer,
                Separator,
            ],
            // A phone's bar spreads its buttons evenly: nothing to space.
            Self::MobileReader => &[
                Reply,
                ReplyAll,
                ReplyList,
                Forward,
                Redirect,
                EditAsNew,
                Archive,
                Trash,
                Spam,
                MoveToFolder,
                Snooze,
                FollowUp,
                AddToTasks,
                ToggleRead,
                Star,
                // Shown where the system prints (src/display-mobile/reader.rs).
                Print,
                ShowOriginal,
                ReadAloud,
                More,
            ],
        }
    }
    /// How many tools fit on it at most (a phone's bar is a thumb's width
    /// apart for each).
    pub fn most(self) -> usize {
        match self {
            Self::Reader => 24,
            Self::MobileReader => 7,
        }
    }
}

/// One place on a toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    /// Reply to the sender (on a phone, a menu of the ways to answer).
    Reply,
    ReplyAll,
    /// Reply to the mailing list the message came through, at its
    /// List-Post address (shown only for mail from such a list).
    ReplyList,
    Forward,
    /// Sent on as it is, from its original sender (absent in Drafts).
    Redirect,
    /// The message opened as a new draft (absent in Drafts).
    EditAsNew,
    /// To Archive (absent for archived mail).
    Archive,
    /// To the Trash; in the Trash or Spam, delete for good.
    Trash,
    /// To Spam; in Spam, back to the inbox.
    Spam,
    MoveToFolder,
    Snooze,
    /// Be reminded if nobody replies (sent mail).
    FollowUp,
    AddToTasks,
    ToggleRead,
    Star,
    Print,
    OpenWindow,
    /// The message's source.
    ShowOriginal,
    /// The message read aloud by the system's voices (`speech`).
    ReadAloud,
    /// The message's whole menu.
    More,
    /// Room that pushes what follows to the far end.
    Spacer,
    /// A thin line between groups.
    Separator,
    /// A tool a newer Picacho saved, unknown to this one: left out.
    #[serde(other)]
    Unknown,
}
impl Tool {
    /// What Settings calls it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Reply => t!("toolbar-tool-reply"),
            Self::ReplyAll => t!("toolbar-tool-reply-all"),
            Self::ReplyList => t!("toolbar-tool-reply-list"),
            Self::Forward => t!("toolbar-tool-forward"),
            Self::Redirect => t!("toolbar-tool-redirect"),
            Self::EditAsNew => t!("toolbar-tool-edit-as-new"),
            Self::Archive => t!("toolbar-tool-archive"),
            Self::Trash => t!("toolbar-tool-trash"),
            Self::Spam => t!("toolbar-tool-spam"),
            Self::MoveToFolder => t!("toolbar-tool-move-to-folder"),
            Self::Snooze => t!("toolbar-tool-snooze"),
            Self::FollowUp => t!("toolbar-tool-follow-up"),
            Self::AddToTasks => t!("toolbar-tool-add-to-tasks"),
            Self::ToggleRead => t!("toolbar-tool-toggle-read"),
            Self::Star => t!("toolbar-tool-star"),
            Self::Print => t!("toolbar-tool-print"),
            Self::OpenWindow => t!("toolbar-tool-open-window"),
            Self::ShowOriginal => t!("toolbar-tool-show-original"),
            Self::ReadAloud => t!("toolbar-tool-read-aloud"),
            Self::More => t!("toolbar-tool-more"),
            Self::Spacer => t!("toolbar-tool-spacer"),
            Self::Separator => t!("toolbar-tool-separator"),
            Self::Unknown => "",
        }
    }
    /// Its icon, in Settings and on the toolbar.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Reply => "reply",
            Self::ReplyAll => "reply-all",
            Self::ReplyList => "reply-list",
            Self::Forward => "forward",
            Self::Redirect => "corner-up-right",
            Self::EditAsNew => "compose",
            Self::Archive => "archive",
            Self::Trash => "trash",
            Self::Spam => "spam",
            Self::MoveToFolder => "folder",
            Self::Snooze => "snooze",
            Self::FollowUp => "waiting",
            Self::AddToTasks => "tasks",
            Self::ToggleRead => "mail",
            Self::Star => "star",
            Self::Print => "print",
            Self::OpenWindow => "popout",
            Self::ShowOriginal => "code",
            Self::ReadAloud => "volume-2",
            Self::More => "ellipsis",
            Self::Spacer => "move-horizontal",
            Self::Separator => "separator-vertical",
            Self::Unknown => "",
        }
    }
    /// Whether it may be on a toolbar more than once.
    pub fn repeats(self) -> bool {
        matches!(self, Self::Spacer | Self::Separator)
    }
}

/// Whether a desktop toolbar's buttons show their names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Labels {
    /// Reply, Reply all and Forward named while the window is wide enough;
    /// the rest icons with their names as tooltips.
    #[default]
    Auto,
    IconsOnly,
    IconsAndText,
}
impl Labels {
    pub const ALL: [Self; 3] = [Self::Auto, Self::IconsOnly, Self::IconsAndText];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => t!("toolbar-labels-auto"),
            Self::IconsOnly => t!("toolbar-labels-icons-only"),
            Self::IconsAndText => t!("toolbar-labels-icons-and-text"),
        }
    }
}

/// Every toolbar's layout; `None` follows the default.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Toolbars {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reader: Option<Vec<Tool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_reader: Option<Vec<Tool>>,
    pub labels: Labels,
}

impl Toolbars {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, store: &Store) {
        if let Ok(json) = serde_json::to_string(self) {
            store.set_preference_soon(PREFERENCE, &json);
        }
    }
    fn saved(&self, bar: Bar) -> &Option<Vec<Tool>> {
        match bar {
            Bar::Reader => &self.reader,
            Bar::MobileReader => &self.mobile_reader,
        }
    }
    fn saved_mut(&mut self, bar: Bar) -> &mut Option<Vec<Tool>> {
        match bar {
            Bar::Reader => &mut self.reader,
            Bar::MobileReader => &mut self.mobile_reader,
        }
    }
    /// What `bar` shows, in order: as saved (without tools it can't show,
    /// unknown ones or repeats), or its default.
    pub fn tools(&self, bar: Bar) -> Vec<Tool> {
        match self.saved(bar) {
            Some(tools) => clean(bar, tools),
            None => bar.default_tools(),
        }
    }
    /// Whether `bar` is laid out as Picacho's default.
    pub fn is_default(&self, bar: Bar) -> bool {
        self.tools(bar) == bar.default_tools()
    }
    /// What could be added to `bar`: what it offers and doesn't show yet
    /// (spacers and separators always).
    pub fn addable(&self, bar: Bar) -> Vec<Tool> {
        let shown = self.tools(bar);
        bar.offered()
            .iter()
            .copied()
            .filter(|t| t.repeats() || !shown.contains(t))
            .collect()
    }
    fn set(&mut self, bar: Bar, tools: Vec<Tool>) {
        let tools = clean(bar, &tools);
        // Laid out as the default again: follow it from now on.
        *self.saved_mut(bar) = (tools != bar.default_tools()).then_some(tools);
    }
    /// Adds `tool` at the end of `bar`; false when it can't go there (not
    /// offered, already shown, or the bar is full).
    pub fn add(&mut self, bar: Bar, tool: Tool) -> bool {
        let mut tools = self.tools(bar);
        if !bar.offered().contains(&tool)
            || (!tool.repeats() && tools.contains(&tool))
            || tools.len() >= bar.most()
        {
            return false;
        }
        tools.push(tool);
        self.set(bar, tools);
        true
    }
    /// Takes the tool at `index` off `bar`.
    pub fn remove(&mut self, bar: Bar, index: usize) {
        let mut tools = self.tools(bar);
        if index < tools.len() {
            tools.remove(index);
            self.set(bar, tools);
        }
    }
    /// Moves the tool at `index` by `by` places (negative: toward the start).
    pub fn shift(&mut self, bar: Bar, index: usize, by: isize) {
        let mut tools = self.tools(bar);
        let Some(to) = index.checked_add_signed(by) else {
            return;
        };
        if index >= tools.len() || to >= tools.len() {
            return;
        }
        let tool = tools.remove(index);
        tools.insert(to, tool);
        self.set(bar, tools);
    }
    /// Lays `bar` out as Picacho's default.
    pub fn reset(&mut self, bar: Bar) {
        *self.saved_mut(bar) = None;
    }
}

/// `tools` without what `bar` can't show, unknown tools, repeats of a
/// tool that doesn't repeat, and past what fits.
fn clean(bar: Bar, tools: &[Tool]) -> Vec<Tool> {
    let mut out: Vec<Tool> = Vec::with_capacity(tools.len());
    for &t in tools {
        if bar.offered().contains(&t) && (t.repeats() || !out.contains(&t)) {
            out.push(t);
        }
    }
    out.truncate(bar.most());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_toolbar_never_changed_follows_the_default() {
        let bars = Toolbars::default();
        for bar in Bar::ALL {
            assert_eq!(bars.tools(bar), bar.default_tools());
            assert!(bars.is_default(bar));
        }
        assert_eq!(
            serde_json::to_string(&bars).unwrap(),
            r#"{"labels":"auto"}"#
        );
    }

    #[test]
    fn tools_are_added_moved_and_removed() {
        let mut bars = Toolbars::default();
        assert!(bars.add(Bar::Reader, Tool::Star));
        assert_eq!(bars.tools(Bar::Reader).last(), Some(&Tool::Star));
        // Once is enough for a button; spacers repeat.
        assert!(!bars.add(Bar::Reader, Tool::Star));
        assert!(bars.add(Bar::Reader, Tool::Separator));
        assert!(bars.add(Bar::Reader, Tool::Separator));
        assert!(!bars.addable(Bar::Reader).contains(&Tool::Star));
        assert!(bars.addable(Bar::Reader).contains(&Tool::Separator));
        bars.shift(Bar::Reader, 0, 1);
        assert_eq!(bars.tools(Bar::Reader)[..2], [Tool::ReplyAll, Tool::Reply]);
        // Not past either end.
        bars.shift(Bar::Reader, 0, -1);
        assert_eq!(bars.tools(Bar::Reader)[0], Tool::ReplyAll);
        let n = bars.tools(Bar::Reader).len();
        bars.remove(Bar::Reader, n - 1);
        assert_eq!(bars.tools(Bar::Reader).len(), n - 1);
        bars.reset(Bar::Reader);
        assert!(bars.is_default(Bar::Reader));
        assert_eq!(bars.reader, None);
    }

    #[test]
    fn laid_out_as_the_default_again_follows_it() {
        let mut bars = Toolbars::default();
        bars.shift(Bar::MobileReader, 0, 1);
        assert!(bars.mobile_reader.is_some());
        bars.shift(Bar::MobileReader, 1, -1);
        assert_eq!(bars.mobile_reader, None);
    }

    #[test]
    fn a_phone_bar_has_room_for_a_few_and_no_spacers() {
        let mut bars = Toolbars::default();
        assert!(!bars.add(Bar::MobileReader, Tool::Spacer));
        assert!(!bars.add(Bar::MobileReader, Tool::OpenWindow));
        // The default fills it.
        assert!(!bars.add(Bar::MobileReader, Tool::Star));
        bars.remove(Bar::MobileReader, 0);
        assert!(bars.add(Bar::MobileReader, Tool::Star));
        // Phones print now, from their bar too.
        bars.remove(Bar::MobileReader, 0);
        assert!(bars.add(Bar::MobileReader, Tool::Print));
    }

    #[test]
    fn saved_layouts_drop_what_this_version_cant_show() {
        let bars: Toolbars = serde_json::from_str(
            r#"{"reader":["reply","teleport","reply","spacer","spacer","print"],
                "mobile_reader":["open_window","print","archive"],"labels":"icons_only"}"#,
        )
        .unwrap();
        assert_eq!(
            bars.tools(Bar::Reader),
            [Tool::Reply, Tool::Spacer, Tool::Spacer, Tool::Print]
        );
        assert_eq!(bars.tools(Bar::MobileReader), [Tool::Print, Tool::Archive]);
        assert_eq!(bars.labels, Labels::IconsOnly);
    }
}
