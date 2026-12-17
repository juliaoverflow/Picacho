//! Sharing the account's own Proton calendars with other Proton users, and
//! their public links, as Proton's settings do.
//!
//! A calendar is shared by inviting someone: the calendar's passphrase
//! session key is wrapped to their address key and signed with the
//! owner's (`calendar.sharing.invite`, a critical context), so only they
//! can open it and Proton can't hand them another calendar. They accept in
//! a Proton app; until then the invitation is listed as waiting. Members
//! and invitations may see everything (`FULL_VIEW`) or change events too
//! (`EDIT`). Taking someone off doesn't change the calendar's key: what
//! they read before stays readable to them, as in Proton's apps.
//!
//! Calendars others share with the account are invitations until taken
//! up: accepting one opens its passphrase with the invited address's keys
//! and checks the sharer's signature against the keys pinned in their
//! Proton contact (over the passphrase's session key in the sharing
//! context, or over the passphrase, as older apps signed), then signs the
//! passphrase with the address's own key, as Proton's apps do. Where the
//! sharer has no pinned key their signature can't be checked, and the
//! person is told so; where it doesn't verify, the invitation isn't taken.
//!
//! A public link serves the calendar as an iCalendar feed to whoever has
//! its address: busy times only, or every event. The address carries a
//! cache key Proton never keeps in the clear (it's encrypted to the
//! owner's address keys) and, for every event, a key that opens the
//! calendar's passphrase; it's a secret, so it isn't logged.
use super::*;
use protected_email_bridge::calendar::model::{
    CalendarUrl, Member, ShareInvitation, access_level, permission, share_status,
};
use protected_email_bridge::calendar::{context, crypt::service_canonical, links, sharing};
use protected_email_bridge::crypto::SigContext;

/// Proton's most members and waiting invitations of one calendar
/// (`MEMBERS_MAX`).
pub const MAX_MEMBERS: usize = 49;
/// Proton's most public links of one calendar (`LINKS_MAX`).
pub const MAX_LINKS: usize = 5;
/// The longest purpose (a link's label) Proton keeps, in characters.
pub const MAX_PURPOSE: usize = 500;
/// The most members, invitations or links read from one answer.
const MAX_LISTED: usize = 200;
/// The longest address taken.
const MAX_ADDRESS: usize = 254;

/// Where someone a calendar is shared with stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareState {
    Member,
    /// Invited and not answered yet.
    Invited,
    /// Invited and declined.
    Declined,
}

/// Someone one of the account's calendars is shared with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarShare {
    /// Their member id, or their invitation's.
    pub id: String,
    pub email: String,
    /// They may change events (`EDIT`), not only see them (`FULL_VIEW`).
    pub writes: bool,
    pub state: ShareState,
}

/// A public link of one of the account's calendars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicLink {
    pub id: String,
    /// Every event's details; else busy times alone.
    pub full: bool,
    /// What it's for, as its owner labelled it.
    pub purpose: String,
    /// Its address; `None` where it couldn't be opened here.
    pub url: Option<String>,
    pub created: i64,
}

/// A calendar someone shares with the account, not taken up yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedInvitation {
    pub id: String,
    pub calendar: String,
    /// The calendar's name, as the sharer gave it.
    pub name: String,
    /// Who shares it.
    pub from: String,
    /// The account's address it's shared with.
    pub to: String,
    /// It may be changed too, not only seen.
    pub writes: bool,
}

/// The longest calendar name shown from an invitation, in characters.
const MAX_SHARED_NAME: usize = 100;

/// The permissions Proton keeps for those who see a calendar, or also
/// change its events.
pub fn share_permissions(writes: bool) -> i64 {
    if writes {
        permission::EDIT
    } else {
        permission::FULL_VIEW
    }
}

/// An address someone typed, checked: one line, an `@`, a bounded length.
fn plain_address(email: &str) -> Result<String> {
    let e = email.trim().trim_start_matches("mailto:").trim();
    ensure!(
        !e.is_empty()
            && e.len() <= MAX_ADDRESS
            && e.contains('@')
            && !e.contains(|c: char| c.is_whitespace() || c.is_control() || c == ','),
        t!("sync-proton-share-not-an-address", address = e.to_owned())
    );
    Ok(e.to_owned())
}

/// A purpose as Proton keeps it: one line, trailing spaces gone, bounded.
fn clean_purpose(purpose: &str) -> Result<Option<String>> {
    let one: String = purpose
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let one = one.trim_end().to_owned();
    ensure!(
        one.chars().count() <= MAX_PURPOSE,
        t!(
            "sync-proton-share-purpose-too-long",
            most = MAX_PURPOSE as i64
        )
    );
    Ok((!one.trim().is_empty()).then_some(one))
}

/// Who a calendar is shared with, from Proton's members and invitations:
/// the account's own members left out, and accepted invitations (they're
/// members now). Each once, by its id.
pub fn share_entries(
    members: &[Member],
    invitations: &[ShareInvitation],
    own_addresses: &HashSet<String>,
) -> Vec<CalendarShare> {
    let mut out: Vec<CalendarShare> = Vec::new();
    let usable = |id: &str, email: &str| {
        safe_id(id).is_ok() && !email.is_empty() && email.len() <= MAX_ADDRESS
    };
    for m in members.iter().take(MAX_LISTED) {
        if own_addresses.contains(&m.address_id) || !usable(&m.id, &m.email) {
            continue;
        }
        out.push(CalendarShare {
            id: m.id.clone(),
            email: m.email.clone(),
            writes: m.permissions & permission::WRITE != 0,
            state: ShareState::Member,
        });
    }
    for i in invitations.iter().take(MAX_LISTED) {
        let state = match i.status {
            share_status::PENDING => ShareState::Invited,
            share_status::REJECTED => ShareState::Declined,
            _ => continue,
        };
        if !usable(&i.id, &i.email) || out.iter().any(|s| s.id == i.id) {
            continue;
        }
        out.push(CalendarShare {
            id: i.id.clone(),
            email: i.email.clone(),
            writes: i.permissions & permission::WRITE != 0,
            state,
        });
    }
    out
}

/// An invitation as shown: its texts one line each, bounded.
pub fn shared_invitation(i: ShareInvitation) -> SharedInvitation {
    let one_line = |s: &str, most: usize| -> String {
        s.chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(most)
            .collect::<String>()
            .trim()
            .to_owned()
    };
    let calendar = i.calendar.clone().unwrap_or_default();
    SharedInvitation {
        name: one_line(&calendar.name, MAX_SHARED_NAME),
        from: one_line(&calendar.sender_email, MAX_ADDRESS),
        to: one_line(&i.email, MAX_ADDRESS),
        writes: i.permissions & permission::WRITE != 0,
        calendar: i.calendar_id,
        id: i.id,
    }
}

/// A link's purpose, decrypted with the address's keys: one line, bounded;
/// empty where there's none or it can't be read.
fn link_purpose(url: &CalendarUrl, ring: &KeyRing) -> String {
    url.encrypted_purpose
        .as_deref()
        .filter(|p| !p.is_empty() && p.len() <= 64 * 1024)
        .and_then(|p| ring.decrypt(p.as_bytes()).ok())
        .and_then(|d| String::from_utf8(d.data).ok())
        .map(|p| {
            p.chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .take(MAX_PURPOSE)
                .collect::<String>()
                .trim()
                .to_owned()
        })
        .unwrap_or_default()
}

impl Session {
    /// The calendar's passphrase and its session key, opened with the
    /// account's member's address keys (its signature checked).
    fn calendar_secret(
        &self,
        cal: &ProtonCalendar,
    ) -> Result<protected_email_bridge::calendar::keys::CalendarKeys> {
        let v = self.pim_get(
            &format!("/calendar/v1/{}/bootstrap", safe_id(&cal.id)?),
            &[],
        )?;
        let bootstrap: protected_email_bridge::calendar::model::Bootstrap =
            serde_json::from_value(v)?;
        let mine: HashSet<String> = self.ctx.addresses().into_iter().map(|a| a.id).collect();
        protected_email_bridge::calendar::keys::unlock_with(&bootstrap, |member| {
            let m = bootstrap.members.iter().find(|m| m.id == member)?;
            mine.contains(&m.address_id)
                .then(|| (m.address_id.clone(), self.ctx.keyring(&m.address_id)))
        })
        .explained()
        .context(t!("sync-proton-pim-this-calendars-keys-couldnt-be"))
    }

    /// A calendar the account owns, which it may share and link to.
    fn owned(cal: &ProtonCalendar) -> Result<&ProtonCalendar> {
        ensure!(cal.shareable(), t!("sync-proton-share-only-your-own"));
        Ok(cal)
    }

    fn members_of(&self, cal: &ProtonCalendar) -> Result<(Vec<Member>, Vec<ShareInvitation>)> {
        let id = safe_id(&cal.id)?;
        let members = self.pim_get(&format!("/calendar/v1/{id}/members/all"), &[])?;
        let invitations = self.pim_get(&format!("/calendar/v1/{id}/invitations"), &[])?;
        let read = |v: &Value| -> Vec<Value> {
            v.as_array()
                .map(|a| a.iter().take(MAX_LISTED).cloned().collect())
                .unwrap_or_default()
        };
        Ok((
            serde_json::from_value(Value::Array(read(&members["Members"]))).unwrap_or_default(),
            serde_json::from_value(Value::Array(read(&invitations["Invitations"])))
                .unwrap_or_default(),
        ))
    }

    /// Who one of the account's own calendars is shared with: members,
    /// and invitations not taken up.
    pub fn calendar_shares(&self, cal: &ProtonCalendar) -> Result<Vec<CalendarShare>> {
        let cal = Self::owned(cal)?;
        let (members, invitations) = self.members_of(cal)?;
        let mine: HashSet<String> = self.ctx.addresses().into_iter().map(|a| a.id).collect();
        Ok(share_entries(&members, &invitations, &mine))
    }

    /// Shares one of the account's calendars with a Proton user (their
    /// address), to see its events or also change them. Someone already
    /// a member or invited keeps their place with the access asked.
    pub fn share_calendar(&self, cal: &ProtonCalendar, email: &str, writes: bool) -> Result<()> {
        let cal = Self::owned(cal)?;
        let email = plain_address(email)?;
        let canonical = service_canonical(&email);
        let own: HashSet<String> = self
            .ctx
            .addresses()
            .iter()
            .map(|a| service_canonical(&a.email))
            .collect();
        ensure!(
            !own.contains(&canonical),
            t!("sync-proton-share-not-with-yourself")
        );
        let permissions = share_permissions(writes);
        let shares = self.calendar_shares(cal)?;
        if let Some(s) = shares
            .iter()
            .find(|s| service_canonical(&s.email) == canonical)
        {
            return self.set_share(cal, s, Some(writes));
        }
        let taken = shares
            .iter()
            .filter(|s| s.state != ShareState::Declined)
            .count();
        ensure!(
            taken < MAX_MEMBERS,
            t!("sync-proton-share-too-many", most = MAX_MEMBERS as i64)
        );
        // A Proton user's key for this (not mail), as Proton's apps take it.
        let found = block_on(protected_email_bridge::mobile::mail::api::all_public_keys(
            &self.ctx.client,
            &email,
            Some(true),
        ))
        .explained()?;
        // Not shared with keys Proton's log contradicts.
        if let Some(kt) = self.kt_if_on()? {
            self.refuse_unverified(&kt, &email, &found)?;
        }
        let key = found
            .is_internal()
            .then(|| {
                found
                    .address
                    .keys
                    .iter()
                    .filter(|k| k.flags & 3 == 3)
                    .find_map(|k| pcrypto::parse_public_key(k.public_key.as_bytes()).ok())
            })
            .flatten()
            .with_context(|| {
                t!(
                    "sync-proton-share-not-a-proton-user",
                    address = email.clone()
                )
            })?;
        let secret = self.calendar_secret(cal)?;
        let ring = self.ctx.keyring(&secret.address_id).explained()?;
        let signature = sharing::invite_signature(
            &secret.passphrase_session_key,
            ring.first().explained()?,
            &SigContext::new(
                super::super::drive::SIG_CONTEXT_NOTATION,
                context::SHARING_INVITE,
                true,
            ),
        )
        .explained()?;
        let body = sharing::invite_body(
            &secret.address_id,
            &signature,
            &[(email, key, permissions)],
            &secret.passphrase_session_key,
        )
        .explained()?;
        self.pim(
            reqwest::Method::POST,
            &format!("/calendar/v1/{}/members", safe_id(&cal.id)?),
            &[],
            Some(&body),
        )
        .map(drop)
    }

    /// Changes what someone a calendar is shared with may do, or (`None`)
    /// stops sharing it with them: a member is taken off (Proton may ask
    /// for the password first), an invitation taken back.
    pub fn set_share(
        &self,
        cal: &ProtonCalendar,
        share: &CalendarShare,
        writes: Option<bool>,
    ) -> Result<()> {
        let cal = Self::owned(cal)?;
        let calendar = safe_id(&cal.id)?;
        let id = safe_id(&share.id)?;
        let (method, path, body) = match (share.state, writes) {
            (ShareState::Member, Some(w)) => (
                reqwest::Method::PUT,
                format!("/calendar/v1/{calendar}/members/{id}/permission"),
                Some(json!({"Permissions": share_permissions(w)})),
            ),
            (ShareState::Member, None) => (
                reqwest::Method::DELETE,
                format!("/calendar/v1/{calendar}/members/{id}"),
                None,
            ),
            (ShareState::Invited, Some(w)) => (
                reqwest::Method::PUT,
                format!("/calendar/v1/{calendar}/invitations/{id}"),
                Some(json!({"Permissions": share_permissions(w)})),
            ),
            (ShareState::Invited | ShareState::Declined, None) => (
                reqwest::Method::DELETE,
                format!("/calendar/v1/{calendar}/invitations/{id}"),
                None,
            ),
            // Declined: asked again, as a new invitation.
            (ShareState::Declined, Some(w)) => {
                self.pim(
                    reqwest::Method::DELETE,
                    &format!("/calendar/v1/{calendar}/invitations/{id}"),
                    &[],
                    None,
                )?;
                return self.share_calendar(cal, &share.email, w);
            }
        };
        self.pim(method, &path, &[], body.as_ref()).map(drop)
    }

    /// The public links of one of the account's calendars, each with its
    /// address where it can be opened here.
    pub fn public_links(&self, cal: &ProtonCalendar) -> Result<Vec<PublicLink>> {
        let cal = Self::owned(cal)?;
        let v = self.pim_get(&format!("/calendar/v1/{}/urls", safe_id(&cal.id)?), &[])?;
        let listed: Vec<CalendarUrl> = v["CalendarUrls"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(MAX_LISTED)
                    .filter_map(|u| serde_json::from_value(u.clone()).ok())
                    .collect()
            })
            .unwrap_or_default();
        if listed.is_empty() {
            return Ok(Vec::new());
        }
        let secret = self.calendar_secret(cal)?;
        let ring = self.ctx.keyring(&secret.address_id).explained()?;
        Ok(listed
            .into_iter()
            .filter(|u| safe_id(&u.id).is_ok())
            .map(|u| PublicLink {
                url: links::rebuild(
                    spec::CALENDAR_PUBLIC_LINK_BASE_URL,
                    &u,
                    &ring,
                    &secret.passphrase,
                )
                .ok(),
                purpose: link_purpose(&u, &ring),
                full: u.access_level == access_level::FULL,
                created: u.create_time,
                id: u.id,
            })
            .collect())
    }

    /// Makes a public link of one of the account's calendars: every event
    /// (`full`) or busy times alone, labelled with `purpose`.
    pub fn create_public_link(
        &self,
        cal: &ProtonCalendar,
        full: bool,
        purpose: &str,
    ) -> Result<PublicLink> {
        let cal = Self::owned(cal)?;
        let purpose = clean_purpose(purpose)?;
        let id = safe_id(&cal.id)?;
        let listed = self.pim_get(&format!("/calendar/v1/{id}/urls"), &[])?;
        ensure!(
            listed["CalendarUrls"].as_array().map_or(0, Vec::len) < MAX_LINKS,
            t!("sync-proton-share-too-many-links", most = MAX_LINKS as i64)
        );
        let secret = self.calendar_secret(cal)?;
        let ring = self.ctx.keyring(&secret.address_id).explained()?;
        let level = if full {
            access_level::FULL
        } else {
            access_level::LIMITED
        };
        let link = links::NewLink::generate(
            level,
            Some((secret.passphrase.as_str(), secret.passphrase_id.as_str())),
        )
        .explained()?;
        let body = link
            .body(&ring.public_keys(), purpose.as_deref())
            .explained()?;
        let made = self.pim(
            reqwest::Method::POST,
            &format!("/calendar/v1/{id}/urls"),
            &[],
            Some(&body),
        )?;
        let record: CalendarUrl = serde_json::from_value(made["CalendarUrl"].clone())?;
        safe_id(&record.id)?;
        Ok(PublicLink {
            url: Some(links::link_url(
                spec::CALENDAR_PUBLIC_LINK_BASE_URL,
                &record.id,
                &link.cache_key,
                link.passphrase_key.as_deref().map(|k| k.as_slice()),
            )),
            purpose: purpose.unwrap_or_default(),
            full,
            created: record.create_time,
            id: record.id,
        })
    }

    /// Labels a public link `purpose` (empty: no label), encrypted to the
    /// calendar address's keys as when it was made.
    pub fn set_public_link_purpose(
        &self,
        cal: &ProtonCalendar,
        link: &str,
        purpose: &str,
    ) -> Result<()> {
        let cal = Self::owned(cal)?;
        let purpose = clean_purpose(purpose)?;
        let secret = self.calendar_secret(cal)?;
        let ring = self.ctx.keyring(&secret.address_id).explained()?;
        let encrypted = purpose
            .map(|p| {
                pcrypto::encrypt_sign_many(p.as_bytes(), &ring.public_keys(), None)
                    .and_then(|m| pcrypto::armor_message(&m, None))
                    .explained()
            })
            .transpose()?;
        self.pim(
            reqwest::Method::PUT,
            &format!("/calendar/v1/{}/urls/{}", safe_id(&cal.id)?, safe_id(link)?),
            &[],
            Some(&json!({"EncryptedPurpose": encrypted})),
        )
        .map(drop)
    }

    fn my_invitations(&self) -> Result<Vec<ShareInvitation>> {
        let v = self.pim_get("/calendar/v1/invitations", &[])?;
        let now = chrono::Utc::now().timestamp();
        Ok(v["Invitations"]
            .as_array()
            .into_iter()
            .flatten()
            .take(MAX_LISTED)
            .filter_map(|i| serde_json::from_value::<ShareInvitation>(i.clone()).ok())
            .filter(|i| i.status == share_status::PENDING && !i.is_expired(now))
            .filter(|i| safe_id(&i.id).is_ok() && safe_id(&i.calendar_id).is_ok())
            .collect())
    }

    /// The calendars others share with the account, waiting for an answer.
    pub fn calendar_invitations(&self) -> Result<Vec<SharedInvitation>> {
        Ok(self
            .my_invitations()?
            .into_iter()
            .map(shared_invitation)
            .collect())
    }

    /// Takes up (`accept`) or declines a calendar shared with the account.
    /// Accepted, says whether the sharer's signature was checked against
    /// a key pinned for them (`None`: none is pinned).
    pub fn answer_calendar_invitation(&self, id: &str, accept: bool) -> Result<Option<bool>> {
        let inv = self
            .my_invitations()?
            .into_iter()
            .find(|i| i.id == id)
            .context(t!("sync-proton-share-invitation-gone"))?;
        let address = self
            .ctx
            .addresses()
            .into_iter()
            .find(|a| a.email.eq_ignore_ascii_case(inv.email.trim()))
            .context(t!("sync-proton-share-not-your-address"))?;
        let calendar = safe_id(&inv.calendar_id)?;
        let address_id = safe_id(&address.id)?;
        if !accept {
            return self
                .pim(
                    reqwest::Method::PUT,
                    &format!("/calendar/v1/{calendar}/invitations/{address_id}/reject"),
                    &[],
                    None,
                )
                .map(|_| None);
        }
        let ring = self.ctx.keyring(&address.id).explained()?;
        let sender = inv
            .calendar
            .as_ref()
            .map(|c| c.sender_email.clone())
            .unwrap_or_default();
        let pinned = if sender.is_empty() {
            Vec::new()
        } else {
            let mobile = self.mobile_session()?;
            block_on(protected_email_bridge::mobile::contacts::send_prefs(
                &mobile, &sender,
            ))
            .map(|p| p.pinned_keys)
            .unwrap_or_default()
        };
        let (signature, verified) = sharing::accept_payload(
            &inv,
            &ring,
            &pinned,
            Some((
                super::super::drive::SIG_CONTEXT_NOTATION,
                context::SHARING_INVITE,
            )),
            false,
        )
        .explained()
        .context(t!("sync-proton-share-not-verified", from = sender.clone()))?;
        self.pim(
            reqwest::Method::PUT,
            &format!("/calendar/v1/{calendar}/invitations/{address_id}/accept"),
            &[],
            Some(&json!({"Signature": signature})),
        )?;
        Ok(verified)
    }

    /// Deletes a public link: its address stops working.
    pub fn delete_public_link(&self, cal: &ProtonCalendar, link: &str) -> Result<()> {
        let cal = Self::owned(cal)?;
        self.pim(
            reqwest::Method::DELETE,
            &format!("/calendar/v1/{}/urls/{}", safe_id(&cal.id)?, safe_id(link)?),
            &[],
            None,
        )
        .map(drop)
    }
}

#[cfg(test)]
#[path = "share_tests.rs"]
mod tests;
