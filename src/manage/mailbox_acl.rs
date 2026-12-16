//! Sharing a server mailbox with other people (IMAP ACL, RFC 4314): who
//! may do what in it, read with this sign-in's own rights (MYRIGHTS),
//! changed one identifier at a time (SETACL, DELETEACL), and what an
//! identifier can be given at all (LISTRIGHTS). The window's dialog
//! (`display/mailbox_sharing.rs`) shows rights as a few levels of access,
//! or letter by letter.
//!
//! What a server sends back is cleaned before it is kept: identifiers
//! with control characters are dropped, rights keep only RFC 4314's
//! letters and digits, and the lists are bounded, so a misbehaving server
//! can't fill the window or memory.
use super::*;
use crate::manage::model::Mailbox;
use crate::sync::imap_session::ImapError;
use crate::sync::transport::{self, Strings};

/// The most access list entries kept from one answer.
pub const MAX_ENTRIES: usize = 500;
/// The longest identifier sent or kept, in bytes.
pub const MAX_IDENTIFIER: usize = 256;
/// The most letters one rights string holds (RFC 4314 has 11 standard
/// rights, two obsolete ones and ten digits).
const MAX_RIGHTS: usize = 64;
/// The most groups of rights kept from a LISTRIGHTS answer.
const MAX_GROUPS: usize = 64;

/// RFC 4314's standard rights (§2.1), in the order the dialog shows them.
pub const RIGHTS: [char; 11] = ['l', 'r', 's', 'w', 'i', 'p', 'k', 'x', 't', 'e', 'a'];

/// The identifier that means everyone, signed in or not (RFC 4314 §2).
pub const ANYONE: &str = "anyone";

/// One entry of a mailbox's access list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AclEntry {
    /// "anyone", a user or group as the server names them, or one of
    /// those after "-": rights taken away from them (RFC 4314 §2).
    pub identifier: String,
    /// RFC 4314 letters, as the server gave them.
    pub rights: String,
}

impl AclEntry {
    /// Whether the entry takes rights away rather than giving them.
    pub fn negative(&self) -> bool {
        self.identifier.starts_with('-')
    }
    /// Whom the entry is about, without a negative entry's "-".
    pub fn who(&self) -> &str {
        self.identifier
            .strip_prefix('-')
            .unwrap_or(&self.identifier)
    }
}

/// A mailbox's sharing as this sign-in can see it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MailboxAcl {
    /// The mailbox on the server.
    pub mailbox: String,
    /// This sign-in's own rights there (MYRIGHTS), when the server said.
    pub mine: Option<String>,
    /// Whether this sign-in may read and change who shares it (`a`).
    pub administers: bool,
    /// Who may do what (GETACL); empty without `a`.
    pub entries: Vec<AclEntry>,
    /// The server listed more entries than `MAX_ENTRIES`.
    pub truncated: bool,
    /// Who an identifier is, where it isn't itself what's shown: a JMAP
    /// principal's id, by their name and address in the directory.
    pub names: std::collections::HashMap<String, String>,
}

/// What an identifier can be given in a mailbox (LISTRIGHTS, RFC 4314
/// §3.4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grantable {
    /// The rights it always has there.
    pub required: String,
    /// The rights that can be given, each group only together.
    pub groups: Vec<String>,
}

impl Grantable {
    /// Whether `right` is one it always has.
    pub fn always(&self, right: char) -> bool {
        self.required.contains(right)
    }
    /// Whether `right` can be given or taken away.
    pub fn offers(&self, right: char) -> bool {
        !self.always(right) && self.groups.iter().any(|g| g.contains(right))
    }
    /// The letters given or taken away with `right`: its group, or
    /// `right` alone where it's in none.
    pub fn group_of(&self, right: char) -> String {
        self.groups
            .iter()
            .find(|g| g.contains(right))
            .cloned()
            .unwrap_or_else(|| right.to_string())
    }
}

/// The levels of access the dialog offers, each a set of rights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AclPreset {
    /// See the folder and read its mail (`lrs`).
    Read,
    /// Also file, flag and delete mail in it (`lrswipte`).
    Write,
    /// Everything, including subfolders, deleting the folder and sharing
    /// it on (`lrswipkxtea`).
    Manage,
}

impl AclPreset {
    pub const ALL: [AclPreset; 3] = [Self::Read, Self::Write, Self::Manage];
    /// Its rights, as SETACL sends them.
    pub fn letters(self) -> &'static str {
        match self {
            Self::Read => "lrs",
            Self::Write => "lrswipte",
            Self::Manage => "lrswipkxtea",
        }
    }
    /// The level `rights` are exactly, if one: obsolete letters are read
    /// as RFC 4314 says (`effective`), and digits (a server's own rights)
    /// left out.
    pub fn of(rights: &str) -> Option<Self> {
        let have = effective(rights);
        Self::ALL.into_iter().find(|p| {
            let want: std::collections::BTreeSet<char> = p.letters().chars().collect();
            have == want
        })
    }
}

/// The standard rights `rights` give: RFC 2086's `c` counts as `k` where
/// the server lists no `k`, and its `d` as `x`, `t` and `e` where it lists
/// none of those (RFC 4314 §2.1.1: newer servers list both, older ones
/// only the old letters). Digits are left out.
pub fn effective(rights: &str) -> std::collections::BTreeSet<char> {
    let mut have: std::collections::BTreeSet<char> =
        rights.chars().filter(|c| RIGHTS.contains(c)).collect();
    if rights.contains('c') && !have.contains(&'k') {
        have.insert('k');
    }
    if rights.contains('d') && !['x', 't', 'e'].iter().any(|r| have.contains(r)) {
        have.extend(['x', 't', 'e']);
    }
    have
}

/// Whether `rights` let one change who shares the mailbox.
pub fn administers(rights: &str) -> bool {
    rights.contains('a')
}

/// An identifier as typed, checked before it's sent: trimmed, not empty,
/// at most `MAX_IDENTIFIER` bytes, without control characters.
pub fn identifier(text: &str) -> Result<String> {
    let id = text.trim();
    ensure!(
        !id.is_empty() && id != "-",
        t!("manage-mailbox-acl-name-someone")
    );
    ensure!(
        id.len() <= MAX_IDENTIFIER,
        t!("manage-mailbox-acl-name-too-long", most = MAX_IDENTIFIER)
    );
    ensure!(
        !id.chars().any(char::is_control),
        t!("manage-mailbox-acl-name-has-control-characters")
    );
    Ok(id.to_owned())
}

/// Rights as SETACL sends them: letters (each once) to set, or after `+`
/// or `-`, to add or take away. RFC 4314's rights are lowercase letters
/// and digits (§2.1).
pub fn rights(text: &str) -> Result<String> {
    let (sign, letters) = match text.strip_prefix(['+', '-']) {
        Some(rest) => (&text[..1], rest),
        None => ("", text),
    };
    ensure!(
        letters
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
        t!("sync-imap-rights-are-written-as-letters-rfc")
    );
    ensure!(
        sign.is_empty() || !letters.is_empty(),
        t!("sync-imap-rights-are-written-as-letters-rfc")
    );
    let mut out = String::with_capacity(letters.len() + 1);
    out.push_str(sign);
    for c in letters.chars() {
        if !out[sign.len()..].contains(c) {
            out.push(c);
        }
    }
    ensure!(
        out.len() <= MAX_RIGHTS,
        t!("sync-imap-rights-are-written-as-letters-rfc")
    );
    Ok(out)
}

/// Rights a server sent, keeping only what rights are written with.
fn clean_rights(rights: &str) -> String {
    let mut out = String::new();
    for c in rights.chars() {
        if (c.is_ascii_lowercase() || c.is_ascii_digit()) && !out.contains(c) {
            out.push(c);
            if out.len() >= MAX_RIGHTS {
                break;
            }
        }
    }
    out
}

/// An access list as a server sent it, cleaned and bounded: entries
/// without a usable identifier are left out.
fn clean_entries(listed: Vec<(String, String)>) -> (Vec<AclEntry>, bool) {
    let mut entries = Vec::new();
    let mut truncated = false;
    for (identifier, rights) in listed {
        if identifier.is_empty()
            || identifier == "-"
            || identifier.len() > MAX_IDENTIFIER
            || identifier.chars().any(char::is_control)
        {
            continue;
        }
        if entries.len() == MAX_ENTRIES {
            truncated = true;
            break;
        }
        // An identifier listed twice: the later entry is what holds.
        let rights = clean_rights(&rights);
        match entries
            .iter_mut()
            .find(|e: &&mut AclEntry| e.identifier == identifier)
        {
            Some(e) => e.rights = rights,
            None => entries.push(AclEntry { identifier, rights }),
        }
    }
    (entries, truncated)
}

/// A LISTRIGHTS answer, cleaned and bounded.
fn clean_grantable((required, groups): (String, Vec<String>)) -> Grantable {
    Grantable {
        required: clean_rights(&required),
        groups: groups
            .iter()
            .map(|g| clean_rights(g))
            .filter(|g| !g.is_empty())
            .take(MAX_GROUPS)
            .collect(),
    }
}

/// Whether an ACL command's error is the server refusing (NO or BAD),
/// rather than the connection failing.
fn refused(e: &anyhow::Error) -> bool {
    matches!(
        e.downcast_ref::<ImapError>(),
        Some(ImapError::No(_) | ImapError::Bad(_))
    )
}

/// Reads `name`'s sharing (`wire`: as the session takes it): this
/// sign-in's rights, then the list where they include `a`.
fn read(c: &mut Connection, name: &str, wire: &str) -> Result<MailboxAcl> {
    let mine = transport::my_rights(&mut c.session, wire)?.map(|r| clean_rights(&r));
    // What `require_rights` checks folder changes against.
    c.note_rights(name, mine.clone());
    let mut acl = MailboxAcl {
        mailbox: name.to_owned(),
        mine,
        ..Default::default()
    };
    // Without `a`, GETACL is refused (RFC 4314 §3.3): not asked.
    if acl.mine.as_deref().is_some_and(|r| !administers(r)) {
        return Ok(acl);
    }
    match transport::get_acl(&mut c.session, wire) {
        Ok(listed) => {
            (acl.entries, acl.truncated) = clean_entries(listed);
            acl.administers = true;
            Ok(acl)
        }
        // No MYRIGHTS answer, and no list either: not this sign-in's to see.
        Err(e) if acl.mine.is_none() && refused(&e) => Ok(acl),
        Err(e) => Err(e),
    }
}

impl Backend {
    /// The preference noting whether the account's IMAP server has ACL.
    fn acl_key(account: &str) -> String {
        format!("imap_acl:{account}")
    }
    /// Notes whether the account's IMAP server offers ACL, as learned on
    /// connecting, so the window knows whether to offer sharing. Written
    /// only when it changes.
    pub(super) fn note_acl_offer(&self, a: &Account, acl: bool) {
        {
            let mut known = self.acl_offers.lock().unwrap_or_else(|e| e.into_inner());
            if known.insert(a.id.clone(), acl) == Some(acl) {
                return;
            }
        }
        let key = Self::acl_key(&a.id);
        let value = if acl { "1" } else { "0" };
        if self.store.preference(&key).as_deref() != Some(value) {
            let _ = self.store.set_preference(&key, value);
        }
    }
    /// Whether the account's mailboxes can be shared from here: an IMAP
    /// account whose server, when last connected to, had ACL, or a JMAP
    /// account whose server has a directory of people (`shareWith`, RFC
    /// 9670 §3).
    pub fn offers_mailbox_sharing(&self, a: &Account) -> bool {
        if a.provider == Provider::Jmap {
            return self.jmap_has_directory(&a.id);
        }
        if !a.imap() {
            return false;
        }
        let known = self
            .acl_offers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&a.id)
            .copied();
        known
            .unwrap_or_else(|| self.store.preference(&Self::acl_key(&a.id)).as_deref() == Some("1"))
    }
    /// Who may do what in one of the account's server mailboxes, as this
    /// sign-in may see (MYRIGHTS, then GETACL with the `a` right).
    pub fn mailbox_acl(&self, a: &Account, mailbox: &Mailbox) -> Result<MailboxAcl> {
        if a.provider == Provider::Jmap {
            return self.with_jmap_mailbox(a, mailbox, jmap_read);
        }
        self.with_acl(a, mailbox, read)
    }
    /// Sets (`Some`: letters, or `+`/`-` changes) or removes (`None`) an
    /// identifier's rights in a mailbox (SETACL, DELETEACL), then reads
    /// its sharing again over the same connection. Changing them needs
    /// `a` there (RFC 4314 §4); the server has the last word.
    pub fn set_mailbox_acl(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        who: &str,
        change: Option<&str>,
    ) -> Result<MailboxAcl> {
        let who = identifier(who)?;
        let change = change.map(rights).transpose()?;
        if a.provider == Provider::Jmap {
            return self.with_jmap_mailbox(a, mailbox, |s, id, name| {
                let now = jmap_read(s, id, name)?;
                let principal = jmap_principal(s, &now, &who)?;
                let letters = match &change {
                    None => None,
                    Some(r) => {
                        let before = now
                            .entries
                            .iter()
                            .find(|e| e.identifier == principal)
                            .map(|e| e.rights.as_str())
                            .unwrap_or_default();
                        Some(changed_rights(before, r))
                    }
                };
                s.share_mailbox(id, &principal, letters.as_deref())?;
                jmap_read(s, id, name)
            });
        }
        self.with_acl(a, mailbox, |c, name, wire| {
            let (ext, literals) = (c.extensions()?, c.literals());
            let strings = Strings {
                ext: &ext,
                utf8: c.enabled.utf8,
                literals: literals.as_ref(),
            };
            match &change {
                Some(r) => transport::set_acl(&mut c.session, &strings, wire, &who, r)?,
                None => transport::delete_acl(&mut c.session, &strings, wire, &who)?,
            }
            read(c, name, wire)
        })
    }
    /// What `who` can be given in a mailbox (LISTRIGHTS): what it always
    /// has, and the groups of rights that can be granted. `None` where the
    /// server doesn't say.
    pub fn mailbox_listrights(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        who: &str,
    ) -> Result<Option<Grantable>> {
        let who = identifier(who)?;
        if a.provider == Provider::Jmap {
            // RFC 8621 §2's rights, each one's letters given together;
            // nothing is always had.
            return Ok(Some(Grantable {
                required: String::new(),
                groups: crate::sync::jmap::SHARE_GROUPS
                    .iter()
                    .map(|g| (*g).to_owned())
                    .collect(),
            }));
        }
        self.with_acl(a, mailbox, |c, _, wire| {
            let (ext, literals) = (c.extensions()?, c.literals());
            let strings = Strings {
                ext: &ext,
                utf8: c.enabled.utf8,
                literals: literals.as_ref(),
            };
            Ok(transport::list_rights(&mut c.session, &strings, wire, &who)?.map(clean_grantable))
        })
    }
    /// Runs `work` for `mailbox` of a JMAP account whose server has a
    /// directory of people: with the mailbox's id and path there.
    fn with_jmap_mailbox<T>(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        work: impl FnOnce(&crate::sync::jmap::Session, &str, &str) -> Result<T>,
    ) -> Result<T> {
        ensure!(
            !mailbox.folder().is_virtual(),
            t!("manage-mailbox-acl-not-a-server-folder")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| {
            ensure!(
                s.principals_account().is_some(),
                t!("sync-jmap-this-jmap-server-doesnt-share-folders")
            );
            let places = self.jmap_places(a, s, false)?;
            let id = super::jmap::mailbox_id(&places, mailbox)?;
            let name = places
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.path.clone())
                .unwrap_or_default();
            work(s, &id, &name)
        })
    }
    /// Runs an ACL command for `mailbox` on an IMAP account whose server
    /// has ACL: with the server's name for it, and that name as the
    /// session takes it.
    fn with_acl<T>(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        work: impl FnOnce(&mut Connection, &str, &str) -> Result<T>,
    ) -> Result<T> {
        ensure!(
            a.imap(),
            t!("manage-extras-only-imap-mailboxes-have-access-lists")
        );
        ensure!(
            !mailbox.folder().is_virtual(),
            t!("manage-mailbox-acl-not-a-server-folder")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            ensure!(
                c.extensions()?.acl,
                t!("manage-extras-this-server-doesnt-share-mailboxes-no")
            );
            let name = remote_name(c.names(false)?, a, mailbox)?;
            let wire = c.wire(&name);
            work(c, &name, &wire)
        })
    }
}

/// A JMAP mailbox's sharing (`shareWith`) as the dialog shows IMAP's:
/// rights as RFC 4314 letters, people by principal id with their names.
fn jmap_read(s: &crate::sync::jmap::Session, id: &str, name: &str) -> Result<MailboxAcl> {
    let shares = s.mailbox_shares(id)?;
    let mut acl = MailboxAcl {
        mailbox: name.to_owned(),
        mine: shares.mine,
        administers: shares.may_share,
        truncated: shares.truncated,
        ..Default::default()
    };
    if !acl.administers {
        return Ok(acl);
    }
    acl.entries = shares
        .with
        .into_iter()
        .take(MAX_ENTRIES)
        .map(|(identifier, rights)| AclEntry { identifier, rights })
        .collect();
    let ids: Vec<String> = acl.entries.iter().map(|e| e.identifier.clone()).collect();
    if !ids.is_empty() {
        // Named where the directory says; by id where it can't.
        let people = crate::sync::jscal::principals(s, Some(&ids), Some(&["id", "name", "email"]))
            .unwrap_or_default();
        for p in people {
            let shown = match (p.name.is_empty(), p.email.is_empty()) {
                (false, false) => format!("{} <{}>", p.name, p.email),
                (false, true) => p.name,
                (true, false) => p.email,
                (true, true) => continue,
            };
            acl.names.insert(p.id, shown);
        }
    }
    Ok(acl)
}

/// The principal `who` names in a JMAP server's directory: one already
/// shared with (by id), else the one person whose address or name it is,
/// or the only one found by it. Sharing with everyone, or taking rights
/// away, isn't something `shareWith` can say.
fn jmap_principal(s: &crate::sync::jmap::Session, acl: &MailboxAcl, who: &str) -> Result<String> {
    ensure!(
        !who.starts_with('-') && !who.eq_ignore_ascii_case(ANYONE),
        t!("manage-mailbox-acl-jmap-shares-with-people")
    );
    if acl.entries.iter().any(|e| e.identifier == who) {
        return Ok(who.to_owned());
    }
    let found = crate::sync::jscal::find_principals(s, who, 10)?;
    let exact: Vec<&crate::sync::jscal::Principal> = found
        .iter()
        .filter(|p| p.email.eq_ignore_ascii_case(who) || p.name.eq_ignore_ascii_case(who))
        .collect();
    let chosen = match (exact.as_slice(), found.as_slice()) {
        ([one], _) => *one,
        ([], [one]) => one,
        ([], []) => bail!(t!("manage-mailbox-acl-no-one-by-that-name", name = who)),
        _ => bail!(t!(
            "manage-mailbox-acl-more-than-one-by-that-name",
            name = who
        )),
    };
    ensure!(
        chosen.shareable(),
        t!("manage-mailbox-acl-no-one-by-that-name", name = who)
    );
    Ok(chosen.id.clone())
}

/// Rights after a SETACL-style change (`rights`): letters to set, or
/// after `+` or `-`, to add or take away from `before`.
fn changed_rights(before: &str, change: &str) -> String {
    let have = effective(before);
    let out: std::collections::BTreeSet<char> = match change.split_at_checked(1) {
        Some(("+", add)) => have.into_iter().chain(add.chars()).collect(),
        Some(("-", take)) => have.into_iter().filter(|c| !take.contains(*c)).collect(),
        _ => change.chars().collect(),
    };
    RIGHTS.iter().filter(|c| out.contains(c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_of_access_read_from_rights() {
        assert_eq!(AclPreset::of("lrs"), Some(AclPreset::Read));
        assert_eq!(AclPreset::of("srl"), Some(AclPreset::Read));
        assert_eq!(AclPreset::of("lrswipte"), Some(AclPreset::Write));
        // Newer servers list the old letters beside the new ones.
        assert_eq!(AclPreset::of("lrwstiped"), Some(AclPreset::Write));
        assert_eq!(AclPreset::of("lrwstipekxacd"), Some(AclPreset::Manage));
        // Older ones only the old: c is k, d is x, t and e.
        assert_eq!(AclPreset::of("lrswipcda"), Some(AclPreset::Manage));
        // A server's own rights (digits) don't count.
        assert_eq!(AclPreset::of("lrs0"), Some(AclPreset::Read));
        assert_eq!(AclPreset::of("lr"), None);
        assert_eq!(AclPreset::of(""), None);
        assert_eq!(AclPreset::of("lrsa"), None);
        for p in AclPreset::ALL {
            assert_eq!(AclPreset::of(p.letters()), Some(p));
        }
    }

    #[test]
    fn identifiers_and_rights_are_checked_before_sending() {
        assert_eq!(identifier("  bo@example.com ").unwrap(), "bo@example.com");
        assert_eq!(identifier("-guest").unwrap(), "-guest");
        assert!(identifier("   ").is_err());
        assert!(identifier("-").is_err());
        assert!(identifier("bo\r\nA1 DELETE INBOX").is_err());
        assert!(identifier("bo\u{7}").is_err());
        assert!(identifier(&"x".repeat(MAX_IDENTIFIER + 1)).is_err());
        assert!(identifier(&"x".repeat(MAX_IDENTIFIER)).is_ok());
        assert_eq!(rights("lrs").unwrap(), "lrs");
        assert_eq!(rights("lrrsl").unwrap(), "lrs");
        assert_eq!(rights("+lr").unwrap(), "+lr");
        assert_eq!(rights("-a").unwrap(), "-a");
        assert_eq!(rights("").unwrap(), "");
        assert!(rights("+").is_err());
        assert!(rights("l r").is_err());
        assert!(rights("LR").is_err());
        assert!(rights("+-l").is_err());
        assert!(rights("lr\"").is_err());
    }

    #[test]
    fn what_servers_send_is_cleaned_and_bounded() {
        let (entries, truncated) = clean_entries(vec![
            ("bo".into(), "lrs!X9".into()),
            ("".into(), "lr".into()),
            ("-".into(), "lr".into()),
            ("evil\u{1b}[2J".into(), "lr".into()),
            ("x".repeat(MAX_IDENTIFIER + 1), "lr".into()),
            ("-guest".into(), "w".into()),
            ("bo".into(), "lrsw".into()),
        ]);
        assert!(!truncated);
        assert_eq!(
            entries,
            [
                AclEntry {
                    identifier: "bo".into(),
                    rights: "lrsw".into()
                },
                AclEntry {
                    identifier: "-guest".into(),
                    rights: "w".into()
                },
            ]
        );
        assert!(entries[1].negative());
        assert_eq!(entries[1].who(), "guest");
        let many = (0..MAX_ENTRIES + 5)
            .map(|i| (format!("u{i}"), "lr".to_owned()))
            .collect();
        let (entries, truncated) = clean_entries(many);
        assert_eq!(entries.len(), MAX_ENTRIES);
        assert!(truncated);
        assert_eq!(clean_rights(&"abc".repeat(100)), "abc");
        let digits: String = ('a'..='z').chain('0'..='9').collect();
        assert_eq!(clean_rights(&digits).len(), 36);
    }

    #[test]
    fn grantable_rights_come_in_groups() {
        let g = clean_grantable((
            "lr".into(),
            vec!["s".into(), "wi".into(), "".into(), "?".into()],
        ));
        assert_eq!(g.required, "lr");
        assert_eq!(g.groups, ["s", "wi"]);
        assert!(g.always('l') && !g.offers('l'));
        assert!(g.offers('w') && g.offers('i') && !g.offers('a'));
        assert_eq!(g.group_of('i'), "wi");
        assert_eq!(g.group_of('a'), "a");
    }
}
