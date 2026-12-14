//! `mail_move`'s server filters: the old account's rules (Sieve,
//! ManageSieve or JMAP's; Gmail's filters; Microsoft 365's and Exchange's
//! inbox rules, all read as `sieve::Rule`s by `Backend::filters`) added
//! after the new account's own and saved there by `Backend::save_filters`,
//! which writes them in that server's terms.
//!
//! A rule's folder is found among the old account's as the move finds them
//! (`SourceFolder`), then made or found on the new one as its mail is
//! (`move_target`). A rule the new server can't say (Gmail has no
//! patterns, Microsoft 365 no stars, a Sieve server may lack an extension)
//! is left out and counted, as is a filter the old server has that Picacho
//! couldn't read; one the new account has already isn't added again. The
//! away reply isn't copied, and nothing is taken off the old account.
use super::*;
use crate::sync::sieve::{Act, Filters, Rule, State};

/// How a move's filters went.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiltersMove {
    #[serde(default)]
    pub done: bool,
    /// Rules added, and found there already.
    #[serde(default)]
    pub copied: usize,
    #[serde(default)]
    pub already: usize,
    /// Rules the new server can't say, and filters of the old one Picacho
    /// couldn't read.
    #[serde(default)]
    pub left_out: usize,
    /// Why it stopped short, the last time it ran.
    #[serde(default)]
    pub error: Option<String>,
}

/// What the new account's server takes, to tell which rules it can say.
pub(super) enum Says {
    Sieve(Vec<String>),
    Gmail,
    /// Microsoft 365's or Exchange's folders, which their rules name.
    Microsoft(Vec<crate::sync::graph::MailFolder>),
}

impl Says {
    fn fits(&self, rule: &Rule) -> bool {
        let one = std::slice::from_ref(rule);
        match self {
            Self::Sieve(extensions) => {
                let filters = Filters {
                    rules: one.to_vec(),
                    ..Filters::default()
                };
                crate::sync::sieve::script(&filters, extensions, &[]).is_ok()
            }
            Self::Gmail => super::api_filters::gmail_filters(one, &[], &mut Vec::new()).is_ok(),
            Self::Microsoft(folders) => super::api_filters::graph_rules(one, folders).is_ok(),
        }
    }
}

/// The rules the old account's server runs, and how many of its filters
/// Picacho couldn't read as rules.
pub(super) fn running_rules(state: &State) -> (Vec<Rule>, usize) {
    let mut rules = Vec::new();
    let mut unread = state.kept_elsewhere;
    // Picacho's script saved but turned off runs nothing.
    if state.active || !state.scripted {
        match &state.filters.raw {
            Some(text) => match crate::sync::sieve_parse::read(text) {
                Ok(read) => {
                    rules.extend(read.filters.rules);
                    unread += read.left_out;
                }
                Err(_) => unread += 1,
            },
            None => rules.extend(state.filters.rules.iter().cloned()),
        }
    }
    if let Some(other) = &state.other_rules {
        rules.extend(other.filters.rules.iter().cloned());
        unread += other.left_out;
    }
    let mut once: Vec<Rule> = Vec::with_capacity(rules.len());
    for rule in rules {
        if !once.contains(&rule) {
            once.push(rule);
        }
    }
    (once, unread)
}

/// The standard folder a filter names by its role (`\Junk`), or as the
/// inbox.
fn standard_named(name: &str) -> Option<Folder> {
    if name.eq_ignore_ascii_case("INBOX") {
        return Some(Folder::Inbox);
    }
    Some(match name.strip_prefix('\\')? {
        "Archive" => Folder::Archive,
        "Junk" => Folder::Junk,
        "Trash" => Folder::Trash,
        "Sent" => Folder::Sent,
        _ => return None,
    })
}

/// The old account's folder a filter names (`Act::Folder`): by its name
/// there, its path, or its role; else a folder of that path, made on the
/// new account like any other.
pub(super) fn source_folder(name: &str, known: &[(String, SourceFolder)]) -> SourceFolder {
    if let Some(standard) = standard_named(name) {
        return SourceFolder {
            remote: name.to_owned(),
            path: vec![standard.label().to_owned()],
            standard: Some(standard),
            catch_all: false,
            tag: false,
        };
    }
    let decoded = crate::sync::transport::decode_name(name);
    if let Some((_, folder)) = known
        .iter()
        .find(|(key, _)| key == name)
        .or_else(|| known.iter().find(|(key, _)| *key == decoded))
    {
        return folder.clone();
    }
    let mut path: Vec<String> = decoded
        .split('/')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    if path.len() > 1 && path[0].eq_ignore_ascii_case("INBOX") {
        path.remove(0);
    }
    if path.is_empty() {
        path.push(decoded);
    }
    SourceFolder {
        remote: name.to_owned(),
        path,
        standard: None,
        catch_all: false,
        tag: false,
    }
}

/// Where a rule files mail on the new account, as its filters name it;
/// `None` where they can't (Gmail has no folder for Archive or Spam a
/// filter can file into).
pub(super) fn destination_act(says: &Says, mailbox: Mailbox) -> Option<Act> {
    let standard = match mailbox {
        Mailbox::Remote(name) => return Some(Act::Folder(name)),
        Mailbox::Standard(Folder::Inbox) => return Some(Act::Inbox),
        Mailbox::Standard(folder) => folder,
    };
    match says {
        Says::Sieve(_) => {
            let role = match standard {
                Folder::Archive => "\\Archive",
                Folder::Junk => "\\Junk",
                Folder::Trash => "\\Trash",
                Folder::Sent => "\\Sent",
                _ => return None,
            };
            Some(Act::Folder(role.to_owned()))
        }
        Says::Gmail => (standard == Folder::Trash).then_some(Act::Discard),
        Says::Microsoft(folders) => {
            let known = match standard {
                Folder::Archive => "archive",
                Folder::Junk => "junkemail",
                Folder::Trash => "deleteditems",
                Folder::Sent => "sentitems",
                _ => return None,
            };
            folders
                .iter()
                .find(|f| f.well_known.as_deref() == Some(known))
                .map(|f| Act::Folder(f.path.clone()))
        }
    }
}

/// Adds `wanted` (as the new account's own rules say them) after `have`:
/// those there already are counted, the rest kept if `fits`.
pub(super) fn merged(
    have: &[Rule],
    wanted: Vec<Option<Rule>>,
    fits: impl Fn(&Rule) -> bool,
) -> (Vec<Rule>, FiltersMove) {
    let mut rules = have.to_vec();
    let mut out = FiltersMove::default();
    for rule in wanted {
        match rule {
            Some(rule) if rules.contains(&rule) => out.already += 1,
            Some(rule) if fits(&rule) => {
                rules.push(rule);
                out.copied += 1;
            }
            _ => out.left_out += 1,
        }
    }
    (rules, out)
}

impl Backend {
    /// Whether a move from `from` to `to` can take their server filters.
    pub fn can_move_filters(from: &Account, to: &Account) -> bool {
        Self::may_filter(from) && Self::may_filter(to)
    }

    /// The names the old account's filters may give its folders, each with
    /// the folder a move knows it as.
    fn filter_folders(&self, from: &Account) -> Result<Vec<(String, SourceFolder)>> {
        let folders = self.mail_move_folders(from)?;
        let mut known: Vec<(String, SourceFolder)> = Vec::new();
        for f in &folders {
            known.push((f.remote.clone(), f.clone()));
            if f.standard.is_none() {
                known.push((f.path.join("/"), f.clone()));
            }
        }
        // Microsoft's rules name a folder by its path, the standard ones'
        // too ("Junk Email"), which the move knows by id.
        let microsoft: Vec<(String, String)> = if from.graph() || from.ews() {
            let lock = self.account_lock(&from.id);
            let _operation = lock.lock().unwrap();
            if from.graph() {
                self.with_graph(from, |s| s.folders())?
                    .into_iter()
                    .map(|f| (f.path, f.id))
                    .collect()
            } else {
                self.with_ews(from, |s| s.folders())?
                    .into_iter()
                    .map(|f| (f.path, f.id))
                    .collect()
            }
        } else {
            Vec::new()
        };
        for (path, id) in microsoft {
            if let Some(f) = folders.iter().find(|f| f.remote == id) {
                known.push((path, f.clone()));
            }
        }
        Ok(known)
    }

    /// What the new account's server takes, asked again after folders
    /// were made for the rules.
    fn filter_says(&self, to: &Account, state: &State) -> Result<Says> {
        if state.scripted {
            return Ok(Says::Sieve(state.extensions.clone()));
        }
        if to.gmail_api() {
            return Ok(Says::Gmail);
        }
        ensure!(
            to.graph() || to.ews(),
            t!("manage-mail-move-filters-unsupported")
        );
        let lock = self.account_lock(&to.id);
        let _operation = lock.lock().unwrap();
        Ok(Says::Microsoft(if to.graph() {
            self.with_graph(to, |s| s.reload_folders())?
        } else {
            self.with_ews(to, |s| Ok(Self::ews_rule_folders(&s.reload_folders()?)))?
        }))
    }

    /// Adds the server filters of `from` to those of `to`, each folder a
    /// rule files into found or made there.
    pub fn move_filters(
        &self,
        from: &Account,
        to: &Account,
        folders: &mut Vec<RemoteFolder>,
    ) -> Result<FiltersMove> {
        ensure!(
            Self::can_move_filters(from, to),
            t!("manage-mail-move-filters-unsupported")
        );
        let source = self.filters(from)?;
        let target = self.filters(to)?;
        ensure!(
            !target.vacation_only,
            t!("manage-mail-move-filters-unsupported")
        );
        ensure!(
            target.filters.raw.is_none(),
            t!("manage-mail-move-filters-by-hand")
        );
        // Saving Picacho's script would turn another app's off where the
        // server can't run both.
        ensure!(
            !target.scripted
                || target.active
                || target.other_active.is_none()
                || target.filters.include.is_some(),
            t!("manage-mail-move-filters-other-app")
        );
        let (rules, unread) = running_rules(&source);
        if rules.is_empty() {
            return Ok(FiltersMove {
                done: true,
                left_out: unread,
                ..FiltersMove::default()
            });
        }
        let known = self.filter_folders(from)?;
        // Folders first, so the new server's rules can name them.
        let mut places: Vec<(String, Mailbox)> = Vec::new();
        for rule in &rules {
            for act in rule.acts() {
                let Act::Folder(name) = act else {
                    continue;
                };
                if places.iter().any(|(n, _)| n == name) {
                    continue;
                }
                let mailbox = self.move_target(to, &source_folder(name, &known), folders)?;
                places.push((name.clone(), mailbox));
            }
        }
        let says = self.filter_says(to, &target)?;
        let wanted: Vec<Option<Rule>> = rules
            .into_iter()
            .map(|mut rule| {
                let acts = rule
                    .acts()
                    .map(|act| match act {
                        Act::Folder(name) => places
                            .iter()
                            .find(|(n, _)| n == name)
                            .and_then(|(_, m)| destination_act(&says, m.clone())),
                        other => Some(other.clone()),
                    })
                    .collect::<Option<Vec<Act>>>()?;
                rule.set_acts(acts);
                Some(rule)
            })
            .collect();
        let (rules, mut moved) = merged(&target.filters.rules, wanted, |r| says.fits(r));
        moved.left_out += unread;
        if moved.copied > 0 {
            let filters = Filters {
                rules,
                ..target.filters.clone()
            };
            self.save_filters(to, &filters)?;
        }
        moved.done = true;
        Ok(moved)
    }
}
