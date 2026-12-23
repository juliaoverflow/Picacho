//! Tasks, notes and free/busy that come by mail (iMIP, RFC 6047; RFC 5546
//! §3.3–§3.5): a task assigned to you, answered and put in the task list
//! (and told failed when it fails here, RFC 10051 §9.1); an assignee's
//! answer to a task you organize, noted on it, with what its TASK-MODE
//! does then (RFC 10051 §10.4);
//! a published task or journal entry added to the tasks or notes; a
//! cancelled one taken out; and a request for your free/busy answered
//! from the calendars kept here.
//!
//! What mail may replace is guarded as events are: a task or note already
//! here by the same UID is only replaced or removed by mail from its own
//! organizer that the sender's domain vouches for (`require_vouched`);
//! one of your own (no organizer) never is.
use super::*;
use crate::sync::caldav::{Journal, Stored};
use crate::sync::ical::{self, Event, PartStat, imip};

impl Backend {
    /// Whether `m`'s source, where it's downloaded, has a part an
    /// invitation may be in that isn't listed as a file: a calendar
    /// without a name, as Exchange sends, or winmail.dat with a meeting.
    pub fn holds_invitation(&self, m: &Mail) -> bool {
        const PARTS: [&[u8]; 3] = [b"text/calendar", b"ms-tnef", b"winmail.dat"];
        self.store.raw(&m.id).ok().flatten().is_some_and(|raw| {
            let raw = raw.to_ascii_lowercase();
            PARTS
                .iter()
                .any(|part| memchr::memmem::find(&raw, part).is_some())
        })
    }

    /// The first task in message `m`.
    fn mailed_task(&self, a: &Account, m: &Mail) -> Result<(String, Event)> {
        let cal = self
            .invitation(a, m)?
            .with_context(|| t!("manage-imip-no-task"))?;
        let task = cal
            .tasks
            .into_iter()
            .next()
            .with_context(|| t!("manage-imip-no-task"))?;
        ensure!(!task.uid.trim().is_empty(), t!("manage-imip-no-task"));
        Ok((cal.method, task))
    }

    /// Whether the task or note a cancellation in `cal` names is kept
    /// here.
    pub fn mailed_item_kept(&self, cal: &ical::Calendar) -> bool {
        if let Some(task) = cal.tasks.first() {
            return self.kept_task(&task.uid).is_some();
        }
        cal.journals
            .first()
            .is_some_and(|note| self.user_notes(None).iter().any(|n| n.uid() == note.uid))
    }

    /// The open task kept here with this UID, where there is one.
    fn kept_task(&self, uid: &str) -> Option<Stored> {
        self.calendar_tasks()
            .into_iter()
            .find(|s| s.event.uid == uid)
    }

    /// Adds the task in `m` (published, or assigned to you) to where new
    /// tasks go. One already there is replaced only by mail from its
    /// organizer, vouched for.
    pub fn add_task_from_mail(&self, a: &Account, m: &Mail) -> Result<()> {
        let (method, task) = self.mailed_task(a, m)?;
        ensure!(
            method != "CANCEL" && !task.cancelled,
            t!("manage-imip-task-cancelled")
        );
        if let Some(kept) = self.kept_task(&task.uid) {
            self.require_organizer(a, m, &kept, &task)?;
        }
        self.import_tasks(vec![task], None, None).map(drop)
    }

    /// Answers a task assigned to you (RFC 5546 §3.4.3): tells its
    /// organizer from the address it was assigned to, and puts it in the
    /// task list with your answer (accepted, or failed: RFC 10051's
    /// PARTSTAT=FAILED, which fails your copy too), or takes it out
    /// (declined).
    /// Returns a note where the task list couldn't be changed.
    pub fn answer_task(&self, a: &Account, m: &Mail, status: PartStat) -> Result<Option<String>> {
        let (method, task) = self.mailed_task(a, m)?;
        ensure!(method == "REQUEST", t!("manage-imip-no-task"));
        ensure!(!task.cancelled, t!("manage-imip-task-cancelled"));
        task.organizer
            .as_ref()
            .with_context(|| t!("manage-calendar-this-invitation-doesnt-say-who-to"))?;
        let (me, my_name) = invited_as(a, &task.attendees);
        let kept = self.kept_task(&task.uid);
        if let Some(kept) = &kept {
            self.require_organizer(a, m, kept, &task)?;
        }
        self.send_task_answer(a, &task, &me, &my_name, status, &m.message_id)?;
        self.note_answer(&task.uid, status)?;
        if self.calendar_server().is_none() {
            return Ok(None);
        }
        let filed = match status {
            PartStat::Declined => match kept {
                Some(_) => self.delete_task(&task.uid),
                None => Ok(()),
            },
            _ => {
                let mut mine = task.clone();
                with_own_answer(&mut mine, &me, status);
                self.import_tasks(vec![mine], None, None).map(drop)
            }
        };
        Ok(filed.err().map(|e| {
            t!(
                "manage-imip-answer-sent-task-not-changed",
                error = format!("{e:#}")
            )
        }))
    }

    /// Tells the organizer of task `task` your answer `status` (RFC 5546
    /// §3.4.3), from `me`, of account `a`: a REPLY naming you alone.
    fn send_task_answer(
        &self,
        a: &Account,
        task: &Event,
        me: &str,
        my_name: &str,
        status: PartStat,
        in_reply_to: &str,
    ) -> Result<()> {
        let organizer = task
            .organizer
            .clone()
            .with_context(|| t!("manage-calendar-this-invitation-doesnt-say-who-to"))?;
        let reply = ical::reply(task, me, my_name, status)?;
        let summary = if task.summary.trim().is_empty() {
            crate::i18n::in_outgoing(|| t!("outgoing-task-untitled").to_owned())
        } else {
            task.summary.clone()
        };
        let who = if my_name.is_empty() { me } else { my_name };
        let text = crate::i18n::in_outgoing(|| {
            t!(
                "outgoing-task-answer",
                who = who,
                task = summary.clone(),
                status = status.as_str().to_ascii_lowercase()
            )
        }) + "\r\n";
        let subject = crate::i18n::in_outgoing(|| format!("{}: {summary}", status.verb()));
        let raw = super::calendar::imip(
            me,
            my_name,
            std::slice::from_ref(&organizer.email),
            &subject,
            &text,
            "REPLY",
            &reply,
            in_reply_to,
        );
        let raw = self
            .protect_raw_for_rules(a, me, std::slice::from_ref(&organizer.email), &raw)?
            .into_owned();
        self.send_raw(a, me, &organizer.email, &raw)
    }

    /// The account task `e` is assigned to you in by someone else, with
    /// the address (and name) it's assigned to: one of your addresses among
    /// its attendees, its organizer none of them.
    pub(super) fn assigned_as(&self, e: &Event) -> Option<(Account, String, String)> {
        let organizer = e.organizer.as_ref().filter(|o| !o.email.is_empty())?;
        self.store.accounts().ok()?.into_iter().find_map(|a| {
            let mine = |address: &str| {
                a.email.eq_ignore_ascii_case(address)
                    || a.identities
                        .iter()
                        .any(|i| i.email.trim().eq_ignore_ascii_case(address))
            };
            if mine(&organizer.email) || !e.attendees.iter().any(|at| mine(&at.email)) {
                return None;
            }
            let (me, name) = invited_as(&a, &e.attendees);
            Some((a, me, name))
        })
    }

    /// Where a task assigned to you by someone else turned failed here
    /// (`before` to `after`): your part of it says so (PARTSTAT=FAILED,
    /// RFC 10051 §9.1), and its organizer is told. `after` is changed to
    /// carry your answer before it's saved. Returns who is to be told.
    pub(super) fn failed_assigned_task(
        &self,
        before: &Event,
        after: &mut Event,
    ) -> Option<(Account, String, String)> {
        let failed = |e: &Event| !e.completed && e.status == "FAILED";
        if failed(before) || !failed(after) {
            return None;
        }
        let assigned = self.assigned_as(after)?;
        with_own_answer(after, &assigned.1, PartStat::Failed);
        Some(assigned)
    }

    /// Tells the organizer of `task` (as saved) that you couldn't do it,
    /// from the account `failed_assigned_task` found.
    pub(super) fn tell_task_failed(
        &self,
        task: &Event,
        (a, me, name): (Account, String, String),
    ) -> Result<()> {
        self.send_task_answer(&a, task, &me, &name, PartStat::Failed, "")?;
        self.note_answer(&task.uid, PartStat::Failed)
    }

    /// Whether `address` is one of your accounts' addresses.
    fn is_my_address(&self, address: &str) -> bool {
        self.store.accounts().is_ok_and(|accounts| {
            accounts.iter().any(|a| {
                a.email.eq_ignore_ascii_case(address)
                    || a.identities
                        .iter()
                        .any(|i| i.email.trim().eq_ignore_ascii_case(address))
            })
        })
    }

    /// An assignee's answer (REPLY) to a task you organize, kept here: their
    /// PARTSTAT is noted on it, and its TASK-MODE (RFC 10051 §10.4) does
    /// what it says, as the organizer's server would (done once everyone's
    /// done, failed once one couldn't). Only from the assignee answering,
    /// vouched for. Returns who answered what.
    pub fn apply_task_reply(&self, a: &Account, m: &Mail) -> Result<String> {
        let (method, answer) = self.mailed_task(a, m)?;
        ensure!(
            method == "REPLY",
            t!("manage-calendar-this-message-isnt-an-answer-to")
        );
        let guest = answer
            .attendees
            .first()
            .with_context(|| t!("manage-calendar-the-answer-doesnt-say-who-its"))?;
        let status = guest.status.unwrap_or(PartStat::NeedsAction);
        ensure!(
            m.from.eq_ignore_ascii_case(&guest.email),
            t!(
                "manage-calendar-this-answer-is-for-but-came",
                email = guest.email,
                from = m.from
            )
        );
        let kept = self
            .kept_task(&answer.uid)
            .with_context(|| t!("manage-imip-task-not-in-list"))?;
        ensure!(
            kept.event
                .organizer
                .as_ref()
                .is_some_and(|o| self.is_my_address(&o.email)),
            t!("manage-imip-task-not-yours")
        );
        ensure!(
            kept.event
                .attendees
                .iter()
                .any(|at| at.email.eq_ignore_ascii_case(&guest.email)),
            t!(
                "manage-calendar-isnt-a-guest-of-this-event",
                email = guest.email
            )
        );
        self.require_vouched(a, m)?;
        let email = guest.email.clone();
        let now = chrono::Utc::now().timestamp();
        self.change_task(&answer.uid, &|e: &mut Event| {
            with_partstat(e, &email, status);
            ical::task_ext::apply_task_mode(e, now);
        })?;
        let who = if guest.name.is_empty() {
            guest.email.clone()
        } else {
            guest.name.clone()
        };
        Ok(format!("{who}: {}", status.verb().to_lowercase()))
    }

    /// Fails the open tasks you organize whose TASK-MODE fails them once
    /// they're past due undone (AUTOMATIC-FAILURE, AUTOMATIC, SERVER; RFC
    /// 10051 §10.4), as the organizer's server would. Repeating tasks are
    /// left alone: each occurrence is due in turn. Returns how many failed.
    pub fn fail_overdue_tasks(&self) -> Result<usize> {
        let now = chrono::Utc::now().timestamp();
        let mut failed = 0;
        for t in self.calendar_tasks() {
            let e = &t.event;
            let mine = e
                .organizer
                .as_ref()
                .is_some_and(|o| self.is_my_address(&o.email));
            if !mine
                || !e.recurrence.is_empty()
                || ical::task_ext::task_mode_outcome(e, now) != Some("FAILED")
            {
                continue;
            }
            if self.change_task(&e.uid, &|e: &mut Event| {
                ical::task_ext::apply_task_mode(e, now);
            })? {
                failed += 1;
            }
        }
        Ok(failed)
    }

    /// Takes the task a cancellation in `m` names out of the task list:
    /// only on its organizer's word, vouched for.
    pub fn remove_cancelled_task(&self, a: &Account, m: &Mail) -> Result<()> {
        let (method, task) = self.mailed_task(a, m)?;
        ensure!(
            method == "CANCEL" || task.cancelled,
            t!("manage-imip-no-task")
        );
        let kept = self
            .kept_task(&task.uid)
            .with_context(|| t!("manage-imip-task-not-in-list"))?;
        self.require_organizer(a, m, &kept, &task)?;
        self.delete_task(&task.uid)
    }

    /// The first journal entry in message `m`.
    fn mailed_note(&self, a: &Account, m: &Mail) -> Result<(String, Journal)> {
        let cal = self
            .invitation(a, m)?
            .with_context(|| t!("manage-imip-no-note"))?;
        let note = cal
            .journals
            .into_iter()
            .next()
            .with_context(|| t!("manage-imip-no-note"))?;
        Ok((cal.method, note))
    }

    /// Mail about note `uid`, kept here as `source`, may change it: from
    /// the organizer it names, vouched for. A note of your own (no
    /// organizer) isn't changed by mail.
    fn require_note_organizer(&self, a: &Account, m: &Mail, source: &str) -> Result<()> {
        let Some(organizer) = imip::organizer_in(source) else {
            bail!(t!("manage-calendar-this-update-would-replace-your-own"));
        };
        ensure!(
            organizer.eq_ignore_ascii_case(&m.from),
            t!(
                "manage-calendar-this-update-is-from-not-the",
                from = m.from,
                email = organizer
            )
        );
        self.require_vouched(a, m)
    }

    /// Adds the journal entry in `m` to the notebook new notes go to. One
    /// already there is replaced only by mail from its organizer, vouched
    /// for.
    pub fn add_note_from_mail(&self, a: &Account, m: &Mail) -> Result<()> {
        let (method, mut note) = self.mailed_note(a, m)?;
        ensure!(method != "CANCEL", t!("manage-imip-note-cancelled"));
        let notebook = self.default_notebook();
        if let Some(kept) = self.user_note(&notebook, &note.uid) {
            self.require_note_organizer(a, m, &kept.journal.source)?;
            // The note here goes on from its own version.
            note.sequence = note.sequence.max(kept.journal.sequence);
        }
        // `put_note_entry` times it as added now.
        note.modified = 0;
        self.put_note_entry(&notebook, note).map(drop)
    }

    /// Takes the journal entry a cancellation in `m` names out of the
    /// notebook it's in: only on its organizer's word, vouched for.
    pub fn remove_cancelled_note(&self, a: &Account, m: &Mail) -> Result<()> {
        let (method, note) = self.mailed_note(a, m)?;
        ensure!(method == "CANCEL", t!("manage-imip-no-note"));
        let kept = self
            .user_notes(None)
            .into_iter()
            .find(|n| n.uid() == note.uid)
            .with_context(|| t!("manage-imip-note-not-kept"))?;
        self.require_note_organizer(a, m, &kept.journal.source)?;
        self.delete_user_note(&kept.notebook, &note.uid)
    }

    /// Answers a free/busy request in `m` (RFC 5546 §3.3.2): when the
    /// calendars kept here make you busy over the span it asks about (at
    /// most `imip::MOST_FREE_BUSY_DAYS`, from now), sent to who asked,
    /// from the address it asked. Nothing about the events is told.
    /// Returns the span answered.
    pub fn answer_free_busy(&self, a: &Account, m: &Mail) -> Result<(i64, i64)> {
        let cal = self
            .invitation(a, m)?
            .with_context(|| t!("manage-imip-no-free-busy"))?;
        ensure!(cal.method == "REQUEST", t!("manage-imip-no-free-busy"));
        let request = cal
            .free_busy
            .into_iter()
            .next()
            .with_context(|| t!("manage-imip-no-free-busy"))?;
        let organizer = request
            .organizer
            .clone()
            .filter(|o| o.email.contains('@'))
            .with_context(|| t!("manage-calendar-this-invitation-doesnt-say-who-to"))?;
        // Only to who sent it, as it claims, and vouched for: anyone could
        // otherwise have your schedule sent to an address of their choice.
        ensure!(
            organizer.email.eq_ignore_ascii_case(&m.from),
            t!(
                "manage-imip-free-busy-not-from-asker",
                from = m.from,
                email = organizer.email
            )
        );
        self.require_vouched(a, m)?;
        let (me, my_name) = invited_as(a, &request.attendees);
        let (from, to) = request.answer_span(chrono::Utc::now().timestamp());
        let busy = self.busy_between(from, to);
        let reply = imip::free_busy_reply(&request, &me, &my_name, from, to, &busy)?;
        let who = if my_name.is_empty() {
            me.clone()
        } else {
            my_name.clone()
        };
        let (subject, text) = crate::i18n::in_outgoing(|| {
            (
                t!("outgoing-free-busy-subject", who = who.clone()),
                t!("outgoing-free-busy-answer", who = who.clone()) + "\r\n",
            )
        });
        let raw = super::calendar::imip(
            &me,
            &my_name,
            std::slice::from_ref(&organizer.email),
            &subject,
            &text,
            "REPLY",
            &reply,
            &m.message_id,
        );
        let raw = self
            .protect_raw_for_rules(a, &me, std::slice::from_ref(&organizer.email), &raw)?
            .into_owned();
        self.send_raw(a, &me, &organizer.email, &raw)?;
        Ok((from, to))
    }
}

/// `who`'s answer `status` on task `e`: their ATTENDEE's PARTSTAT, in its
/// source too.
fn with_partstat(e: &mut Event, who: &str, status: PartStat) {
    if let Some(source) = ical::set_partstat_in_source(&e.source, who, status) {
        e.source = source;
    }
    for at in e
        .attendees
        .iter_mut()
        .filter(|at| at.email.eq_ignore_ascii_case(who))
    {
        at.status = Some(status);
    }
}

/// Your answer `status` on task `e` as `me` (`with_partstat`); a failed
/// one fails your copy (RFC 10051 §11.2).
fn with_own_answer(e: &mut Event, me: &str, status: PartStat) {
    with_partstat(e, me, status);
    if status == PartStat::Failed {
        e.status = "FAILED".to_owned();
    }
}

/// Which of `a`'s addresses (and the name it goes by) is among
/// `attendees`, else the account's own.
fn invited_as(a: &Account, attendees: &[ical::Attendee]) -> (String, String) {
    let mut mine: Vec<(String, String)> = vec![(a.email.clone(), a.name.clone())];
    mine.extend(
        a.identities
            .iter()
            .map(|i| (i.email.trim().to_owned(), i.name.clone())),
    );
    mine.iter()
        .find(|(e, _)| attendees.iter().any(|at| at.email.eq_ignore_ascii_case(e)))
        .cloned()
        .unwrap_or_else(|| mine[0].clone())
}

#[cfg(test)]
#[path = "imip_items_tests.rs"]
mod imip_items_tests;
