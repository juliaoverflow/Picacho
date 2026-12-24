//! Invitations to other people's calendars and address books that a JMAP
//! server offers (`sync::jmap::invitations`), and the answers to one's own:
//! read for each JMAP account calendars or contacts come from, when pushed
//! and every `EVERY`, kept per account for Settings beside WebDAV's
//! (`dav_invitations`), and answered there.
//!
//! A server may give the same invitation over both: where CalDAV or CardDAV
//! is set up there with the same sign-in, WebDAV's copy is left out.
use super::*;
use crate::sync::jmap::Heard;
use crate::sync::jmap::invitations::{Listed, ShareAnswer, ShareInvitation, Shared};

/// What's kept of one account's invitations and answers.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Kept {
    /// When it was last read, or tried (Unix seconds).
    read: i64,
    /// The server has the capability.
    offered: bool,
    /// The session's address, and the names the account signs in with, to
    /// know the same sign-in's WebDAV invitations by.
    site: String,
    sign_in: Vec<String>,
    /// The longest comment taken, in characters.
    comment_length: usize,
    invitations: Listed<ShareInvitation>,
    answers: Listed<ShareAnswer>,
}

/// What Settings shows of JMAP accounts' invitations, each with its
/// account's id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JmapShares {
    /// Some account's server has them.
    pub offered: bool,
    pub invitations: Vec<(String, ShareInvitation)>,
    pub answers: Vec<(String, ShareAnswer)>,
}

/// Under `jmap_state:<account>:`, so it's forgotten with the account and
/// left out of backups.
fn kept_key(account: &str) -> String {
    format!("jmap_state:{account}:#share-invitations")
}
/// Which Settings page something shared is listed on.
fn page_of(shared: Shared) -> Pim {
    match shared {
        Shared::AddressBook => Pim::Contacts,
        Shared::Calendar | Shared::TaskList | Shared::Untyped => Pim::Calendar,
    }
}

impl Kept {
    /// Whether `dav`, from `user`'s source at `url`, is one of `these`.
    fn has(&self, these: &[ShareInvitation], url: &str, user: &str, dav: &Invitation) -> bool {
        let same_server = || {
            let (Ok(a), Ok(b)) = (url::Url::parse(url), url::Url::parse(&self.site)) else {
                return false;
            };
            crate::sync::dav::same_site(&a, &b)
        };
        self.sign_in.iter().any(|n| n.eq_ignore_ascii_case(user))
            && these.iter().any(|i| {
                (i.shared == Shared::AddressBook) == dav.address_book
                    && i.name == dav.name
                    && if i.address.is_empty() || dav.address.is_empty() {
                        i.from == dav.from
                    } else {
                        i.address.eq_ignore_ascii_case(&dav.address)
                    }
            })
            && same_server()
    }
}

impl Backend {
    fn kept_shares(&self, account: &str) -> Kept {
        self.store
            .preference(&kept_key(account))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    fn keep_shares(&self, account: &str, kept: &Kept) -> Result<()> {
        self.store
            .set_preference(&kept_key(account), &serde_json::to_string(kept)?)
    }
    /// The JMAP accounts sources of `kind` are kept on, each once.
    fn jmap_accounts_of(&self, kind: Pim) -> Vec<String> {
        let mut accounts: Vec<String> = match kind {
            Pim::Calendar => self
                .calendar_source_ids()
                .iter()
                .filter_map(|id| self.in_calendar_source(id, || self.calendar_server()))
                .map(|s| s.jmap_account)
                .collect(),
            Pim::Contacts => self
                .contacts_source_ids()
                .iter()
                .filter_map(|id| self.in_contacts_source(id, || self.contacts_server()))
                .map(|s| s.jmap_account)
                .collect(),
        };
        accounts.sort();
        accounts.dedup();
        accounts.retain(|a| !a.is_empty());
        accounts
    }
    /// The invitations and answers for Settings' page of `kind`, as last
    /// read.
    pub fn jmap_shares(&self, kind: Pim) -> JmapShares {
        let mut out = JmapShares::default();
        for account in self.jmap_accounts_of(kind) {
            let kept = self.kept_shares(&account);
            out.offered |= kept.offered;
            // Accounts sharing one sign-in have the same ones.
            for i in kept.invitations.list {
                if page_of(i.shared) == kind && !out.invitations.iter().any(|(_, o)| *o == i) {
                    out.invitations.push((account.clone(), i));
                }
            }
            for i in kept.answers.list {
                if page_of(i.shared) == kind && !out.answers.iter().any(|(_, o)| *o == i) {
                    out.answers.push((account.clone(), i));
                }
            }
        }
        out
    }

    /// `list`, WebDAV's invitations in source `source`, without those a
    /// JMAP account lists.
    pub(super) fn without_jmap_twins(
        &self,
        kind: Pim,
        source: &str,
        mut list: Vec<Invitation>,
    ) -> Vec<Invitation> {
        if list.is_empty() {
            return list;
        }
        let Some((url, user)) = self.dav_server_and_user(kind, source) else {
            return list;
        };
        for account in self.jmap_accounts_of(kind) {
            let kept = self.kept_shares(&account);
            list.retain(|i| !kept.has(&kept.invitations.list, &url, &user, i));
        }
        list
    }
    fn dav_server_and_user(&self, kind: Pim, source: &str) -> Option<(String, String)> {
        match kind {
            Pim::Calendar => self
                .in_calendar_source(source, || self.calendar_server())
                .map(|s| (s.url, s.user)),
            Pim::Contacts => self
                .in_contacts_source(source, || self.contacts_server())
                .map(|s| (s.url, s.user)),
        }
    }
    /// Drops WebDAV's copies of `gone`, which JMAP no longer lists: they'd
    /// show again until WebDAV's are next read.
    fn drop_dav_twins(&self, kept: &Kept, gone: &[ShareInvitation]) {
        if gone.is_empty() {
            return;
        }
        for kind in [Pim::Calendar, Pim::Contacts] {
            for source in self.dav_sources(kind) {
                let Some((url, user)) = self.dav_server_and_user(kind, &source) else {
                    continue;
                };
                let mut list = self.kept_invitations(kind, &source);
                list.retain(|i| !kept.has(gone, &url, &user, i));
                let _ = self.keep_invitations(kind, &source, &list);
            }
        }
    }

    /// Reads one account's invitations and answers. Returns how many
    /// invitations are new.
    fn read_jmap_shares(&self, account: &str) -> Result<usize> {
        let Some(a) = self.store.accounts()?.into_iter().find(|a| a.id == account) else {
            return Ok(0);
        };
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let before = self.kept_shares(account);
        // Noted first: a server out of reach is asked again only once
        // `EVERY` has passed.
        let mut now = Kept {
            read: chrono::Utc::now().timestamp(),
            ..before.clone()
        };
        self.keep_shares(account, &now)?;
        let read = self.with_jmap(&a, |s| {
            let Some(comment_length) = s.share_comment_length() else {
                return Ok(Kept {
                    read: now.read,
                    ..Default::default()
                });
            };
            Ok(Kept {
                read: now.read,
                offered: true,
                site: s.resource_url().to_owned(),
                sign_in: [a.email.as_str(), &a.username, s.username()]
                    .into_iter()
                    .filter(|n| !n.is_empty())
                    .map(str::to_owned)
                    .collect(),
                comment_length,
                invitations: s.follow_shares(&before.invitations)?,
                answers: s.follow_shares(&before.answers)?,
            })
        });
        now = match read {
            Ok(read) => read,
            // Refused rather than out of reach: asking again at once
            // wouldn't help.
            Err(e) if e.is::<crate::sync::jmap::MethodError>() => return Ok(0),
            Err(e) => return Err(e),
        };
        self.keep_shares(account, &now)?;
        let missing = |from: &Kept, other: &Kept| -> Vec<ShareInvitation> {
            let has = |i: &ShareInvitation| other.invitations.list.iter().any(|o| o.id == i.id);
            let list = &from.invitations.list;
            list.iter().filter(|i| !has(i)).cloned().collect()
        };
        if now.offered {
            self.drop_dav_twins(&now, &missing(&before, &now));
        }
        Ok(missing(&now, &before).len())
    }
    /// Reads every source's invitations, JMAP's and WebDAV's, now (`force`)
    /// or where `EVERY` has passed. Returns how many are new.
    pub fn read_share_invitations(&self, force: bool) -> usize {
        let now = chrono::Utc::now().timestamp();
        let mut accounts = self.jmap_accounts_of(Pim::Calendar);
        accounts.extend(self.jmap_accounts_of(Pim::Contacts));
        accounts.sort();
        accounts.dedup();
        let mut new = 0;
        for account in accounts {
            let last = self.kept_shares(&account).read;
            if force || now - last >= EVERY || last > now {
                new += self.read_jmap_shares(&account).unwrap_or(0);
            }
        }
        // After JMAP's, which WebDAV's copies are left out by.
        new + self.read_dav_invitations(force)
    }
    /// Reads `account`'s again where a push said they changed, noting in
    /// `read` or `failed` how it went (`refresh_pushed_pim`).
    pub(in super::super) fn read_pushed_invitations(
        &self,
        account: &str,
        heard: Heard,
        read: &mut Heard,
        failed: &mut Heard,
    ) {
        if heard.invitations {
            match self.read_jmap_shares(account) {
                Ok(_) => read.invitations = true,
                Err(_) => failed.invitations = true,
            }
        }
    }

    /// Accepts (`accept`) or declines invitation `id` of JMAP account
    /// `account`, with a comment its owner sees (none if empty). What was
    /// accepted is read with the rest.
    pub fn answer_jmap_invitation(
        &self,
        account: &str,
        id: &str,
        accept: bool,
        comment: &str,
    ) -> Result<()> {
        let shared = {
            let a = self.share_account(account)?;
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let mut kept = self.kept_shares(account);
            let at = kept.invitations.list.iter().position(|i| i.id == id);
            let at = at.with_context(|| t!("share-invitations-gone"))?;
            let comment: String = comment
                .trim()
                .chars()
                .filter(|c| !c.is_control() || *c == '\n')
                .collect();
            let length = comment.chars().count();
            ensure!(
                length <= kept.comment_length,
                t!(
                    "share-invitations-comment-too-long",
                    length = length,
                    most = kept.comment_length
                )
            );
            let answered =
                self.with_jmap(&a, |s| s.answer_share_invitation(id, accept, &comment))?;
            // Answered, or gone from the server: off the list either way.
            let i = kept.invitations.list.remove(at);
            self.keep_shares(account, &kept)?;
            self.drop_dav_twins(&kept, std::slice::from_ref(&i));
            ensure!(answered, t!("share-invitations-gone"));
            i.shared
        };
        if accept {
            // As if pushed: what can't be read now is tried again.
            let calendars = page_of(shared) == Pim::Calendar;
            crate::manage::backend::jmap_push::note_pim(
                account,
                Heard {
                    calendars,
                    tasks: calendars,
                    contacts: !calendars,
                    ..Default::default()
                },
            );
            self.refresh_pushed_pim();
        }
        Ok(())
    }
    /// Removes the answer `id` to one of `account`'s invitations, once
    /// read.
    pub fn dismiss_share_answer(&self, account: &str, id: &str) -> Result<()> {
        let a = self.share_account(account)?;
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let mut kept = self.kept_shares(account);
        ensure!(
            kept.answers.list.iter().any(|i| i.id == id),
            t!("share-invitations-gone")
        );
        self.with_jmap(&a, |s| s.dismiss_share_answer(id))?;
        kept.answers.list.retain(|i| i.id != id);
        self.keep_shares(account, &kept)
    }
    fn share_account(&self, account: &str) -> Result<crate::manage::model::Account> {
        self.store
            .accounts()?
            .into_iter()
            .find(|a| a.id == account)
            .with_context(|| t!("share-invitations-gone"))
    }
}

#[cfg(test)]
#[path = "jmap_invitations_tests.rs"]
mod tests;
