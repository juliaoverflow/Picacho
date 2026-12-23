//! Tuta's inbox rules, out-of-office reply and inbox processing.
//!
//! Tuta keeps the rules and the out-of-office reply in the mailbox, but its
//! server doesn't run the rules: new mail arrives in the inbox marked
//! "process needed", and the client Tuta's event channel names the leader
//! decides where each goes (the spam classifier, then the first matching
//! rule) and hands it to `processinboxservice` (§11.11). Picacho does that
//! when it is the leader, or when no client was named yet.
//!
//! The spam classifier is the library's small network, trained here from
//! the mailbox's own training data (`training_data`), which
//! `populate_training_data` fills from the last 90 days of filed mail.
use super::{Explained, Session, block_on, system_sender};
use anyhow::Result;
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::mail::rules::InboxRule;
use safe_email_bridge::mail::settings::{OutOfOffice, StoredInboxRule};
use safe_email_bridge::mail::spam::model::SpamModel;
use std::collections::HashSet;
use std::time::Duration;
use web_time::Instant;

/// Training records read per class (spam, not spam).
const TRAINING_PER_CLASS: usize = 1000;
/// Fewer records of either class than this and no model is trained: the
/// server's own decision stands.
const MIN_PER_CLASS: usize = 10;
/// Passes over the training records.
const EPOCHS: usize = 20;
/// How long a trained model is used before it is trained again.
const RETRAIN_AFTER: Duration = Duration::from_secs(24 * 3600);
/// The most inbox rules read or written.
pub const MAX_RULES: usize = 500;

/// A spam model and when it was trained.
pub(crate) struct Trained {
    model: Option<SpamModel>,
    at: Instant,
}

impl Session {
    /// Notes what Tuta's event channel said: whether this client leads.
    pub(super) fn set_leader(&self, leader: bool) {
        *self.leader.lock().unwrap() = Some(leader);
    }
    /// Whether this client processes new mail: it is the leader, or no
    /// client was named yet (the event channel isn't followed).
    pub fn processes_inbox(&self) -> bool {
        self.leader.lock().unwrap().unwrap_or(true)
    }
    /// The account's own mailbox's inbox rules, in the order Tuta runs them.
    pub fn inbox_rules(&self) -> Result<Vec<StoredInboxRule>> {
        let mut rules = block_on(self.ctx.mail().inbox_rules(&self.mailbox.mailbox)).explained()?;
        rules.truncate(MAX_RULES);
        Ok(rules)
    }
    /// Makes `wanted` the mailbox's rules, in order: `kept` (read earlier
    /// by `inbox_rules`) are changed in place one by one, the rest made or
    /// deleted; `untouched` stay as they are, after them.
    pub fn save_inbox_rules(
        &self,
        wanted: &[InboxRule],
        kept: &[StoredInboxRule],
        untouched: &[IdTuple],
    ) -> Result<()> {
        anyhow::ensure!(
            wanted.len() + untouched.len() <= MAX_RULES,
            t!("sync-tuta-too-many-rules", most = MAX_RULES)
        );
        let client = self.ctx.mail();
        let mut order = Vec::with_capacity(wanted.len() + untouched.len());
        for (i, rule) in wanted.iter().enumerate() {
            match kept.get(i) {
                Some(stored) => {
                    if stored.rule.name != rule.name
                        || stored.rule.enabled != rule.enabled
                        || stored.rule.conditions != rule.conditions
                        || stored.rule.actions != rule.actions
                    {
                        block_on(client.update_inbox_rule(stored, rule)).explained()?;
                    }
                    order.push(stored.id.clone());
                }
                None => {
                    let id = block_on(client.create_inbox_rule(&self.mailbox.mailbox, rule))
                        .explained()?;
                    order.push(id);
                }
            }
        }
        for stored in kept.iter().skip(wanted.len()) {
            block_on(client.delete_inbox_rule(&stored.id)).explained()?;
        }
        order.extend(untouched.iter().cloned());
        match block_on(client.set_inbox_rule_order(&self.mailbox.mailbox, &order)) {
            // A mailbox without its properties yet keeps Tuta's own order.
            Err(safe_email_bridge::Error::NotFound(_)) => Ok(()),
            other => other.explained(),
        }
    }
    /// The out-of-office reply, if one was ever set.
    pub fn out_of_office(&self) -> Result<Option<OutOfOffice>> {
        block_on(self.ctx.mail().out_of_office(&self.mailbox.mailbox)).explained()
    }
    pub fn set_out_of_office(&self, reply: &OutOfOffice) -> Result<()> {
        block_on(
            self.ctx
                .mail()
                .set_out_of_office(&self.mailbox.mailbox, reply),
        )
        .explained()
    }
    /// The spam model, trained again when it is older than a day. `None`
    /// where the mailbox has too little training data.
    fn spam_model(&self) -> Option<SpamModel> {
        let mut slot = self.spam.lock().unwrap();
        if let Some(t) = slot.as_ref()
            && t.at.elapsed() < RETRAIN_AFTER
        {
            return t.model.clone();
        }
        let model = block_on(
            self.ctx
                .mail()
                .training_data(&self.mailbox.mailbox, TRAINING_PER_CLASS),
        )
        .ok()
        .and_then(|(records, _)| trained(&records));
        *slot = Some(Trained {
            model: model.clone(),
            at: Instant::now(),
        });
        model
    }
    /// Processes the inboxes of the account's mailboxes (its own and the
    /// shared ones): mail Tuta marked "process needed" is sorted by the
    /// spam classifier and the inbox rules and filed. `contacts` are the
    /// addresses of the person's contacts, lower-cased. Returns how many
    /// mails were processed; none when another client leads.
    pub fn process_inbox(&self, contacts: Option<&HashSet<String>>) -> Result<usize> {
        if !self.processes_inbox() {
            return Ok(0);
        }
        let model = self.spam_model();
        let own: Vec<String> = self.ctx.addresses();
        let operators = [system_sender()];
        let sender = system_sender();
        let client = self.ctx.mail();
        let mut done = 0;
        for (i, mbx) in std::iter::once(&self.mailbox)
            .chain(self.shared.iter())
            .enumerate()
        {
            let rules: Vec<InboxRule> = match block_on(client.inbox_rules(&mbx.mailbox)) {
                Ok(r) => r.into_iter().take(MAX_RULES).map(|r| r.rule).collect(),
                // A shared mailbox's rules may be closed to its members.
                Err(_) if i > 0 => continue,
                Err(e) => return Err(e).explained(),
            };
            let sets: Vec<_> = mbx.sets().into_values().collect();
            let cx = safe_email_bridge::mail::inbox::InboxContext {
                system_sender: Some(&sender),
                own_addresses: &own,
                contacts,
                operator_addresses: &operators,
                // Trained on the person's own mailbox only.
                model: model.as_ref().filter(|_| i == 0),
            };
            match block_on(client.process_inbox_with(&mbx.mailbox, &sets, &rules, &cx)) {
                Ok(processed) => done += processed.len(),
                Err(_) if i > 0 => continue,
                Err(e) => return Err(e).explained(),
            }
        }
        Ok(done)
    }
    /// Gives filed mail of the last 90 days training records where it has
    /// none, for the spam model. Returns how many were made.
    pub fn populate_spam_training(&self) -> Result<usize> {
        let sets: Vec<_> = self.mailbox.sets().into_values().collect();
        let made = block_on(
            self.ctx
                .mail()
                .populate_training_data(&self.mailbox.mailbox, &sets),
        )
        .explained()?;
        if made > 0 {
            // Trained again with them next time.
            *self.spam.lock().unwrap() = None;
        }
        Ok(made)
    }
}

/// A model trained on `records`, where both classes have enough of them.
fn trained(records: &[(Vec<u8>, bool)]) -> Option<SpamModel> {
    let spam = records.iter().filter(|(_, s)| *s).count();
    let ham = records.len() - spam;
    if spam < MIN_PER_CLASS || ham < MIN_PER_CLASS {
        return None;
    }
    // Inputs of another length (a newer server's) aren't trained on.
    let records: Vec<(Vec<u8>, bool)> = records
        .iter()
        .filter(|(x, _)| x.len() == safe_email_bridge::mail::spam::INPUT_LEN)
        .cloned()
        .collect();
    if records.len() < 2 * MIN_PER_CLASS {
        return None;
    }
    let mut model = SpamModel::new(1);
    model.train(&records, EPOCHS, 2);
    Some(model)
}

#[cfg(test)]
mod tests {
    use super::*;
    use safe_email_bridge::mail::spam::INPUT_LEN;

    fn sample(spam: bool, n: usize) -> (Vec<u8>, bool) {
        let mut v = vec![0u8; INPUT_LEN];
        v[if spam { 5 } else { 9 }] = 3 + (n % 4) as u8;
        v[100 + n % 7] = 1;
        (v, spam)
    }

    #[test]
    fn a_model_is_trained_only_with_enough_of_each_class() {
        let few: Vec<_> = (0..12).map(|n| sample(n == 0, n)).collect();
        assert!(trained(&few).is_none(), "one spam record isn't enough");
        let short = vec![(vec![1u8; 3], true); 40];
        assert!(trained(&short).is_none(), "inputs of another length");
        let records: Vec<_> = (0..64).map(|n| sample(n % 2 == 0, n)).collect();
        let model = trained(&records).expect("enough of both");
        assert!(model.is_spam(&sample(true, 101).0));
        assert!(!model.is_spam(&sample(false, 102).0));
    }
}
