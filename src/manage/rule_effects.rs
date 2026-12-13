//! What rules do beyond the server's marks and moves (`organize::Plan`'s
//! effects): forwarding, redirecting, automatic replies, copies into a
//! folder, deleting for good, sounds and commands; and the rules applied
//! after sending.
//!
//! Each effect is done once per message and rule action, however often the
//! rules run over it (new mail seen by the window and the background
//! monitor, Apply Rules Now): claimed in the store first
//! (`Store::claim_rule_effect`), and given back if it couldn't be done.
//! Mail rules send is held to `MAX_SENT_PER_HOUR` per account, never
//! answers or resends what the account itself sent automatically (so two
//! rules, or two mailboxes forwarding to each other, can't loop), and an
//! automatic reply goes to a sender once a week at most (RFC 3834).
//!
//! The order for each check: marks; copies; mail sent and commands (from
//! the message where it is); extensions, and what their answers do (marks,
//! labels, notes); moves; deleting for good; sounds.
//!
//! After sending, the rules see the message as sent: forwarding,
//! redirecting, commands and sounds happen at once; what they do to the
//! copy in Sent waits until that copy is listed here (`apply_pending_sent`,
//! after each sync).
use crate::manage::{
    backend::{Backend, Change},
    composing::{self, ComposeOptions},
    model::{Account, Draft, Folder, Mail},
    organize::{self, Facts, Organizing, RuleAction, header_in, mail_key},
    plugins,
};
use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub mod commands;
pub mod extensions;

/// The most mail rules send on their own from one account in an hour.
pub const MAX_SENT_PER_HOUR: u64 = 100;
/// How long before a sender is sent the same automatic reply again.
pub const REPLY_AGAIN_AFTER: i64 = 7 * 86_400;
/// How long after-sending work waits for the copy in Sent to be listed.
const PENDING_FOR: i64 = 3 * 86_400;

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// A short, fixed-length stand-in for `text` in the store's keys.
fn digest(text: &str) -> String {
    use sha2::Digest as _;
    let hash = sha2::Sha256::digest(text.as_bytes());
    hash[..12].iter().map(|b| format!("{b:02x}")).collect()
}

/// The key an effect is claimed by: its kind, the account, the action
/// (what it is and where it goes) and the message.
fn effect_key(kind: &str, account: &str, action: &RuleAction, message: &str) -> String {
    let action = serde_json::to_string(action).unwrap_or_default();
    format!(
        "{kind}:{}:{}:{}",
        digest(account),
        digest(&action),
        digest(message)
    )
}

/// The keys of mail sent by `account`'s rules start so.
fn sent_prefix(account: &str) -> String {
    format!("send:{}:", digest(account))
}

/// Notes the first error of several steps, each tried.
#[derive(Default)]
struct Failures(Option<anyhow::Error>);
impl Failures {
    fn note(&mut self, result: Result<()>) {
        if let Err(e) = result {
            self.0.get_or_insert(e);
        }
    }
    fn result(self) -> Result<()> {
        self.0.map_or(Ok(()), Err)
    }
}

/// Makes `groups` (the server's changes, `Organizing::grouped_changes`) and
/// carries out `effects` (`Organizing::grouped_effects`) for account `a`,
/// in the order the module describes. `arriving`: new mail, rather than
/// mail already here (Apply Rules Now), which makes no sound. Every step
/// is tried; the first failure is returned.
pub fn carry_out(
    backend: &Backend,
    a: &Account,
    groups: Vec<(Change, Vec<Mail>)>,
    effects: Vec<(Mail, Vec<RuleAction>)>,
    arriving: bool,
) -> Result<()> {
    let effects: Vec<(Mail, Vec<RuleAction>)> = effects
        .into_iter()
        .filter(|(m, _)| m.account == a.id)
        .collect();
    if effects.is_empty() {
        return organize::apply_changes(backend, a, groups);
    }
    let deleting: HashSet<&str> = effects
        .iter()
        .filter(|(_, actions)| actions.contains(&RuleAction::DeleteForever))
        .map(|(m, _)| m.id.as_str())
        .collect();
    // Mail deleted for good isn't marked or moved first.
    let without_deleted = |groups: Vec<(Change, Vec<Mail>)>| -> Vec<(Change, Vec<Mail>)> {
        groups
            .into_iter()
            .filter_map(|(change, mails)| {
                let mails: Vec<Mail> = mails
                    .into_iter()
                    .filter(|m| !deleting.contains(m.id.as_str()))
                    .collect();
                (!mails.is_empty()).then_some((change, mails))
            })
            .collect()
    };
    let (moves, marks): (Vec<_>, Vec<_>) = groups.into_iter().partition(|(c, _)| c.moves());
    let mut failures = Failures::default();
    failures.note(organize::apply_changes(backend, a, without_deleted(marks)));
    failures.note(copy(backend, a, &effects));
    for (m, actions) in &effects {
        for action in actions {
            match action {
                RuleAction::Forward(_) | RuleAction::Redirect(_) | RuleAction::AutoReply(_) => {
                    failures.note(send(backend, a, m, action))
                }
                RuleAction::RunCommand(command) => {
                    failures.note(command_for(backend, a, m, action, command))
                }
                _ => {}
            }
        }
    }
    failures.note(extensions_for(backend, a, &effects));
    failures.note(plugins_for(backend, a, &effects));
    failures.note(organize::apply_changes(backend, a, without_deleted(moves)));
    let doomed: Vec<Mail> = effects
        .iter()
        .filter(|(m, _)| deleting.contains(m.id.as_str()))
        .map(|(m, _)| m.clone())
        .collect();
    failures.note(backend.delete_by_rule(a, &doomed));
    if arriving {
        // One sound for a check, however many messages asked for it.
        let sound = effects
            .iter()
            .flat_map(|(_, actions)| actions)
            .find_map(|a| match a {
                RuleAction::PlaySound(s) => Some(s),
                _ => None,
            });
        if let Some(sound) = sound {
            crate::manage::sounds::play(sound, false);
        }
    }
    failures.result()
}

/// The copies `effects` ask for, one request per folder; each message's
/// copy into a folder made once.
fn copy(backend: &Backend, a: &Account, effects: &[(Mail, Vec<RuleAction>)]) -> Result<()> {
    let store = &backend.store;
    let mut folders: Vec<(String, Vec<Mail>, Vec<String>)> = Vec::new();
    for (m, actions) in effects {
        for action in actions {
            let RuleAction::CopyTo(name) = action else {
                continue;
            };
            let key = effect_key("copy", &a.id, action, &mail_key(m));
            if !store.claim_rule_effect(&key, now(), None)? {
                continue;
            }
            match folders.iter_mut().find(|(n, ..)| n == name) {
                Some((_, mails, keys)) => {
                    mails.push(m.clone());
                    keys.push(key);
                }
                None => folders.push((name.clone(), vec![m.clone()], vec![key])),
            }
        }
    }
    let mut failures = Failures::default();
    for (name, mails, keys) in folders {
        let copied = backend.copy_to_folder(a, &mails, &name);
        if copied.is_err() {
            for key in &keys {
                let _ = store.release_rule_effect(key);
            }
        }
        failures.note(copied);
    }
    failures.result()
}

/// Whether `m` is mail the account itself sent automatically (its own
/// address in From, and Auto-Submitted other than `no`): never sent on
/// or answered by a rule, so rules can't loop.
fn automatic_from_us(backend: &Backend, a: &Account, m: &Mail) -> bool {
    let own = crate::manage::backend::own_addresses(a);
    let from_us = crate::manage::categories::addresses_in(&m.from).any(|f| own.contains(&f));
    if !from_us {
        return false;
    }
    let head = match backend.store.raw_head(&m.id, 64 * 1024) {
        Ok(Some(head)) => Some(head),
        _ => backend
            .read(a, m)
            .ok()
            .and_then(|_| backend.store.raw_head(&m.id, 64 * 1024).ok().flatten()),
    };
    match head {
        Some(head) => automatic(&head),
        // Can't tell: from the account itself, it isn't sent on.
        None => true,
    }
}

/// Whether a message's headers say it was sent automatically (RFC 3834
/// §5: Auto-Submitted, other than `no`).
fn automatic(head: &[u8]) -> bool {
    header_in(head, "auto-submitted").is_some_and(|v| {
        let v = v
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        !v.is_empty() && v != "no"
    })
}

/// Sends what `action` (a forward, redirect or automatic reply) sends for
/// `m`, unless it was sent before or the hour's allowance is used up.
fn send(backend: &Backend, a: &Account, m: &Mail, action: &RuleAction) -> Result<()> {
    let store = &backend.store;
    let at = now();
    let key = effect_key("send", &a.id, action, &mail_key(m));
    if !store.claim_rule_effect(&key, at, None)? {
        return Ok(());
    }
    let sent = (|| -> Result<bool> {
        // The claim just made counts itself.
        let recent = store.rule_effects_since(&sent_prefix(&a.id), at - 3600)?;
        ensure!(
            recent <= MAX_SENT_PER_HOUR,
            t!(
                "rule-effects-too-much-sent",
                count = MAX_SENT_PER_HOUR,
                email = a.email.clone()
            )
        );
        if m.folder == Folder::Junk || automatic_from_us(backend, a, m) {
            return Ok(false);
        }
        match action {
            RuleAction::Forward(to) => {
                let to = organize::rule_recipients(to).map_err(|e| anyhow!(e))?;
                backend.forward_by_rule(a, m, &to)?;
                Ok(true)
            }
            RuleAction::Redirect(to) => {
                let to = organize::rule_recipients(to).map_err(|e| anyhow!(e))?;
                backend.redirect_by_rule(a, m, &to)
            }
            RuleAction::AutoReply(name) => auto_reply(backend, a, m, name, at),
            _ => Ok(false),
        }
    })();
    match sent {
        Ok(true) => Ok(()),
        // Nothing sent: it doesn't count against the allowance.
        Ok(false) => store.release_rule_effect(&key),
        Err(e) => {
            let _ = store.release_rule_effect(&key);
            Err(e)
        }
    }
}

/// The template called `name` in Settings → Composing (its exact name,
/// else regardless of case).
fn template(backend: &Backend, name: &str) -> Result<composing::Template> {
    let options: ComposeOptions = backend
        .store
        .preference(composing::PREFERENCE)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let name = name.trim();
    options
        .templates
        .iter()
        .find(|t| t.name.trim() == name)
        .or_else(|| {
            options
                .templates
                .iter()
                .find(|t| t.name.trim().eq_ignore_ascii_case(name))
        })
        .cloned()
        .with_context(|| t!("rule-effects-template-gone", name = name))
}

/// Answers `m` with template `name`, where it may be answered at all and
/// its sender wasn't sent this reply in the last week. True when sent.
fn auto_reply(backend: &Backend, a: &Account, m: &Mail, name: &str, at: i64) -> Result<bool> {
    let template = template(backend, name)?;
    let Some(address) = backend.auto_reply_address(a, m)? else {
        return Ok(false);
    };
    let key = format!(
        "reply:{}:{}:{}",
        digest(&a.id),
        digest(name.trim()),
        digest(&address.to_lowercase())
    );
    let store = &backend.store;
    if !store.claim_rule_effect(&key, at, Some(REPLY_AGAIN_AFTER))? {
        return Ok(false);
    }
    if let Err(e) = backend.send_auto_reply(a, m, &address, &template) {
        let _ = store.release_rule_effect(&key);
        return Err(e);
    }
    Ok(true)
}

/// Starts `command` for `m` (once), with its source on the command's input
/// where it can be had.
fn command_for(
    backend: &Backend,
    a: &Account,
    m: &Mail,
    action: &RuleAction,
    command: &str,
) -> Result<()> {
    ensure!(
        commands::AVAILABLE,
        t!("manage-organize-commands-arent-run-here")
    );
    let store = &backend.store;
    ensure!(
        commands::approved(store, command),
        t!("rule-effects-command-not-allowed", command = command.trim())
    );
    let key = effect_key("cmd", &a.id, action, &mail_key(m));
    if !store.claim_rule_effect(&key, now(), None)? {
        return Ok(());
    }
    let input = (m.size as usize <= commands::MAX_INPUT)
        .then(|| backend.original(a, m).ok())
        .flatten()
        .filter(|raw| raw.len() <= commands::MAX_INPUT);
    let started = commands::Job::new(command, commands::environment(a, m, "incoming"), input)
        .and_then(commands::start);
    if started.is_err() {
        let _ = store.release_rule_effect(&key);
    }
    started
}

/// The extension `id` installed and allowed on this computer, as its
/// manifest says now.
fn allowed_extension(backend: &Backend, id: &str) -> Result<extensions::Extension> {
    ensure!(
        extensions::AVAILABLE,
        t!("manage-organize-commands-arent-run-here")
    );
    let e = extensions::find(&extensions::dir_for(&backend.store), id)?;
    ensure!(
        extensions::approved(&backend.store, &e),
        t!("rule-effects-extension-not-allowed", name = e.name.clone())
    );
    Ok(e)
}

/// Runs the extensions `effects` ask for (each once per message and
/// action), several at a time, and does what each answer may do. A run
/// that couldn't start is given back, to be tried with the next check;
/// one that ran keeps its claim even when it failed, so an extension that
/// did its work but then failed (an issue filed, then an error) isn't
/// started again for the same message.
fn extensions_for(
    backend: &Backend,
    a: &Account,
    effects: &[(Mail, Vec<RuleAction>)],
) -> Result<()> {
    let store = &backend.store;
    let mut failures = Failures::default();
    let mut runs: Vec<extensions::Run<'_>> = Vec::new();
    for (m, actions) in effects {
        for action in actions {
            let RuleAction::RunExtension(id) = action else {
                continue;
            };
            let e = match allowed_extension(backend, id) {
                Ok(e) => e,
                Err(e) => {
                    failures.note(Err(e));
                    continue;
                }
            };
            let key = effect_key("ext", &a.id, action, &mail_key(m));
            match store.claim_rule_effect(&key, now(), None) {
                Ok(true) => runs.push(extensions::Run {
                    mail: m,
                    extension: e,
                    rule: None,
                    key,
                }),
                Ok(false) => {}
                Err(e) => failures.note(Err(e)),
            }
        }
    }
    if runs.is_empty() {
        return failures.result();
    }
    let answers = extensions::invoke_all(backend, a, &runs, extensions::Trigger::Rule);
    for (run, answer) in runs.iter().zip(answers) {
        match answer {
            Ok(reply) => failures.note(extensions::apply(backend, a, run.mail, &reply)),
            Err(e) => {
                if e.downcast_ref::<extensions::NotStarted>().is_some() {
                    let _ = store.release_rule_effect(&run.key);
                }
                failures.note(Err(e));
            }
        }
    }
    failures.result()
}

/// Has the plugins `effects` name do their rule actions (each once per
/// message and action), and does what each answer may do. A plugin not
/// installed or allowed here is left for a later check, unclaimed; one
/// that ran keeps its claim even when it failed, as an extension does.
fn plugins_for(backend: &Backend, a: &Account, effects: &[(Mail, Vec<RuleAction>)]) -> Result<()> {
    let store = &backend.store;
    let mut failures = Failures::default();
    for (m, actions) in effects {
        for action in actions {
            let RuleAction::RunPlugin(run) = action else {
                continue;
            };
            if let Err(e) = plugins::ready(store, &run.plugin) {
                failures.note(Err(e));
                continue;
            }
            let key = effect_key("plg", &a.id, action, &mail_key(m));
            match store.claim_rule_effect(&key, now(), None) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(e) => {
                    failures.note(Err(e));
                    continue;
                }
            }
            let event = plugins::Event::Rule {
                account: a.clone(),
                mail: m.clone(),
                action: run.action.clone(),
                sent: false,
                text: None,
            };
            failures.note(
                plugins::run(backend, &run.plugin, event)
                    .and_then(|answer| plugins::apply(backend, a, m, &answer.actions)),
            );
        }
    }
    failures.result()
}

/// What after-sending rules do to the copy in Sent, kept until it is
/// listed here.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SentWork {
    /// Marks, labels and the move, moves last.
    pub changes: Vec<Change>,
    /// Folders it is copied into.
    pub copies: Vec<String>,
    /// It is deleted for good (rather than moved).
    pub delete: bool,
    /// Notes extensions' answers add to it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}
impl SentWork {
    fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.copies.is_empty() && !self.delete && self.notes.is_empty()
    }
    /// Does it to `m`, the copy in Sent: marks, copies, then the move or
    /// deletion. Every step is tried; the first failure is returned.
    fn apply(&self, backend: &Backend, a: &Account, m: &Mail) -> Result<()> {
        let one = std::slice::from_ref(m);
        let mut failures = Failures::default();
        for change in self.changes.iter().filter(|c| !c.moves()) {
            failures.note(backend.change_many(a, one, change.clone()));
        }
        for name in &self.copies {
            failures.note(backend.copy_to_folder(a, one, name));
        }
        if !self.delete {
            failures.note(extensions::add_notes(backend, a, m, &self.notes));
        }
        if self.delete {
            failures.note(backend.delete_by_rule(a, one));
        } else if let Some(change) = self.changes.iter().find(|c| c.moves()) {
            failures.note(backend.change_many(a, one, change.clone()));
        }
        failures.result()
    }
}

/// Applies the after-sending rules to `d`, just sent from `a` as `raw` (its
/// source as sent): returns notes for what couldn't be done, as sending
/// is done whatever they say. Mail rules send themselves is left alone.
pub fn after_sending(backend: &Backend, a: &Account, d: &Draft, raw: &[u8]) -> Vec<String> {
    if !d.auto_submitted.is_empty() {
        return Vec::new();
    }
    let org = Organizing::load(&backend.store);
    if !org.applies_after_sending() {
        return Vec::new();
    }
    let id = format!("{}:outgoing:{}", a.id, d.id);
    let Ok(mut sent) = crate::sync::mime::parse_message(raw, a, &id, Folder::Sent, "", 0) else {
        return Vec::new();
    };
    sent.unread = false;
    let lookup = |_: &Mail, name: &str| header_in(raw, name);
    let facts = Facts {
        category: None,
        header: Some(&lookup),
    };
    let plan = org.sent_plan(&sent, &facts);
    if plan.changes.is_empty() && plan.effects.is_empty() {
        return Vec::new();
    }
    let message_id = header_in(raw, "message-id")
        .map(|v| v.trim().to_owned())
        .unwrap_or_default();
    let mut notes = Vec::new();
    let mut note = |result: Result<()>| {
        if let Err(e) = result {
            notes.push(t!(
                "rule-effects-after-sending-failed",
                error = format!("{e:#}")
            ));
        }
    };
    let message = if message_id.is_empty() {
        id.clone()
    } else {
        message_id.clone()
    };
    // What extensions' answers do to the copy in Sent.
    let mut answered_changes: Vec<Change> = Vec::new();
    let mut answered_notes: Vec<String> = Vec::new();
    for action in &plan.effects {
        match action {
            RuleAction::Forward(to) | RuleAction::Redirect(to) => {
                note(send_sent(backend, a, d, &sent, raw, action, to, &message))
            }
            RuleAction::RunCommand(command) => note((|| {
                ensure!(
                    commands::AVAILABLE,
                    t!("manage-organize-commands-arent-run-here")
                );
                ensure!(
                    commands::approved(&backend.store, command),
                    t!("rule-effects-command-not-allowed", command = command.trim())
                );
                let input = (raw.len() <= commands::MAX_INPUT).then(|| raw.to_vec());
                commands::start(commands::Job::new(
                    command,
                    commands::environment(a, &sent, "sent"),
                    input,
                )?)
            })()),
            RuleAction::RunExtension(ext) => note((|| {
                let e = allowed_extension(backend, ext)?;
                let key = effect_key("ext", &a.id, action, &message);
                if !backend.store.claim_rule_effect(&key, now(), None)? {
                    return Ok(());
                }
                let reply = extensions::invoke(
                    backend,
                    &e,
                    a,
                    &sent,
                    extensions::Trigger::Rule,
                    "sent",
                    None,
                    Some(raw),
                )?;
                if let Some(log) = &reply.log {
                    eprintln!("Picacho: an extension: {log}");
                }
                answered_changes.extend(reply.changes());
                answered_notes.extend(reply.notes());
                Ok(())
            })()),
            RuleAction::RunPlugin(run) => note((|| {
                plugins::ready(&backend.store, &run.plugin)?;
                let key = effect_key("plg", &a.id, action, &message);
                if !backend.store.claim_rule_effect(&key, now(), None)? {
                    return Ok(());
                }
                let text = crate::sync::mime::parse_message(raw, a, &sent.id, sent.folder, "", 0)
                    .ok()
                    .and_then(|p| p.body.into_option());
                let answer = plugins::run(
                    backend,
                    &run.plugin,
                    plugins::Event::Rule {
                        account: a.clone(),
                        mail: sent.clone(),
                        action: run.action.clone(),
                        sent: true,
                        text,
                    },
                )?;
                answered_changes.extend(answer.actions.iter().filter_map(|x| x.change()));
                answered_notes.extend(answer.actions.iter().filter_map(|x| match x {
                    extensions::ReplyAction::Note { text } => Some(text.clone()),
                    _ => None,
                }));
                Ok(())
            })()),
            RuleAction::PlaySound(sound) => crate::manage::sounds::play(sound, false),
            _ => {}
        }
    }
    let mut changes = plan.changes;
    // Marks and labels answered, before the rule's move.
    for change in answered_changes {
        if !changes.contains(&change) {
            let at = changes
                .iter()
                .position(Change::moves)
                .unwrap_or(changes.len());
            changes.insert(at, change);
        }
    }
    let work = SentWork {
        changes,
        notes: answered_notes,
        copies: plan
            .effects
            .iter()
            .filter_map(|e| match e {
                RuleAction::CopyTo(name) => Some(name.clone()),
                _ => None,
            })
            .collect(),
        delete: plan.effects.contains(&RuleAction::DeleteForever),
    };
    if !work.is_empty() && !message_id.is_empty() {
        let kept = serde_json::to_string(&work)
            .map_err(anyhow::Error::from)
            .and_then(|json| {
                backend
                    .store
                    .add_pending_sent(&a.id, &message_id, &json, now())
            });
        note(kept);
        // Filed here already (APPENDUID, POP3): done now. Otherwise the
        // next look at Sent lists it, and its sync does it.
        apply_pending_sent(backend, a);
        if backend
            .store
            .is_pending_sent(&a.id, &message_id)
            .unwrap_or(false)
        {
            let _ = backend.sync(a, Folder::Sent, 25);
        }
    }
    notes
}

/// A forward or redirect of mail just sent (`sent`, `raw`), once.
#[allow(clippy::too_many_arguments)]
fn send_sent(
    backend: &Backend,
    a: &Account,
    d: &Draft,
    sent: &Mail,
    raw: &[u8],
    action: &RuleAction,
    to: &str,
    message: &str,
) -> Result<()> {
    let store = &backend.store;
    let at = now();
    let key = effect_key("send", &a.id, action, message);
    if !store.claim_rule_effect(&key, at, None)? {
        return Ok(());
    }
    let done = (|| -> Result<()> {
        let recent = store.rule_effects_since(&sent_prefix(&a.id), at - 3600)?;
        ensure!(
            recent <= MAX_SENT_PER_HOUR,
            t!(
                "rule-effects-too-much-sent",
                count = MAX_SENT_PER_HOUR,
                email = a.email.clone()
            )
        );
        let to = organize::rule_recipients(to).map_err(|e| anyhow!(e))?;
        match action {
            // Encrypted, it went only to whom it was encrypted for: never
            // sent on readable.
            RuleAction::Forward(_) => {
                ensure!(!d.encrypt, t!("rule-effects-encrypted-not-forwarded"));
                backend.forward_source_by_rule(a, sent, raw, &to)
            }
            // Unchanged: still encrypted, if it was.
            _ => backend
                .redirect_source(a, raw, &sent.subject, &to)
                .map(drop),
        }
    })();
    if done.is_err() {
        let _ = store.release_rule_effect(&key);
    }
    done
}

/// Does the after-sending work waiting for `a`'s sent copies that are
/// listed here now; forgets work whose copy didn't appear within
/// `PENDING_FOR`. Called after every sync, so costs one lookup when
/// nothing waits. Failures are logged: no one is waiting on them.
pub fn apply_pending_sent(backend: &Backend, a: &Account) {
    let store = &backend.store;
    if !store.has_pending_sent(&a.id).unwrap_or(false) {
        return;
    }
    let Ok(waiting) = store.pending_sent(&a.id, 50) else {
        return;
    };
    let at = now();
    for p in waiting {
        let copy = store
            .copies_of(&a.id, &p.message_id)
            .ok()
            .and_then(|copies| copies.into_iter().find(|m| m.folder == Folder::Sent));
        match copy {
            Some(m) => {
                // Another sync may be doing it already.
                if !store
                    .take_pending_sent(&a.id, &p.message_id)
                    .unwrap_or(false)
                {
                    continue;
                }
                let Ok(work) = serde_json::from_str::<SentWork>(&p.data) else {
                    continue;
                };
                if let Err(e) = work.apply(backend, a, &m) {
                    eprintln!(
                        "Picacho: an after-sending rule couldn't be applied in {}: {e:#}",
                        a.email
                    );
                }
            }
            None if at - p.created > PENDING_FOR => {
                let _ = store.take_pending_sent(&a.id, &p.message_id);
            }
            None => {
                let _ = store.bump_pending_sent(&a.id, &p.message_id);
            }
        }
    }
}

/// `raw` with the Resent- fields in front (RFC 5322 §3.6.6): resent by
/// `from` to `to` at `date` (RFC 5322 date) as `message_id`. Each address
/// is checked, so nothing can add fields of its own.
pub fn resent(
    raw: &[u8],
    from: &str,
    to: &[String],
    date: &str,
    message_id: &str,
) -> Result<Vec<u8>> {
    let plain = |s: &str| {
        !s.is_empty()
            && s.contains('@')
            && !s
                .chars()
                .any(|c| c.is_control() || c.is_whitespace() || "<>,;\"()".contains(c))
    };
    ensure!(
        plain(from.trim()),
        t!("sync-smtp-isnt-a-valid-address-2", address = from)
    );
    ensure!(!to.is_empty(), t!("sync-smtp-add-at-least-one-recipient"));
    for t in to {
        ensure!(
            plain(t.trim()),
            t!("sync-smtp-isnt-a-valid-address-2", address = t.as_str())
        );
    }
    ensure!(
        !date.contains(['\r', '\n']) && !message_id.contains(['\r', '\n']),
        "a header can't hold a line break"
    );
    let to: Vec<String> = to.iter().map(|t| format!("<{}>", t.trim())).collect();
    let mut out = format!(
        "Resent-From: <{}>\r\nResent-Date: {date}\r\nResent-To: {}\r\nResent-Message-ID: {message_id}\r\n",
        from.trim(),
        to.join(", "),
    )
    .into_bytes();
    out.extend_from_slice(raw);
    Ok(out)
}

/// Whether one of `own` (lowercase) resent the message before (a Resent-From
/// of theirs): it came back, and isn't resent again.
pub fn resent_by(raw: &[u8], own: &[String]) -> bool {
    let Ok((headers, _)) = mailparse::parse_headers(raw) else {
        return false;
    };
    use mailparse::MailHeaderMap as _;
    headers
        .get_all_values("Resent-From")
        .iter()
        .any(|v| crate::manage::categories::addresses_in(v).any(|a| own.contains(&a)))
}

/// Where an automatic reply to `m` goes (RFC 3834 §4: its Return-Path,
/// else its sender), given its headers (`head`) and the account's own
/// addresses (`own`, lowercase); `None` where it mustn't have one: mail
/// sent automatically (Auto-Submitted, Precedence bulk/junk/list, Exchange's
/// X-Auto-Response-Suppress), mailing lists, a null Return-Path (bounces),
/// the account's own mail, and addresses that take no answers (noreply,
/// MAILER-DAEMON, owner-…, …-request: RFC 5230 §4.6).
pub fn reply_address(head: &[u8], m: &Mail, own: &[String]) -> Option<String> {
    let header = |name: &str| header_in(head, name);
    if automatic(head) {
        return None;
    }
    if header("precedence").is_some_and(|p| {
        matches!(
            p.trim().to_ascii_lowercase().as_str(),
            "bulk" | "junk" | "list"
        )
    }) {
        return None;
    }
    if header("x-auto-response-suppress").is_some_and(|v| {
        v.split(',').any(|p| {
            matches!(
                p.trim().to_ascii_lowercase().as_str(),
                "all" | "oof" | "autoreply"
            )
        })
    }) {
        return None;
    }
    if !m.list_id().is_empty()
        || !m.list_unsubscribe.is_empty()
        || ["list-id", "list-unsubscribe", "list-post", "list-help"]
            .iter()
            .any(|h| header(h).is_some())
    {
        return None;
    }
    let address = match header("return-path") {
        Some(path) => {
            let path = path.trim();
            if path.is_empty() || path == "<>" {
                return None;
            }
            crate::manage::categories::addresses_in(path).next()?
        }
        None => crate::manage::categories::addresses_in(&m.from)
            .next()
            .or_else(|| {
                header("from").and_then(|f| crate::manage::categories::addresses_in(&f).next())
            })?,
    };
    if address.len() > 254
        || address
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || "<>,;\"()".contains(c))
        || own.contains(&address)
    {
        return None;
    }
    let local = address.rsplit_once('@')?.0.to_ascii_lowercase();
    let squeezed: String = local
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if squeezed.contains("noreply")
        || squeezed.contains("donotreply")
        || squeezed.starts_with("mailerdaemon")
        || squeezed.starts_with("postmaster")
        || squeezed.starts_with("bounce")
        || local.starts_with("owner-")
        || local.ends_with("-request")
    {
        return None;
    }
    Some(address)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail(from: &str) -> Mail {
        Mail {
            id: "1".into(),
            account: "a".into(),
            from: from.into(),
            subject: "Hello".into(),
            ..Mail::default()
        }
    }

    #[test]
    fn automatic_replies_go_only_where_they_may() {
        let own = vec!["me@example.com".to_owned()];
        let m = mail("Ann <ann@example.net>");
        let plain = b"From: Ann <ann@example.net>\r\nSubject: Hello\r\n\r\n";
        assert_eq!(
            reply_address(plain, &m, &own).as_deref(),
            Some("ann@example.net")
        );
        // The Return-Path, where there is one (RFC 3834 §4).
        let routed =
            b"Return-Path: <bounces+ann@example.net>\r\nFrom: Ann <ann@example.net>\r\n\r\n";
        assert_eq!(reply_address(routed, &m, &own), None, "bounce addresses");
        let routed = b"Return-Path: <ann.mail@example.net>\r\nFrom: Ann <ann@example.net>\r\n\r\n";
        assert_eq!(
            reply_address(routed, &m, &own).as_deref(),
            Some("ann.mail@example.net")
        );
        for head in [
            &b"Return-Path: <>\r\n\r\n"[..],
            b"Auto-Submitted: auto-replied\r\n\r\n",
            b"Auto-Submitted: auto-generated; owner-email=\"x@y.z\"\r\n\r\n",
            b"Precedence: bulk\r\n\r\n",
            b"Precedence: list\r\n\r\n",
            b"X-Auto-Response-Suppress: DR, AutoReply\r\n\r\n",
            b"List-Id: <news.example.net>\r\n\r\n",
            b"List-Unsubscribe: <mailto:u@example.net>\r\n\r\n",
        ] {
            assert_eq!(
                reply_address(head, &m, &own),
                None,
                "{:?}",
                String::from_utf8_lossy(head)
            );
        }
        // Auto-Submitted: no is a person's mail.
        assert!(reply_address(b"Auto-Submitted: no\r\n\r\n", &m, &own).is_some());
        for from in [
            "me@example.com",
            "noreply@shop.example",
            "no-reply@shop.example",
            "do_not_reply@shop.example",
            "MAILER-DAEMON@mx.example",
            "owner-list@lists.example",
            "list-request@lists.example",
        ] {
            assert_eq!(reply_address(b"\r\n", &mail(from), &own), None, "{from}");
        }
    }

    #[test]
    fn redirects_add_resent_fields_and_refuse_injection() -> Result<()> {
        let raw = b"From: a@example.net\r\nSubject: s\r\n\r\nbody\r\n";
        let out = resent(
            raw,
            "me@example.com",
            &["x@example.org".into(), "y@example.org".into()],
            "Sun, 29 Nov 2026 10:00:00 +0000",
            "<r1@example.com>",
        )?;
        let text = String::from_utf8(out.clone())?;
        assert!(text.starts_with("Resent-From: <me@example.com>\r\nResent-Date: Sun, 29 Nov 2026 10:00:00 +0000\r\nResent-To: <x@example.org>, <y@example.org>\r\nResent-Message-ID: <r1@example.com>\r\nFrom: a@example.net\r\n"));
        assert!(
            text.ends_with("\r\n\r\nbody\r\n"),
            "the message itself unchanged"
        );
        assert!(
            resent_by(&out, &["me@example.com".into()]),
            "a loop is seen"
        );
        assert!(!resent_by(raw, &["me@example.com".into()]));
        for bad in [
            "x@example.org\r\nBcc: z@example.org",
            "x y@example.org",
            "<x@example.org>",
            "",
        ] {
            assert!(
                resent(raw, "me@example.com", &[bad.into()], "d", "<i>").is_err(),
                "{bad:?}"
            );
        }
        assert!(
            resent(
                raw,
                "me@example.com",
                &["x@example.org".into()],
                "d\r\nX: y",
                "<i>"
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn automatic_mail_is_recognized() {
        assert!(automatic(b"Auto-Submitted: auto-generated\r\n\r\n"));
        assert!(automatic(
            b"Auto-Submitted: Auto-Replied (vacation)\r\n\r\n"
        ));
        assert!(!automatic(b"Auto-Submitted: no\r\n\r\n"));
        assert!(!automatic(b"Subject: hi\r\n\r\n"));
    }

    #[test]
    fn effect_keys_tell_actions_accounts_and_messages_apart() {
        let f = RuleAction::Forward("x@example.org".into());
        let g = RuleAction::Forward("y@example.org".into());
        let k = effect_key("send", "a", &f, "<1@x>");
        assert_eq!(k, effect_key("send", "a", &f, "<1@x>"));
        assert_ne!(k, effect_key("send", "a", &g, "<1@x>"));
        assert_ne!(k, effect_key("send", "b", &f, "<1@x>"));
        assert_ne!(k, effect_key("send", "a", &f, "<2@x>"));
        assert!(k.starts_with(&sent_prefix("a")));
        assert!(!k.starts_with(&sent_prefix("b")));
        // Bounded, whatever the Message-ID.
        assert!(effect_key("send", "a", &f, &"x".repeat(10_000)).len() < 100);
    }

    #[test]
    fn sent_work_reads_back() {
        let work = SentWork {
            changes: vec![
                Change::Label("Sent by rule".into(), true),
                Change::MoveTo("Clients".into()),
            ],
            copies: vec!["Archive/2026".into()],
            delete: false,
            notes: vec!["Filed as #42".into()],
        };
        let json = serde_json::to_string(&work).unwrap();
        assert_eq!(serde_json::from_str::<SentWork>(&json).unwrap(), work);
        assert!(!work.is_empty());
        assert!(SentWork::default().is_empty());
        // Kept before extensions' notes were: read as none.
        let earlier: SentWork =
            serde_json::from_str(r#"{"changes":[],"copies":[],"delete":true}"#).unwrap();
        assert!(earlier.notes.is_empty() && earlier.delete);
        assert!(
            !SentWork {
                notes: vec!["x".into()],
                ..SentWork::default()
            }
            .is_empty()
        );
    }
}
