//! Mailboxes whose UIDs don't last (`[UIDNOTSTICKY]`, RFC 4315 §3): each
//! SELECT gives them another UIDVALIDITY, which would have all their mail
//! downloaded again with every check. Their cached mail is matched to the
//! messages there now by what doesn't change (`Traits`), and kept under the
//! new UIDs.
use super::*;
use crate::sync::transport::{Row, Selected};

/// Up to this many messages are searched for one by one; past it, every
/// message is read of at once.
const SEARCHED: usize = 10;
/// What a FETCH asks for to tell messages apart.
const TRAITS: &str =
    "(UID FLAGS INTERNALDATE RFC822.SIZE BODY.PEEK[HEADER.FIELDS (MESSAGE-ID DATE FROM)])";
/// Messages asked about per FETCH.
const PER_FETCH: usize = 2_000;

/// What tells a message apart without its UID.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct Traits {
    message_id: String,
    size: u32,
    date: i64,
    from: String,
    /// Read and starred: only to choose between copies alike in the rest.
    marks: (bool, bool),
}
impl Traits {
    fn of(m: &Mail) -> Self {
        Self {
            message_id: m.message_id.trim().to_owned(),
            size: m.size,
            date: m.date,
            from: m.from.to_lowercase(),
            marks: (!m.unread, m.starred),
        }
    }
    fn of_row(row: &Row) -> Option<Self> {
        let header = row.header.as_deref()?;
        let (from, date) = crate::sync::mime::from_and_date(header);
        Some(Self {
            message_id: message_id_of(header),
            size: row.size?,
            date: if date == 0 {
                row.internal_date.unwrap_or_default()
            } else {
                date
            },
            from: from.to_lowercase(),
            marks: (row.seen(), row.flagged()),
        })
    }
    /// Whether `other` is a copy of the same message: of its Message-ID
    /// and size, and without a Message-ID, its sender and date too.
    fn same(&self, other: &Self) -> bool {
        self.message_id == other.message_id
            && self.size == other.size
            && (!self.message_id.is_empty() || self.sent_as(other))
    }
    fn sent_as(&self, other: &Self) -> bool {
        (self.date, &self.from) == (other.date, &other.from)
    }
    /// Its UID among `there` (in UID order) but for those `taken`. Of
    /// several copies alike, one sent the same and marked the same, else
    /// the first: copies keep their order.
    fn find(&self, there: &[(u32, Self)], taken: &HashSet<u32>) -> Option<u32> {
        there
            .iter()
            .filter(|(uid, t)| !taken.contains(uid) && self.same(t))
            .min_by_key(|(uid, t)| (!self.sent_as(t), self.marks != t.marks, *uid))
            .map(|(uid, _)| *uid)
    }
}
/// The messages of a mailbox, by Message-ID (empty for those without).
type There = HashMap<String, Vec<(u32, Traits)>>;

/// The UIDs a mailbox's messages were first listed with, for work that
/// goes on across selections (`mail_move`, `draft_copies`).
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Followed {
    pub(super) validity: u32,
    /// What was listed, where UIDs don't last.
    listed: Vec<(u32, Traits)>,
    /// The generation last looked at, and the UIDs there by those listed.
    #[serde(skip)]
    now: (u32, HashMap<u32, u32>),
}
impl Followed {
    /// The messages of the mailbox just `selected`.
    pub(super) fn new(c: &mut Connection, selected: &Selected) -> Result<Self> {
        let mut listed = Vec::new();
        if selected.uids_change {
            listed = c.there()?.into_values().flatten().collect();
            listed.sort_unstable_by_key(|(uid, _)| *uid);
        }
        Ok(Self {
            validity: selected.validity,
            listed,
            now: Default::default(),
        })
    }
    /// `uids` as listed, each with the one it has where `selected` now;
    /// those gone meanwhile are left out.
    pub(super) fn now(
        &mut self,
        c: &mut Connection,
        selected: &Selected,
        uids: &[u32],
    ) -> Result<Vec<(u32, u32)>> {
        if selected.validity == self.validity {
            return Ok(uids.iter().map(|uid| (*uid, *uid)).collect());
        }
        ensure!(
            selected.uids_change,
            t!("manage-connection-the-server-reset-this-mailboxs-message")
        );
        if self.now.0 != selected.validity {
            let there = c.there()?;
            let mut taken = HashSet::new();
            let mut now = HashMap::new();
            for (uid, traits) in &self.listed {
                let found = there
                    .get(&traits.message_id)
                    .and_then(|same| traits.find(same, &taken));
                if let Some(found) = found {
                    taken.insert(found);
                    now.insert(*uid, found);
                }
            }
            self.now = (selected.validity, now);
        }
        Ok(uids
            .iter()
            .filter_map(|uid| Some((*uid, *self.now.1.get(uid)?)))
            .collect())
    }
    /// `uids` (as listed) were removed: a copy left isn't taken for one.
    pub(super) fn removed(&mut self, uids: &[u32]) {
        let gone: HashSet<u32> = uids.iter().copied().collect();
        self.listed.retain(|(uid, _)| !gone.contains(uid));
    }
}

/// The generation (UIDVALIDITY) a cached message was listed in.
pub(super) fn generation(m: &Mail) -> Result<u32> {
    m.id.rsplit(':')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .filter(|v| *v > 0)
        .with_context(|| t!("manage-connection-cached-message-identity-is-invalid-refresh"))
}
/// `m` with the UID it is cached under, if it was found under another
/// (`Connection::here`).
pub(super) fn as_cached(mut m: Mail) -> Mail {
    if let Some(uid) = m.id.rsplit(':').next().and_then(|u| u.parse().ok()) {
        m.uid = uid;
    }
    m
}

/// `mails` by mailbox and generation, in the order they come.
pub(super) fn same_mailbox(mails: &[Mail]) -> Vec<Vec<&Mail>> {
    let mut groups: Vec<Vec<&Mail>> = Vec::new();
    for m in mails {
        match groups
            .iter_mut()
            .find(|g| g[0].remote_folder == m.remote_folder && same_validity(g[0], m))
        {
            Some(group) => group.push(m),
            None => groups.push(vec![m]),
        }
    }
    groups
}

impl Connection {
    /// Selects a cached message's mailbox and checks its generation.
    pub(super) fn select_for(&mut self, mail: &Mail) -> Result<Selected> {
        let selected = self.selected(&mail.remote_folder)?;
        ensure!(
            selected.validity == generation(mail)?,
            t!("manage-connection-the-server-reset-this-mailboxs-message")
        );
        Ok(selected)
    }
    /// `select_for`, also giving `mail` with the UID it has there now: its
    /// own, but where UIDs don't last. Its id stays the cache's.
    pub(super) fn here(&mut self, mail: &Mail) -> Result<(Selected, Mail)> {
        let (selected, mut found) = self.all_here(&[mail])?;
        let mail = found
            .pop()
            .with_context(|| t!("manage-backend-message-no-longer-exists-on-the"))?;
        Ok((selected, mail))
    }
    /// `here` for messages of one mailbox and generation. Those that can't
    /// be found again are left out.
    pub(super) fn all_here(&mut self, mails: &[&Mail]) -> Result<(Selected, Vec<Mail>)> {
        let first = mails
            .first()
            .with_context(|| t!("manage-backend-message-no-longer-exists-on-the"))?;
        let selected = self.selected(&first.remote_folder)?;
        let own = || mails.iter().map(|m| (*m).clone());
        if selected.validity == generation(first)? {
            return Ok((selected, own().collect()));
        }
        ensure!(
            selected.uids_change,
            t!("manage-connection-the-server-reset-this-mailboxs-message")
        );
        let mut found = Vec::new();
        let mut taken = HashSet::new();
        if mails.len() <= SEARCHED {
            for mut m in own() {
                let Some(uid) = self.search_for(&m, &taken)? else {
                    break;
                };
                taken.insert(uid);
                m.uid = uid;
                found.push(m);
            }
            if found.len() == mails.len() {
                return Ok((selected, found));
            }
            found.clear();
            taken.clear();
        }
        // Some servers don't search by Message-ID, and not all mail has one.
        let there = self.there()?;
        for mut m in own() {
            let traits = Traits::of(&m);
            let same = there.get(&traits.message_id);
            if let Some(uid) = same.and_then(|same| traits.find(same, &taken)) {
                taken.insert(uid);
                m.uid = uid;
                found.push(m);
            }
        }
        ensure!(
            !found.is_empty(),
            t!("manage-backend-message-no-longer-exists-on-the")
        );
        Ok((selected, found))
    }
    /// `m`'s UID in the selected mailbox, but for those `taken`, where the
    /// server finds it by its Message-ID.
    fn search_for(&mut self, m: &Mail, taken: &HashSet<u32>) -> Result<Option<u32>> {
        let traits = Traits::of(m);
        if traits.message_id.is_empty() {
            return Ok(None);
        }
        let query = format!("HEADER Message-ID {}", quote(&traits.message_id)?);
        let mut uids: Vec<u32> = match self.uid_search(&query) {
            Ok(uids) => uids.into_iter().collect(),
            Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        uids.sort_unstable();
        // Whatever the search matched, only this very message counts.
        let there = self.traits_of(&uids)?;
        Ok(traits.find(&there, taken))
    }
    /// What tells the selected mailbox's messages `uids` apart, in order.
    fn traits_of(&mut self, uids: &[u32]) -> Result<Vec<(u32, Traits)>> {
        let mut out: std::collections::BTreeMap<u32, Traits> = Default::default();
        for chunk in uids.chunks(self.batch(PER_FETCH, false)) {
            for row in self.fetch_rows(&uid_ranges(chunk), TRAITS)? {
                if let Some(traits) = Traits::of_row(&row) {
                    out.insert(row.uid, traits);
                }
            }
        }
        Ok(out.into_iter().collect())
    }
    /// Every message of the selected mailbox.
    fn there(&mut self) -> Result<There> {
        let mut uids: Vec<u32> = self.uid_search("ALL")?.into_iter().collect();
        uids.sort_unstable();
        let mut there = There::new();
        for (uid, traits) in self.traits_of(&uids)? {
            let same = there.entry(traits.message_id.clone()).or_default();
            same.push((uid, traits));
        }
        Ok(there)
    }
}

impl Backend {
    /// Moves `remote`'s cached mail of earlier generations to the UIDs it
    /// has in `selected`'s. What has no match, or more than one, is left to
    /// be listed again.
    pub(super) fn follow_changed_uids(
        &self,
        c: &mut Connection,
        a: &Account,
        remote: &str,
        selected: &Selected,
    ) -> Result<()> {
        if !selected.uids_change {
            return Ok(());
        }
        let cached = self
            .store
            .other_generations(&a.id, remote, selected.validity)?;
        if cached.is_empty() {
            return Ok(());
        }
        let there = c.there()?;
        let mut taken = HashSet::new();
        let mut moved: Vec<(String, u32)> = Vec::new();
        for m in cached {
            let traits = Traits {
                message_id: m.message_id.trim().to_owned(),
                size: m.size,
                date: m.date,
                from: m.from.to_lowercase(),
                marks: (!m.unread, m.starred),
            };
            let same = there.get(&traits.message_id);
            if let Some(uid) = same.and_then(|same| traits.find(same, &taken)) {
                taken.insert(uid);
                moved.push((m.id, uid));
            }
        }
        self.store.rekey(&a.id, remote, selected.validity, &moved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_told_apart_without_their_uids() {
        let t = |id: &str, size, date, seen| Traits {
            message_id: id.into(),
            size,
            date,
            from: "ana@example.com".into(),
            marks: (seen, false),
        };
        let none = HashSet::new();
        let there = [
            (1, t("<a>", 5, 1, true)),
            (2, t("<a>", 5, 1, false)),
            (3, t("<a>", 9, 1, false)),
            (4, t("", 5, 1, false)),
        ];
        // Copies alike: the one marked the same, then the next.
        let copy = t("<a>", 5, 1, false);
        assert_eq!(copy.find(&there, &none), Some(2));
        assert_eq!(copy.find(&there, &HashSet::from([2])), Some(1));
        assert_eq!(copy.find(&there, &HashSet::from([1, 2])), None);
        // Another version, by its size; one that isn't there.
        assert_eq!(t("<a>", 9, 1, true).find(&there, &none), Some(3));
        assert_eq!(t("<a>", 6, 1, true).find(&there, &none), None);
        // Without a Message-ID, only with the same sender and date.
        assert_eq!(t("", 5, 1, true).find(&there, &none), Some(4));
        assert_eq!(t("", 5, 2, true).find(&there, &none), None);
    }
}
