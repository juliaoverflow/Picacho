//! Tasks, notes and free/busy that come by mail (iMIP, RFC 6047; RFC 5546
//! §3.3–§3.5): a task assigned to you, answered and put in the task list;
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
    /// task list with your answer (accepted), or takes it out (declined).
    /// Returns a note where the task list couldn't be changed.
    pub fn answer_task(&self, a: &Account, m: &Mail, status: PartStat) -> Result<Option<String>> {
        let (method, task) = self.mailed_task(a, m)?;
        ensure!(method == "REQUEST", t!("manage-imip-no-task"));
        ensure!(!task.cancelled, t!("manage-imip-task-cancelled"));
        let organizer = task
            .organizer
            .clone()
            .with_context(|| t!("manage-calendar-this-invitation-doesnt-say-who-to"))?;
        let (me, my_name) = invited_as(a, &task.attendees);
        let kept = self.kept_task(&task.uid);
        if let Some(kept) = &kept {
            self.require_organizer(a, m, kept, &task)?;
        }
        let reply = ical::reply(&task, &me, &my_name, status)?;
        let summary = if task.summary.trim().is_empty() {
            crate::i18n::in_outgoing(|| t!("outgoing-task-untitled").to_owned())
        } else {
            task.summary.clone()
        };
        let who = if my_name.is_empty() {
            me.clone()
        } else {
            my_name.clone()
        };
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
                if let Some(source) = ical::set_partstat_in_source(&task.source, &me, status) {
                    mine.source = source;
                }
                for at in mine
                    .attendees
                    .iter_mut()
                    .filter(|at| at.email.eq_ignore_ascii_case(&me))
                {
                    at.status = Some(status);
                }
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
