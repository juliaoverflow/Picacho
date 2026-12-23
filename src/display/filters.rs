//! Settings → account → Filters & vacation: rules the mail server applies
//! as mail arrives, and an automatic reply while away (ManageSieve), plus
//! what the server says about itself (METADATA). Where the server runs
//! Sieve scripts, Picacho's can be written by hand instead of as rules
//! (Script), for what rules can't say.
use super::*;
use crate::manage::backend::ServerNotes;
use crate::sync::sieve::{
    Act, CalendarOptions, Field, Filters, Match, Notice, Snooze, State, Test,
};
use crate::sync::sieve_lists;

/// One account's filters as shown in Settings.
#[derive(Default)]
pub(super) struct FiltersUi {
    pub(super) loading: bool,
    pub(super) saving: bool,
    pub(super) error: Option<String>,
    /// What the server has, once loaded.
    pub(super) state: Option<State>,
    /// What is being edited, saved with Save.
    pub(super) draft: Filters,
    /// The new rule's field and action.
    pub(super) new_field: Field,
    pub(super) new_act: Act,
    /// How the new rule compares, and whether it applies when it doesn't
    /// match.
    pub(super) new_match: crate::sync::sieve::Match,
    pub(super) new_negate: bool,
    /// Tests and actions added to the new rule so far, and whether any
    /// of its tests is enough (rather than all).
    pub(super) new_tests: Vec<Test>,
    pub(super) new_acts: Vec<Act>,
    pub(super) new_any: bool,
    /// Mail the new rule sends on goes without failure notices.
    pub(super) new_no_failure_notices: bool,
    /// The text fields still show another account's (or nothing): fill
    /// them from `draft` at the next chance.
    pub(super) populate: bool,
    pub(super) changed: bool,
    /// Going back from the script written by hand to rules would lose
    /// this many of its parts (`usize::MAX`: it can't be read as rules at
    /// all): asked first.
    pub(super) confirm_rules: Option<usize>,
    /// The server is checking the script.
    pub(super) checking: bool,
    /// What the last check or save said of the script: no errors, or the
    /// server's warnings.
    pub(super) check_note: Option<String>,
}

/// The text fields of the filters section, shared by account pages (one
/// shows at a time).
pub(super) struct FilterInputs {
    pub(super) value: Entity<InputState>,
    /// A header's name (Header), or an action's text: the address to send
    /// on to, the refusal's reason, the label.
    pub(super) extra: Entity<InputState>,
    pub(super) act_text: Entity<InputState>,
    /// The subject of the mail Notify sends.
    pub(super) notice: Entity<InputState>,
    /// The time of day snoozed mail comes back.
    pub(super) wake: Entity<InputState>,
    pub(super) subject: Entity<InputState>,
    pub(super) body: Entity<TextareaState>,
    /// The formatted version a JMAP server keeps beside the text, as HTML.
    pub(super) html: Entity<TextareaState>,
    pub(super) from: Entity<InputState>,
    pub(super) until: Entity<InputState>,
    /// Picacho's script, written by hand.
    pub(super) script: Entity<TextareaState>,
    /// The account whose values they show.
    pub(super) shows: Option<String>,
}
impl FilterInputs {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            value: input(t!("filters-text-to-look-for"), false, window, cx),
            extra: input(t!("filters-header-name"), false, window, cx),
            act_text: input(t!("filters-address-reason-or-label"), false, window, cx),
            notice: input(t!("filters-notify-subject"), false, window, cx),
            wake: input(t!("filters-snooze-time"), false, window, cx),
            subject: input(t!("filters-out-of-office"), false, window, cx),
            body: textarea(t!("filters-im-away-until-monday-and-will"), window, cx),
            html: textarea(t!("filters-vacation-html-placeholder"), window, cx),
            from: input(t!("filters-2026-12-20-optional"), false, window, cx),
            until: input(t!("filters-2026-12-31-optional"), false, window, cx),
            script: textarea(t!("filters-script-placeholder"), window, cx),
            shows: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum FilterAction {
    Load(String),
    Save(String),
    /// Adds the rule being written.
    Add(String),
    /// Adds the test typed to the rule being written.
    AddTest(String),
    RemoveTest(String, usize),
    /// Adds the action chosen to the rule being written.
    AddAct(String),
    RemoveAct(String, usize),
    /// Any test of the rule being written is enough, or all must match.
    ToggleAny(String),
    Remove(String, usize),
    NewField(String, Field),
    NewAct(String, Act),
    NewMatch(String, crate::sync::sieve::Match),
    ToggleNegate(String),
    ToggleFailureNotices(String),
    ToggleStop(String, usize),
    ToggleVacation(String),
    VacationDays(String, u32),
    /// Runs the script that was active before Picacho's first.
    ToggleInclude(String),
    /// Takes the other app's rules into Picacho's, to edit here.
    AdoptOtherRules(String),
    /// Writes Picacho's script by hand, starting from the Sieve its rules
    /// make.
    EditAsScript(String),
    /// Back to rules, read from the script written by hand.
    EditAsRules(String),
    /// Back to rules though parts of the script are lost.
    ConfirmRules(String),
    /// Keeps the script written by hand.
    CancelRules(String),
    /// Has the server check the script written by hand.
    CheckScript(String),
    /// Starts the script written by hand from the other app's.
    ScriptFromOther(String),
    /// The away reply a JMAP server keeps itself (set by another app):
    /// turns it off, or takes it into Picacho's (turned off once saved).
    ServerReplyOff(String),
    ServerReplyTake(String),
}

impl MailApp {
    /// Loads what a newly shown account page needs from the server: its
    /// filters and the server's notes.
    pub(super) fn load_account_extras(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if self.account_blocked(id) {
            return;
        }
        // Proton's and Tuta's filters come through their APIs, with no
        // server notes.
        if a.provider == Provider::Proton || a.tuta() {
            if Backend::may_filter(&a) && !self.filters.contains_key(id) {
                self.load_filters(id.to_owned(), cx);
            }
            if a.provider == Provider::Proton && !self.proton_ui.panels.contains_key(id) {
                self.load_proton(id, cx);
            }
            return;
        }
        if !(a.imap()
            || a.provider == Provider::Jmap
            || a.native_api()
            || (a.ews() && !a.activesync()))
            || a.incoming_host.is_empty()
        {
            return;
        }
        let notes_for = a.clone();
        let account = id.to_owned();
        self.task(
            cx,
            move |b| b.server_notes(&notes_for),
            move |this, result, cx| {
                if let Ok(notes) = result {
                    this.server_notes.insert(account.clone(), notes);
                    if let Some(a) = this.accounts.iter().find(|a| a.id == account).cloned() {
                        this.load_server_extras(&a, cx);
                    }
                    cx.notify();
                }
            },
        );
        if Backend::may_filter(&a) && !self.filters.contains_key(id) {
            self.load_filters(id.to_owned(), cx);
        }
    }
    fn load_filters(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let ui = self.filters.entry(id.clone()).or_default();
        if ui.loading {
            return;
        }
        ui.loading = true;
        ui.error = None;
        self.task(
            cx,
            move |b| b.filters(&a),
            move |this, result, cx| {
                let ui = this.filters.entry(id).or_default();
                ui.loading = false;
                match result {
                    Ok(state) => {
                        ui.draft = state.filters.clone();
                        ui.state = Some(state);
                        ui.populate = true;
                        ui.changed = false;
                    }
                    Err(e) => ui.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }
    /// Fills the text fields from the shown account's filters, when they
    /// were loaded or another account's page opened.
    pub(super) fn populate_filter_inputs(
        &mut self,
        id: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let switched = self.filter_inputs.shows.as_deref() != Some(id);
        let Some(ui) = self.filters.get_mut(id) else {
            return;
        };
        if !ui.populate && !switched {
            return;
        }
        ui.populate = false;
        let v = ui.draft.vacation.clone();
        let script = ui.draft.raw.clone().unwrap_or_default();
        self.filter_inputs.shows = Some(id.to_owned());
        Self::set(&self.filter_inputs.body, &v.body, w, cx);
        Self::set(
            &self.filter_inputs.html,
            v.html.clone().unwrap_or_default(),
            w,
            cx,
        );
        Self::set(&self.filter_inputs.script, script, w, cx);
        let inputs = [
            (self.filter_inputs.subject.clone(), v.subject),
            (self.filter_inputs.from.clone(), v.from.unwrap_or_default()),
            (
                self.filter_inputs.until.clone(),
                v.until.unwrap_or_default(),
            ),
            (self.filter_inputs.value.clone(), String::new()),
        ];
        for (input, value) in inputs {
            Self::set(&input, &value, w, cx);
        }
    }
    /// The vacation reply as typed, into the account's draft.
    fn read_vacation(&mut self, id: &str, cx: &App) {
        let subject = Self::value(&self.filter_inputs.subject, cx);
        let body = Self::value(&self.filter_inputs.body, cx);
        let html = Self::value(&self.filter_inputs.html, cx);
        let from = Self::value(&self.filter_inputs.from, cx).trim().to_owned();
        let until = Self::value(&self.filter_inputs.until, cx).trim().to_owned();
        if self.filter_inputs.shows.as_deref() != Some(id) {
            return;
        }
        // Words, with Understand dates ("next monday"), become the date
        // the server's filter needs; what can't be read is kept as typed,
        // for saving to say so.
        let day = |text: String| {
            self.read_day(&text)
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or(text)
        };
        let (from, until) = (day(from), day(until));
        if let Some(ui) = self.filters.get_mut(id) {
            let v = &mut ui.draft.vacation;
            v.subject = subject;
            // The formatted version as edited is kept as it is, for this
            // text; emptied, there's none. Left alone, it's made again
            // from the text where that changed (`manage::jmap`).
            if let Some(kept) = &v.html
                && *kept != html
            {
                v.html = (!html.trim().is_empty()).then(|| html.clone());
                v.html_for = body.clone();
            }
            v.body = body;
            v.from = (!from.is_empty()).then_some(from);
            v.until = (!until.is_empty()).then_some(until);
        }
    }
    /// The script as typed, into the account's draft, where it's written
    /// by hand.
    fn read_script_input(&mut self, id: &str, cx: &App) {
        if self.filter_inputs.shows.as_deref() != Some(id) {
            return;
        }
        let text = Self::value(&self.filter_inputs.script, cx);
        if let Some(ui) = self.filters.get_mut(id)
            && ui.draft.raw.is_some()
        {
            if ui.draft.raw.as_deref() != Some(text.as_str()) {
                ui.changed = true;
            }
            ui.draft.raw = Some(text);
        }
    }
    /// Checks the account's script written by hand here, as saving would
    /// before anything goes to the server: what's wrong, with its line.
    fn check_script_here(&self, id: &str) -> Result<(), String> {
        let Some(ui) = self.filters.get(id) else {
            return Ok(());
        };
        let (Some(_), Some(state)) = (&ui.draft.raw, &ui.state) else {
            return Ok(());
        };
        crate::sync::sieve::script(&ui.draft, &state.extensions, &[])
            .map(|_| ())
            .map_err(|e| format!("{e:#}"))
    }
    pub(super) fn filter_action(
        &mut self,
        action: FilterAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            FilterAction::EditAsScript(id) => {
                self.read_vacation(&id, cx);
                let addresses = self
                    .accounts
                    .iter()
                    .find(|a| a.id == id)
                    .map(Backend::filter_addresses)
                    .unwrap_or_default();
                if let Some(ui) = self.filters.get_mut(&id)
                    && ui.draft.raw.is_none()
                    && let Some(state) = &ui.state
                {
                    match crate::sync::sieve::editable(&ui.draft, &state.extensions, &addresses) {
                        Ok(text) => {
                            ui.draft.raw = Some(text);
                            ui.populate = true;
                            ui.changed = true;
                            ui.error = None;
                            ui.check_note = None;
                        }
                        Err(e) => ui.error = Some(format!("{e:#}")),
                    }
                }
            }
            FilterAction::EditAsRules(id) => {
                self.read_script_input(&id, cx);
                if let Some(ui) = self.filters.get_mut(&id)
                    && let Some(text) = &ui.draft.raw
                {
                    match crate::sync::sieve_parse::read(text) {
                        Ok(read) if read.left_out == 0 => Self::rules_from_script(ui, read.filters),
                        Ok(read) => ui.confirm_rules = Some(read.left_out),
                        Err(_) => ui.confirm_rules = Some(usize::MAX),
                    }
                }
            }
            FilterAction::ConfirmRules(id) => {
                self.read_script_input(&id, cx);
                if let Some(ui) = self.filters.get_mut(&id)
                    && let Some(text) = &ui.draft.raw
                {
                    let filters = crate::sync::sieve_parse::read(text)
                        .map(|r| r.filters)
                        .unwrap_or_default();
                    Self::rules_from_script(ui, filters);
                }
            }
            FilterAction::CancelRules(id) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.confirm_rules = None;
                }
            }
            FilterAction::CheckScript(id) => self.check_script(id, cx),
            FilterAction::ScriptFromOther(id) => {
                if let Some(ui) = self.filters.get_mut(&id)
                    && let Some(text) = ui.state.as_ref().and_then(|s| s.other_text.clone())
                {
                    ui.draft.raw = Some(text.replace("\r\n", "\n"));
                    ui.populate = true;
                    ui.changed = true;
                    ui.error = None;
                    ui.check_note = None;
                    ui.confirm_rules = None;
                }
            }
            FilterAction::Load(id) => {
                self.filters.remove(&id);
                self.load_filters(id, cx);
            }
            FilterAction::Save(id) => self.save_filters(id, cx),
            FilterAction::ServerReplyOff(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.turn_off_server_reply_jmap(&a),
                    move |this, result, cx| {
                        match result {
                            Ok(()) => {
                                if let Some(state) =
                                    this.filters.get_mut(&id).and_then(|ui| ui.state.as_mut())
                                {
                                    state.server_reply = None;
                                }
                            }
                            Err(e) => {
                                if let Some(ui) = this.filters.get_mut(&id) {
                                    ui.error = Some(format!("{e:#}"));
                                }
                            }
                        }
                        cx.notify();
                    },
                );
            }
            FilterAction::ServerReplyTake(id) => {
                if let Some(ui) = self.filters.get_mut(&id)
                    && let Some(reply) = ui.state.as_ref().and_then(|s| s.server_reply.clone())
                {
                    ui.draft.vacation = crate::sync::sieve::Vacation {
                        days: ui.draft.vacation.days.max(1),
                        ..reply
                    };
                    ui.draft.server_reply_off = true;
                    ui.populate = true;
                    ui.changed = true;
                }
            }
            FilterAction::Add(id) => {
                let typed = Self::value(&self.filter_inputs.value, cx).trim().to_owned();
                let Some(ui) = self.filters.get_mut(&id) else {
                    return;
                };
                // What's typed and not yet added is the last test and action.
                let take_test = !typed.is_empty()
                    || (ui.new_field == Field::Attachment && ui.new_tests.is_empty())
                    || ui.new_tests.is_empty();
                if take_test && let Err(e) = self.take_filter_test(&id, w, cx) {
                    if let Some(ui) = self.filters.get_mut(&id) {
                        ui.error = Some(e.into());
                    }
                    return;
                }
                let Some(ui) = self.filters.get_mut(&id) else {
                    return;
                };
                if (ui.new_acts.is_empty() || ui.new_act != Act::Inbox)
                    && let Err(e) = self.take_filter_act(&id, w, cx)
                {
                    if let Some(ui) = self.filters.get_mut(&id) {
                        ui.error = Some(e.into());
                    }
                    return;
                }
                let ui = self.filters.get_mut(&id).expect("looked up above");
                let tests = std::mem::take(&mut ui.new_tests);
                let acts = std::mem::take(&mut ui.new_acts);
                let mut rule = crate::sync::sieve::Rule {
                    stop: acts.iter().any(|a| {
                        matches!(
                            a,
                            Act::Folder(_)
                                | Act::Discard
                                | Act::Reject(_)
                                | Act::Redirect(_)
                                | Act::Snooze(_)
                        )
                    }),
                    ..Default::default()
                };
                rule.set_tests(tests);
                rule.any = ui.new_any && !rule.more.is_empty();
                rule.set_acts(acts);
                rule.no_failure_notices = std::mem::take(&mut ui.new_no_failure_notices)
                    && rule.acts().any(|a| matches!(a, Act::Redirect(_)));
                ui.draft.rules.push(rule);
                ui.new_any = false;
                ui.new_act = Act::Inbox;
                ui.error = None;
                ui.changed = true;
            }
            FilterAction::AddTest(id) => {
                if let Err(e) = self.take_filter_test(&id, w, cx)
                    && let Some(ui) = self.filters.get_mut(&id)
                {
                    ui.error = Some(e.into());
                }
            }
            FilterAction::RemoveTest(id, i) => {
                if let Some(ui) = self.filters.get_mut(&id)
                    && i < ui.new_tests.len()
                {
                    ui.new_tests.remove(i);
                }
            }
            FilterAction::AddAct(id) => {
                if let Err(e) = self.take_filter_act(&id, w, cx)
                    && let Some(ui) = self.filters.get_mut(&id)
                {
                    ui.error = Some(e.into());
                }
            }
            FilterAction::RemoveAct(id, i) => {
                if let Some(ui) = self.filters.get_mut(&id)
                    && i < ui.new_acts.len()
                {
                    ui.new_acts.remove(i);
                }
            }
            FilterAction::ToggleAny(id) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.new_any = !ui.new_any;
                }
            }
            FilterAction::AdoptOtherRules(id) => {
                if let Some(ui) = self.filters.get_mut(&id)
                    && let Some(read) = ui.state.as_ref().and_then(|s| s.other_rules.clone())
                {
                    for rule in read.filters.rules {
                        if !ui.draft.rules.contains(&rule) {
                            ui.draft.rules.push(rule);
                        }
                    }
                    if read.filters.vacation.on && !ui.draft.vacation.on {
                        ui.draft.vacation = read.filters.vacation;
                    }
                    // Picacho's now do what that script did: it needn't run too.
                    if read.left_out == 0 {
                        ui.draft.include = None;
                    }
                    ui.changed = true;
                    ui.populate = true;
                }
            }
            FilterAction::Remove(id, i) => {
                if let Some(ui) = self.filters.get_mut(&id)
                    && i < ui.draft.rules.len()
                {
                    ui.draft.rules.remove(i);
                    ui.changed = true;
                }
            }
            FilterAction::NewField(id, field) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.new_field = field;
                    if ui.new_match == Match::List && !field.is_address() {
                        ui.new_match = Match::default();
                    }
                }
            }
            FilterAction::NewAct(id, act) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.new_act = act;
                    ui.error = None;
                }
            }
            FilterAction::NewMatch(id, m) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.new_match = m;
                }
            }
            FilterAction::ToggleNegate(id) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.new_negate = !ui.new_negate;
                }
            }
            FilterAction::ToggleFailureNotices(id) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.new_no_failure_notices = !ui.new_no_failure_notices;
                }
            }
            FilterAction::ToggleStop(id, i) => {
                if let Some(rule) = self
                    .filters
                    .get_mut(&id)
                    .and_then(|ui| ui.draft.rules.get_mut(i))
                {
                    rule.stop = !rule.stop;
                }
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.changed = true;
                }
            }
            FilterAction::ToggleVacation(id) => {
                self.read_vacation(&id, cx);
                if let Some(ui) = self.filters.get_mut(&id) {
                    let v = &mut ui.draft.vacation;
                    v.on = !v.on;
                    if v.days == 0 {
                        v.days = 7;
                    }
                    ui.changed = true;
                }
            }
            FilterAction::VacationDays(id, days) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    ui.draft.vacation.days = days;
                    ui.changed = true;
                }
            }
            FilterAction::ToggleInclude(id) => {
                if let Some(ui) = self.filters.get_mut(&id) {
                    let other = ui.state.as_ref().and_then(|s| s.other_active.clone());
                    ui.draft.include = match ui.draft.include {
                        Some(_) => None,
                        None => other,
                    };
                    ui.changed = true;
                }
            }
        }
        cx.notify();
    }
    /// Adds the test typed to the account's new rule, or says what's
    /// missing.
    fn take_filter_test(
        &mut self,
        id: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), &'static str> {
        let value = Self::value(&self.filter_inputs.value, cx).trim().to_owned();
        let extra = Self::value(&self.filter_inputs.extra, cx).trim().to_owned();
        let Some(ui) = self.filters.get_mut(id) else {
            return Ok(());
        };
        // The address book needs no text: it's the account's default one.
        let in_book = ui.new_match == Match::List && ui.new_field.is_address();
        let value = if in_book {
            sieve_lists::DEFAULT_BOOK.to_owned()
        } else {
            value
        };
        if value.is_empty() && ui.new_field.has_value() {
            return Err(t!("filters-type-what-the-filter-looks-for"));
        }
        let header = if ui.new_field == Field::Header {
            if extra.is_empty() {
                return Err(t!("filters-name-the-header-the-filter-looks"));
            }
            extra
        } else {
            String::new()
        };
        let test = Test {
            field: ui.new_field,
            value: if ui.new_field.has_value() {
                value
            } else {
                String::new()
            },
            matching: if ui.new_field.has_value() && !ui.new_field.is_size() {
                ui.new_match
            } else {
                Default::default()
            },
            negate: ui.new_negate,
            header,
        };
        if !ui.new_tests.contains(&test) {
            ui.new_tests.push(test);
        }
        ui.new_negate = false;
        if in_book {
            ui.new_match = Match::default();
        }
        ui.error = None;
        Self::set(&self.filter_inputs.value, "", w, cx);
        Self::set(&self.filter_inputs.extra, "", w, cx);
        Ok(())
    }
    /// Adds the action chosen to the account's new rule, or says what's
    /// missing.
    fn take_filter_act(
        &mut self,
        id: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), &'static str> {
        let act_text = Self::value(&self.filter_inputs.act_text, cx)
            .trim()
            .to_owned();
        let notice = Self::value(&self.filter_inputs.notice, cx)
            .trim()
            .to_owned();
        let wake = Self::value(&self.filter_inputs.wake, cx);
        let Some(ui) = self.filters.get_mut(id) else {
            return Ok(());
        };
        let act = match &ui.new_act {
            Act::Inbox => return Err(t!("filters-choose-what-the-filter-does")),
            Act::Redirect(_) if act_text.is_empty() => {
                return Err(t!("filters-enter-the-address-mail-is-sent"));
            }
            Act::Reject(_) if act_text.is_empty() => {
                return Err(t!("filters-write-why-mail-is-refused"));
            }
            Act::Label(_) if act_text.is_empty() => return Err(t!("filters-name-the-label")),
            Act::Notify(_) if act_text.is_empty() => {
                return Err(t!("sync-sieve-enter-the-address-notified"));
            }
            Act::Notify(_) => Act::Notify(Notice {
                to: act_text,
                text: notice,
            }),
            Act::Redirect(_) => Act::Redirect(act_text),
            Act::Reject(_) => Act::Reject(act_text),
            Act::Label(_) => Act::Label(act_text),
            Act::Snooze(snooze) => {
                let Some(time) = crate::sync::sieve_snooze::time(&wake) else {
                    return Err(t!("sync-sieve-enter-the-time-mail-comes-back"));
                };
                Act::Snooze(Snooze {
                    time: time.format("%H:%M").to_string(),
                    zone: crate::manage::backend::calendar::local_zone().unwrap_or_default(),
                    ..snooze.clone()
                })
            }
            other => other.clone(),
        };
        let one_snooze = |a: &Act| matches!(a, Act::Snooze(_));
        let with = |f: fn(&Act) -> bool| ui.new_acts.iter().any(f);
        let refusal = |a: &Act| matches!(a, Act::Reject(_));
        if (one_snooze(&act) && with(refusal)) || (refusal(&act) && with(one_snooze)) {
            return Err(t!("sync-sieve-a-filter-cant-refuse-and-snooze"));
        }
        if one_snooze(&act) {
            ui.new_acts.retain(|a| !one_snooze(a));
        }
        if matches!(act, Act::Folder(_)) && ui.new_acts.iter().any(|a| matches!(a, Act::Folder(_)))
        {
            return Err(t!("filters-one-folder-per-filter"));
        }
        // RFC 9671 §4.9: once a run, and never beside a refusal.
        let others = || {
            ui.new_acts
                .iter()
                .chain(ui.draft.rules.iter().flat_map(|r| r.acts()))
        };
        if matches!(act, Act::Calendar(_)) && others().any(|a| matches!(a, Act::Calendar(_))) {
            return Err(t!("sync-sieve-only-one-filter-can-add"));
        }
        let calendar = |a: &Act| matches!(a, Act::Calendar(_));
        let refuse = |a: &Act| matches!(a, Act::Reject(_));
        if (calendar(&act) && others().any(refuse)) || (refuse(&act) && others().any(calendar)) {
            return Err(t!("sync-sieve-a-filter-that-refuses-mail"));
        }
        if !ui.new_acts.contains(&act) {
            ui.new_acts.push(act);
        }
        ui.new_act = Act::Inbox;
        ui.error = None;
        Self::set(&self.filter_inputs.act_text, "", w, cx);
        Self::set(&self.filter_inputs.notice, "", w, cx);
        Self::set(&self.filter_inputs.wake, "", w, cx);
        Ok(())
    }
    /// Rules read from the script written by hand, in its place.
    fn rules_from_script(ui: &mut FiltersUi, filters: Filters) {
        ui.draft = Filters {
            raw: None,
            ..filters
        };
        ui.confirm_rules = None;
        ui.check_note = None;
        ui.error = None;
        ui.populate = true;
        ui.changed = true;
    }
    /// Has the server check the script written by hand, once Picacho's
    /// own check finds nothing wrong.
    fn check_script(&mut self, id: String, cx: &mut Context<Self>) {
        self.read_script_input(&id, cx);
        let here = self.check_script_here(&id);
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let Some(ui) = self.filters.get_mut(&id) else {
            return;
        };
        if ui.checking || ui.draft.raw.is_none() {
            return;
        }
        ui.check_note = None;
        if let Err(e) = here {
            ui.error = Some(e);
            return;
        }
        ui.error = None;
        ui.checking = true;
        let filters = ui.draft.clone();
        self.task(
            cx,
            move |b| b.check_filters(&a, &filters),
            move |this, result, cx| {
                let ui = this.filters.entry(id).or_default();
                ui.checking = false;
                match result {
                    Ok(checked) => {
                        ui.check_note = Some(match (checked.by_server, checked.warnings) {
                            (true, Some(warnings)) => {
                                t!("filters-script-checked-with-warnings", warnings = warnings)
                            }
                            (true, None) => t!("filters-script-checked").to_owned(),
                            (false, _) => t!("filters-script-checked-here").to_owned(),
                        });
                    }
                    Err(e) => ui.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }
    fn save_filters(&mut self, id: String, cx: &mut Context<Self>) {
        self.read_vacation(&id, cx);
        self.read_script_input(&id, cx);
        // A script written by hand is checked here first, so its mistakes
        // show at once, with their line.
        if let Err(e) = self.check_script_here(&id) {
            if let Some(ui) = self.filters.get_mut(&id) {
                ui.error = Some(e);
                ui.check_note = None;
            }
            return;
        }
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let Some(ui) = self.filters.get_mut(&id) else {
            return;
        };
        if ui.saving {
            return;
        }
        ui.saving = true;
        ui.error = None;
        ui.check_note = None;
        let filters = ui.draft.clone();
        self.task(
            cx,
            move |b| b.save_filters(&a, &filters),
            move |this, result, cx| {
                let ui = this.filters.entry(id).or_default();
                ui.saving = false;
                match result {
                    Ok(mut state) => {
                        let queued = state.queued;
                        ui.draft = state.filters.clone();
                        ui.check_note = state
                            .warnings
                            .take()
                            .map(|w| t!("filters-script-saved-with-warnings", warnings = w));
                        // What the server had besides Picacho's is still
                        // there; a save doesn't read it again.
                        if let Some(before) = &ui.state {
                            state.other_text = before.other_text.clone();
                            state.other_rules = before.other_rules.clone();
                        }
                        ui.state = Some(state);
                        ui.changed = false;
                        this.notice(
                            if queued {
                                t!("filters-filters-will-be-saved-on-the-server")
                            } else {
                                t!("filters-filters-saved-on-the-server")
                            },
                            false,
                            cx,
                        );
                    }
                    Err(e) => ui.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }

    /// The server's notes for its users, under Storage.
    pub(super) fn server_notes_view(&self, a: &Account) -> Option<Div> {
        let ServerNotes { comment, admin, .. } = self.server_notes.get(&a.id)?.clone();
        if comment.is_none() && admin.is_none() {
            return None;
        }
        let c = self.colors();
        Some(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .children(comment.map(|t| div().child(t!("filters-from-the-server", t = t))))
                .children(admin.map(|t| div().child(t!("filters-server-administrator", t = t)))),
        )
    }

    /// The server says the same mail is reachable over JMAP (RFC 9698):
    /// worth knowing, since JMAP syncs faster and pushes changes.
    pub(super) fn jmap_access_note(&self, a: &Account, cx: &Context<Self>) -> Option<Div> {
        let url = self.jmap_access.get(&a.id)?;
        let host = url::Url::parse(url).ok()?.host_str()?.to_owned();
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(200.))
                        .text_size(self.ts(12.))
                        .text_color(rgb(self.colors().muted))
                        .child(t!(
                            "filters-this-server-also-offers-this-mailbox",
                            host = host
                        )),
                )
                .child(self.button(
                    SharedString::from(format!("switch-to-jmap-{}", a.id)),
                    t!("filters-switch-to-jmap"),
                    "refresh",
                    Action::SwitchToJmap(a.id.clone()),
                    false,
                    cx,
                )),
        )
    }

    /// Changes made offline that haven't reached the server yet, and what
    /// couldn't be done of them.
    pub(super) fn offline_note(&self, a: &Account, cx: &Context<Self>) -> Option<Div> {
        // Counted by the cache, not by reading every queued change's
        // messages on each frame.
        let n = self.backend.queued_messages(&a.id);
        let problems = self.backend.offline_problems(&a.id);
        self.offline_rows(
            format!("offline-{}", a.id),
            n,
            problems,
            vec![a.id.clone()],
            cx,
        )
    }
    /// How many changes made offline wait (`waiting`), and what couldn't
    /// be done of those sent (`problems`, of `queues`), with a button
    /// that dismisses them. `None` with neither.
    pub(super) fn offline_rows(
        &self,
        id: String,
        waiting: usize,
        problems: Vec<String>,
        queues: Vec<String>,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if waiting == 0 && problems.is_empty() {
            return None;
        }
        let c = self.colors();
        Some(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .text_size(self.ts(12.))
                .text_color(rgb(c.muted))
                .when(waiting > 0, |d| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("{id}-waiting")))
                            .child(t!(
                                "filters-made-while-offline-will-reach-the",
                                count = waiting,
                                shown = fmt_count(waiting)
                            )),
                    )
                })
                .when(!problems.is_empty(), |d| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("{id}-problems")))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(t!("filters-not-made-from-what-was-done-offline")),
                            )
                            .children(problems.into_iter().map(|p| div().child(p)))
                            .child(div().flex().child(self.button(
                                format!("{id}-dismiss"),
                                t!("filters-dismiss"),
                                "close",
                                Action::DismissOfflineProblems(queues),
                                false,
                                cx,
                            ))),
                    )
                }),
        )
    }
    /// The filters and vacation section of an account's Settings page.
    pub(super) fn filters_setting(&self, a: &Account, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let id = a.id.clone();
        let act = |action: FilterAction| Action::Filters(action);
        let Some(ui) = self.filters.get(&a.id) else {
            return div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("filters-asking-the-server"))
                .into_any_element();
        };
        if ui.loading {
            return div()
                .flex()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(spinner(12., c.accent))
                .child(t!("filters-asking-the-server-for-its-filters"))
                .into_any_element();
        }
        let Some(state) = &ui.state else {
            return div()
                .flex()
                .flex_col()
                .gap_2()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(ui.error.clone().unwrap_or_else(|| {
                    t!("filters-this-server-doesnt-offer-filters-managesieve").into()
                }))
                .child(
                    div().flex().child(
                        self.button(
                            format!("filters-retry-{id}"),
                            t!("filters-try-again"),
                            "refresh",
                            act(FilterAction::Load(id.clone())),
                            false,
                            cx,
                        )
                        .border_1()
                        .border_color(rgb(c.border)),
                    ),
                )
                .into_any_element();
        };
        let mut folders = self.folders.get(&a.id).cloned().unwrap_or_default();
        // The standard folders by their role, which filters name so.
        for (role, label) in [
            ("\\Archive", t!("filters-archive")),
            ("\\Junk", t!("filters-spam")),
            ("\\Trash", t!("filters-trash")),
        ] {
            folders.push(crate::manage::model::RemoteFolder {
                name: role.into(),
                label: label.into(),
                ..Default::default()
            });
        }
        let folder_label = |name: &str| {
            folders
                .iter()
                .find(|f| f.name == name)
                .map(|f| f.label.clone())
                .unwrap_or_else(|| crate::sync::transport::decode_name(name))
        };
        let describe_act = |r: &crate::sync::sieve::Rule, act: &Act| match act {
            Act::Inbox => t!("filters-keep-in-the-inbox").to_owned(),
            Act::Folder(name) => t!("filters-move-to", folder = folder_label(name)),
            Act::MarkRead => t!("filters-mark-as-read").to_owned(),
            Act::Star => t!("filters-act-star").to_owned(),
            Act::Discard => t!("filters-act-delete").to_owned(),
            Act::Redirect(to) => describe_redirect(to, r.keep_copy, r.no_failure_notices),
            Act::Reject(_) => t!("filters-act-refuse").to_owned(),
            Act::Label(l) => t!("filters-label", l = l),
            Act::Calendar(o) => describe_calendar(o),
            Act::Notify(n) => describe_notice(n),
            Act::Snooze(s) => describe_snooze(s),
        };
        let describe_test = |t: &Test| {
            let negate = if t.negate { "yes" } else { "no" };
            match t.field {
                Field::LargerThan => t!("filters-test-larger", negate = negate, kb = t.value),
                Field::SmallerThan => t!("filters-test-smaller", negate = negate, kb = t.value),
                Field::Attachment => t!("filters-test-attachment", negate = negate),
                _ => {
                    let field = if t.field == Field::Header {
                        t!("filters-header", header = t.header)
                    } else {
                        t.field.label().to_owned()
                    };
                    if t.matching == Match::List {
                        return if sieve_lists::is_default_book(&t.value) {
                            t!("filters-test-address-book", field = field, negate = negate)
                        } else {
                            t!(
                                "filters-test-list",
                                field = field,
                                negate = negate,
                                list = t.value
                            )
                        };
                    }
                    t!(
                        "filters-test",
                        field = field,
                        negate = negate,
                        matching = t.matching.key(),
                        text = t.value
                    )
                }
            }
        };
        let join_tests = |tests: &[Test], any: bool| {
            let join = if any {
                t!("filters-or")
            } else {
                t!("filters-and")
            };
            tests
                .iter()
                .map(describe_test)
                .collect::<Vec<_>>()
                .join(&format!(" {join} "))
        };
        let describe = |r: &crate::sync::sieve::Rule| {
            let what = r
                .acts()
                .map(|a| describe_act(r, a))
                .collect::<Vec<_>>()
                .join(", ");
            t!(
                "filters-rule",
                tests = join_tests(&r.tests(), r.any),
                what = what
            )
        };
        if ui.draft.raw.is_some() {
            return self.script_setting(&id, ui, state, cx).into_any_element();
        }
        let mut page = div()
            .flex()
            .flex_col()
            .gap_4()
            .children(self.filters_mode(&id, ui, state, cx));
        if let Some(other) = &state.other_active
            && let Some(read) = state
                .other_rules
                .as_ref()
                .filter(|r| !r.filters.rules.is_empty())
        {
            let n = read.filters.rules.len();
            page = page.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(div().flex_1().min_w_0().text_color(rgb(c.muted)).child(t!(
                        "filters-has-picacho-can-show",
                        other = other,
                        n = n,
                        left_out = read.left_out
                    )))
                    .child(self.button(
                        format!("filters-adopt-{id}"),
                        t!("filters-edit-them-here"),
                        "filter",
                        act(FilterAction::AdoptOtherRules(id.clone())),
                        false,
                        cx,
                    )),
            );
        }
        if let Some(other) = &state.other_active {
            if state.has("include") {
                let including = ui.draft.include.is_some();
                page = page.child(self.switch_setting(
                    &t!("filters-keep-running", other = other),
                    t!("filters-another-apps-filters-are-on-picachos"),
                    format!("filters-include-{id}"),
                    including,
                    act(FilterAction::ToggleInclude(id.clone())),
                    cx,
                ));
            } else {
                // Nothing to choose: the server runs one set of filters.
                page = page.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!(
                            "filters-another-apps-filters-are-on-this",
                            other = other
                        )),
                );
            }
        }
        // Filters made elsewhere that Picacho's rules can't say: kept.
        if state.kept_elsewhere > 0 {
            page = page.child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("filters-kept-as-they-are", n = state.kept_elsewhere)),
            );
        }
        // Rules.
        let mut rules = div().flex().flex_col().gap_1();
        if ui.draft.rules.is_empty() {
            rules = rules.child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("filters-no-filters-yet-mail-arriving-on")),
            );
        }
        for (i, rule) in ui.draft.rules.iter().enumerate() {
            rules = rules.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.bg))
                    .child(icon_el("filter", 13., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(c.ts(12.))
                            .child(describe(rule)),
                    )
                    .child(self.link(
                        &format!("filter-stop-{id}-{i}"),
                        if rule.stop {
                            t!("filters-then-stop")
                        } else {
                            t!("filters-then-continue")
                        },
                        act(FilterAction::ToggleStop(id.clone(), i)),
                        cx,
                    ))
                    .child(self.button(
                        format!("filter-remove-{id}-{i}"),
                        t!("filters-remove-filter"),
                        "close",
                        act(FilterAction::Remove(id.clone(), i)),
                        false,
                        cx,
                    )),
            );
        }
        // A server with only an away reply (JMAP's) runs no rules.
        if !state.vacation_only {
            page = page.child(self.setting(t!("filters-filters"), "", rules));
        }
        // A new rule.
        let fields = self.segmented(
            &format!("filter-field-{id}"),
            Field::ALL
                .iter()
                .filter(|f| f.needs().is_none_or(|e| state.has(e)))
                .map(|f| {
                    (
                        f.label().to_owned(),
                        act(FilterAction::NewField(id.clone(), *f)),
                        ui.new_field == *f,
                    )
                })
                .collect(),
            cx,
        );
        let mut acts: Vec<(String, Action, bool)> = vec![(
            t!("filters-delete").into(),
            act(FilterAction::NewAct(id.clone(), Act::Discard)),
            ui.new_act == Act::Discard,
        )];
        // Setting flags needs the server's imap4flags (RFC 5232).
        if state.has("imap4flags") {
            acts.insert(
                0,
                (
                    t!("filters-star").into(),
                    act(FilterAction::NewAct(id.clone(), Act::Star)),
                    ui.new_act == Act::Star,
                ),
            );
            acts.insert(
                0,
                (
                    t!("filters-mark-read").into(),
                    act(FilterAction::NewAct(id.clone(), Act::MarkRead)),
                    ui.new_act == Act::MarkRead,
                ),
            );
        }
        if state.has("imap4flags") {
            acts.push((
                t!("filters-label-2").into(),
                act(FilterAction::NewAct(id.clone(), Act::Label(String::new()))),
                matches!(ui.new_act, Act::Label(_)),
            ));
        }
        acts.push((
            t!("filters-send-on").into(),
            act(FilterAction::NewAct(
                id.clone(),
                Act::Redirect(String::new()),
            )),
            matches!(ui.new_act, Act::Redirect(_)),
        ));
        if state.notifies_by_mail() {
            acts.push((
                t!("filters-notify").into(),
                act(FilterAction::NewAct(
                    id.clone(),
                    Act::Notify(Notice::default()),
                )),
                matches!(ui.new_act, Act::Notify(_)),
            ));
        }
        if state.has("snooze") {
            acts.push((
                t!("filters-snooze").into(),
                act(FilterAction::NewAct(
                    id.clone(),
                    Act::Snooze(Snooze::default()),
                )),
                matches!(ui.new_act, Act::Snooze(_)),
            ));
        }
        if state.has("reject") {
            acts.push((
                t!("filters-refuse").into(),
                act(FilterAction::NewAct(id.clone(), Act::Reject(String::new()))),
                matches!(ui.new_act, Act::Reject(_)),
            ));
        }
        // RFC 9671: invitations onto the calendar the server keeps.
        if state.has("processcalendar") {
            acts.push((
                t!("filters-add-to-calendar").into(),
                act(FilterAction::NewAct(
                    id.clone(),
                    Act::Calendar(Default::default()),
                )),
                matches!(ui.new_act, Act::Calendar(_)),
            ));
        }
        if state.has("fileinto") {
            acts.insert(
                0,
                (
                    t!("filters-move-to-folder").into(),
                    act(FilterAction::NewAct(
                        id.clone(),
                        Act::Folder(folders.first().map(|f| f.name.clone()).unwrap_or_default()),
                    )),
                    matches!(ui.new_act, Act::Folder(_)),
                ),
            );
        }
        let in_book = ui.new_match == Match::List && ui.new_field.is_address();
        let mut form = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .child(
                div()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("filters-new-filter-when")),
            )
            .when(!ui.new_tests.is_empty(), |d| {
                d.child(div().flex().flex_wrap().gap_1().children(
                    ui.new_tests.iter().enumerate().map(|(i, t)| {
                        self.filter_chip(
                            format!("filter-new-test-{id}-{i}"),
                            describe_test(t),
                            act(FilterAction::RemoveTest(id.clone(), i)),
                            cx,
                        )
                    }),
                ))
                .child(
                    self.segmented(
                        &format!("filter-any-{id}"),
                        vec![
                            (
                                t!("filters-all-tests").into(),
                                act(FilterAction::ToggleAny(id.clone())),
                                !ui.new_any,
                            ),
                            (
                                t!("filters-any-test").into(),
                                act(FilterAction::ToggleAny(id.clone())),
                                ui.new_any,
                            ),
                        ],
                        cx,
                    )
                    .max_w(px(360.)),
                )
            })
            .child(fields)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(ui.new_field == Field::Header, |d| {
                        d.child(div().w(px(140.)).child(field(
                            Input::new(&self.filter_inputs.extra),
                            c,
                            false,
                        )))
                    })
                    .child(self.link(
                        &format!("filter-negate-{id}"),
                        if ui.new_negate { "doesn't" } else { "does" },
                        act(FilterAction::ToggleNegate(id.clone())),
                        cx,
                    ))
                    .when(ui.new_field.has_value() && !ui.new_field.is_size(), |d| {
                        d.child(
                            self.segmented(
                                &format!("filter-match-{id}"),
                                crate::sync::sieve::Match::ALL
                                    .iter()
                                    .filter(|m| match m {
                                        Match::Regex => state.has("regex"),
                                        Match::List => {
                                            state.has("extlists") && ui.new_field.is_address()
                                        }
                                        _ => true,
                                    })
                                    .map(|m| {
                                        (
                                            m.label().to_owned(),
                                            act(FilterAction::NewMatch(id.clone(), *m)),
                                            ui.new_match == *m,
                                        )
                                    })
                                    .collect(),
                                cx,
                            ),
                        )
                    })
                    .when(!in_book, |d| {
                        d.child(div().flex_1().when(ui.new_field.has_value(), |d| {
                            d.child(field(Input::new(&self.filter_inputs.value), c, false))
                        }))
                    })
                    .child(self.button(
                        format!("filter-add-test-{id}"),
                        t!("filters-add-test"),
                        "plus",
                        act(FilterAction::AddTest(id.clone())),
                        false,
                        cx,
                    )),
            )
            .when(in_book, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(t!("filters-address-book-caption")),
                )
            })
            .child(
                div()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("filters-then")),
            )
            .when(!ui.new_acts.is_empty(), |d| {
                d.child(div().flex().flex_wrap().gap_1().children(
                    ui.new_acts.iter().enumerate().map(|(i, a)| {
                        let text = match a {
                            Act::Folder(name) => t!("filters-move-to", folder = folder_label(name)),
                            Act::Redirect(to) => {
                                describe_redirect(to, false, ui.new_no_failure_notices)
                            }
                            Act::Label(l) => t!("filters-label", l = l),
                            Act::MarkRead => t!("filters-mark-as-read").to_owned(),
                            Act::Star => t!("filters-act-star").to_owned(),
                            Act::Discard => t!("filters-act-delete").to_owned(),
                            Act::Reject(_) => t!("filters-act-refuse").to_owned(),
                            Act::Inbox => t!("filters-keep-in-the-inbox").to_owned(),
                            Act::Calendar(o) => describe_calendar(o),
                            Act::Notify(n) => describe_notice(n),
                            Act::Snooze(s) => describe_snooze(s),
                        };
                        self.filter_chip(
                            format!("filter-new-act-{id}-{i}"),
                            text,
                            act(FilterAction::RemoveAct(id.clone(), i)),
                            cx,
                        )
                    }),
                ))
            })
            .child(
                // More than fit side by side by their whole names.
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .children(
                        acts.into_iter()
                            .enumerate()
                            .map(|(i, (label, action, on))| {
                                self.button(
                                    format!("filter-act-{id}-{i}"),
                                    &label,
                                    "",
                                    action,
                                    false,
                                    cx,
                                )
                                .role(Role::RadioButton)
                                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                                .when(!c.touch, |d| d.h(px(26.)))
                                .border_1()
                                .border_color(rgb(if on { c.accent } else { c.border }))
                                .when(on, |d| d.bg(rgb(c.soft)))
                            }),
                    ),
            );
        // The action's own text.
        if matches!(
            ui.new_act,
            Act::Redirect(_) | Act::Reject(_) | Act::Label(_) | Act::Notify(_)
        ) {
            form = form.child(div().max_w(px(360.)).child(field(
                Input::new(&self.filter_inputs.act_text),
                c,
                false,
            )));
        }
        // RFC 6009: where the server has `redirect-dsn`.
        if matches!(ui.new_act, Act::Redirect(_)) && state.has("redirect-dsn") {
            form = form.child(self.failure_notices_option(&id, ui.new_no_failure_notices, cx));
        }
        if matches!(ui.new_act, Act::Notify(_)) {
            form = form
                .child(div().max_w(px(360.)).child(field(
                    Input::new(&self.filter_inputs.notice),
                    c,
                    false,
                )))
                .child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(t!("filters-notify-caption")),
                );
        }
        if let Act::Calendar(options) = ui.new_act {
            form = form.child(self.calendar_options(&id, options, cx));
        }
        if let Act::Snooze(snooze) = &ui.new_act {
            form = form.child(self.snooze_options(&id, snooze, cx));
        }
        if let Act::Folder(chosen) = &ui.new_act {
            if folders.is_empty() {
                form = form.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("filters-make-a-folder-in-the-sidebar")),
                );
            } else {
                form = form.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .children(folders.iter().map(|f| {
                            let on = &f.name == chosen;
                            self.button(
                                format!("filter-folder-{id}-{}", f.name),
                                &f.label,
                                "folder",
                                act(FilterAction::NewAct(
                                    id.clone(),
                                    Act::Folder(f.name.clone()),
                                )),
                                false,
                                cx,
                            )
                            .h(px(26.))
                            .border_1()
                            .border_color(rgb(if on { c.accent } else { c.border }))
                            .when(on, |d| d.bg(rgb(c.soft)))
                        })),
                );
            }
        }
        form = form.child(
            div()
                .flex()
                .gap_2()
                .child(
                    self.button(
                        format!("filter-add-act-{id}"),
                        t!("filters-add-action"),
                        "plus",
                        act(FilterAction::AddAct(id.clone())),
                        false,
                        cx,
                    )
                    .border_1()
                    .border_color(rgb(c.border)),
                )
                .child(
                    self.button(
                        format!("filter-add-{id}"),
                        t!("filters-add-filter"),
                        "plus",
                        act(FilterAction::Add(id.clone())),
                        false,
                        cx,
                    )
                    .border_1()
                    .border_color(rgb(c.border)),
                ),
        );
        if !state.vacation_only {
            page = page.child(form);
        }
        // The server's own away reply, set by another app.
        if let Some(reply) = state
            .server_reply
            .as_ref()
            .filter(|_| !ui.draft.server_reply_off)
        {
            let when = match (&reply.from, &reply.until) {
                (Some(from), Some(until)) => {
                    t!(
                        "filters-server-reply-between",
                        from = from.clone(),
                        until = until.clone()
                    )
                }
                (None, Some(until)) => t!("filters-server-reply-until", until = until.clone()),
                _ => t!("filters-server-reply-on").to_owned(),
            };
            let about = if reply.subject.is_empty() {
                when
            } else {
                format!(
                    "{when} {}",
                    t!(
                        "filters-server-reply-subject",
                        subject = reply.subject.clone()
                    )
                )
            };
            page = page.child(
                self.setting(
                    t!("filters-server-reply"),
                    &about,
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.button(
                            SharedString::from(format!("server-reply-take-{id}")),
                            t!("filters-server-reply-edit-here"),
                            "compose",
                            act(FilterAction::ServerReplyTake(id.clone())),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            SharedString::from(format!("server-reply-off-{id}")),
                            t!("filters-server-reply-turn-off"),
                            "close",
                            act(FilterAction::ServerReplyOff(id.clone())),
                            false,
                            cx,
                        )),
                ),
            );
        }
        // Vacation.
        if state.has("vacation") {
            let v = &ui.draft.vacation;
            page = page.child(self.switch_setting(
                t!("filters-vacation-reply"),
                if state.vacation_only {
                    t!("filters-the-server-answers-mail-to-this")
                } else {
                    t!("filters-the-server-answers-mail-to-this-2")
                },
                format!("vacation-{id}"),
                v.on,
                act(FilterAction::ToggleVacation(id.clone())),
                cx,
            ));
            page = self.shown_with(page, v.on, t!("filters-vacation-reply"), |mut page| {
                page = page
                    .child(self.setting(
                        t!("filters-subject"),
                        "",
                        div().max_w(px(420.)).child(field(
                            Input::new(&self.filter_inputs.subject),
                            c,
                            false,
                        )),
                    ))
                    .child(
                        self.setting(
                            t!("filters-message"),
                            "",
                            div().h(px(110.)).child(
                                textarea_field(Textarea::new(&self.filter_inputs.body), c, false)
                                    .h_full(),
                            ),
                        ),
                    )
                    .when(v.html.is_some(), |page| {
                        page.child(
                            self.setting(
                                t!("filters-vacation-formatted"),
                                t!("filters-vacation-formatted-caption"),
                                div().h(px(110.)).child(
                                    textarea_field(
                                        Textarea::new(&self.filter_inputs.html),
                                        c,
                                        false,
                                    )
                                    .h_full(),
                                ),
                            ),
                        )
                    })
                    .when(!state.vacation_only && !state.reply_apart, |page| {
                        page.child(
                            self.setting(
                                t!("filters-answer-each-sender-once-every"),
                                "",
                                self.segmented(
                                    &format!("vacation-days-{id}"),
                                    [
                                        (1, t!("filters-day")),
                                        (3, t!("filters-3-days")),
                                        (7, t!("filters-week")),
                                        (14, t!("filters-2-weeks")),
                                    ]
                                    .into_iter()
                                    .map(|(d, l)| {
                                        (
                                            l.to_owned(),
                                            act(FilterAction::VacationDays(id.clone(), d)),
                                            v.days == d,
                                        )
                                    })
                                    .collect(),
                                    cx,
                                ),
                            ),
                        )
                    });
                if state.has("date") && state.has("relational") {
                    page = page.child(
                        self.setting(
                            t!("filters-only-between"),
                            t!("filters-leave-empty-to-answer-from-now"),
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .max_w(px(420.))
                                .child(div().flex_1().child(field(
                                    Input::new(&self.filter_inputs.from),
                                    c,
                                    false,
                                )))
                                .child(
                                    div()
                                        .text_size(c.ts(12.))
                                        .text_color(rgb(c.muted))
                                        .child(t!("filters-and")),
                                )
                                .child(div().flex_1().child(field(
                                    Input::new(&self.filter_inputs.until),
                                    c,
                                    false,
                                ))),
                        ),
                    );
                }
                page
            });
        }
        page = page.child(self.filters_footer(&id, ui, state, None, cx));
        page.into_any_element()
    }

    /// Rules or Script: how Picacho's filters are written, where the
    /// server runs Sieve scripts.
    fn filters_mode(
        &self,
        id: &str,
        ui: &FiltersUi,
        state: &State,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if !state.scripted || state.vacation_only {
            return None;
        }
        let raw = ui.draft.raw.is_some();
        let act = |f: fn(String) -> FilterAction| Action::Filters(f(id.to_owned()));
        Some(
            self.setting(
                t!("filters-write-filters-as"),
                t!("filters-write-filters-as-caption"),
                self.segmented(
                    &format!("filters-mode-{id}"),
                    vec![
                        (
                            t!("filters-mode-rules").into(),
                            act(FilterAction::EditAsRules),
                            !raw,
                        ),
                        (
                            t!("filters-mode-script").into(),
                            act(FilterAction::EditAsScript),
                            raw,
                        ),
                    ],
                    cx,
                )
                .max_w(px(260.)),
            ),
        )
    }

    /// The end of the filters section: what went wrong, whether
    /// Picacho's filters are on, and Save (after `extra`, a button of the
    /// page's own).
    fn filters_footer(
        &self,
        id: &str,
        ui: &FiltersUi,
        state: &State,
        extra: Option<Stateful<Div>>,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(ui.error.clone().map(|e| {
                div()
                    .id(SharedString::from(format!("filters-error-{id}")))
                    .role(Role::Alert)
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e)
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(if state.active {
                                t!("filters-picachos-filters-are-on-for-this")
                            } else {
                                t!("filters-save-to-turn-these-filters-on")
                            }),
                    )
                    .children(extra)
                    .child(self.button(
                        format!("filters-save-{id}"),
                        if ui.saving {
                            t!("filters-saving")
                        } else {
                            t!("filters-save-filters")
                        },
                        "",
                        Action::Filters(FilterAction::Save(id.to_owned())),
                        true,
                        cx,
                    )),
            )
    }

    /// The filters section while Picacho's script is written by hand: the
    /// script, the extensions the server has, and Check.
    fn script_setting(&self, id: &str, ui: &FiltersUi, state: &State, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let act = |f: fn(String) -> FilterAction| Action::Filters(f(id.to_owned()));
        let mut page = div()
            .flex()
            .flex_col()
            .gap_4()
            .children(self.filters_mode(id, ui, state, cx));
        if let Some(other) = &state.other_active {
            page = page.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(rgb(c.muted))
                            .child(t!("filters-script-replaces-other", other = other)),
                    )
                    .when(state.other_text.is_some(), |d| {
                        d.child(self.button(
                            format!("filters-script-from-other-{id}"),
                            &t!("filters-start-from", other = other),
                            "filter",
                            act(FilterAction::ScriptFromOther),
                            false,
                            cx,
                        ))
                    }),
            );
        }
        if let Some(lost) = ui.confirm_rules {
            let text = if lost == usize::MAX {
                t!("filters-script-cant-be-read-as-rules").to_owned()
            } else {
                t!("filters-script-parts-would-be-lost", n = lost)
            };
            page = page.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .p_2()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_color(rgb(c.danger))
                    .text_size(c.ts(12.))
                    .child(div().flex_1().min_w(px(200.)).child(text))
                    .child(
                        self.button(
                            format!("filters-keep-script-{id}"),
                            t!("filters-keep-the-script"),
                            "",
                            act(FilterAction::CancelRules),
                            false,
                            cx,
                        )
                        .border_1()
                        .border_color(rgb(c.border)),
                    )
                    .child(
                        self.button(
                            format!("filters-confirm-rules-{id}"),
                            t!("filters-switch-anyway"),
                            "",
                            act(FilterAction::ConfirmRules),
                            false,
                            cx,
                        )
                        .border_1()
                        .border_color(rgb(c.danger)),
                    ),
            );
        }
        let mono = theme::mono_font().unwrap_or_else(|| "monospace".into());
        let mut extensions = state.extensions.clone();
        extensions.sort_unstable_by_key(|e| e.to_ascii_lowercase());
        extensions.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        page = page.child(
            self.setting(
                t!("filters-script"),
                t!("filters-script-caption"),
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .h(px(if c.touch { 260. } else { 340. }))
                            .font_family(mono)
                            .child(
                                textarea_field(Textarea::new(&self.filter_inputs.script), c, false)
                                    .h_full(),
                            ),
                    )
                    .child(div().text_size(c.ts(11.)).text_color(rgb(c.muted)).child(
                        if extensions.is_empty() {
                            t!("filters-server-didnt-list-extensions").to_owned()
                        } else {
                            t!("filters-server-extensions", list = extensions.join(", "))
                        },
                    )),
            ),
        );
        page = page.children(ui.check_note.clone().map(|note| {
            div()
                .id(SharedString::from(format!("filters-check-note-{id}")))
                .role(Role::Status)
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(note)
        }));
        let check = self
            .button(
                format!("filters-check-{id}"),
                if ui.checking {
                    t!("filters-checking-script")
                } else {
                    t!("filters-check-script")
                },
                "",
                act(FilterAction::CheckScript),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        page.child(self.filters_footer(id, ui, state, Some(check), cx))
    }

    /// The dev driver's `filters [redirect|snooze]`: the first account's Settings page with a
    /// server that looks in address books, notifies, snoozes and sends mail on
    /// without failure notices, in memory only.
    #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
    pub(super) fn stage_filters(
        &mut self,
        new: Option<&str>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.accounts.is_empty() {
            let mut a = Account::new(Provider::Imap);
            a.id = "sample-imap".into();
            a.email = "alex@example.com".into();
            a.name = "Alex Kim".into();
            self.accounts.push(a);
        }
        let id = self.accounts[0].id.clone();
        let state = State {
            extensions: [
                "fileinto",
                "imap4flags",
                "extlists",
                "enotify",
                "reject",
                "copy",
                "redirect-dsn",
                "snooze",
            ]
            .map(String::from)
            .to_vec(),
            scripted: true,
            ..State::default()
        };
        let rule = |matching, value: &str, negate, act| crate::sync::sieve::Rule {
            matching,
            value: value.into(),
            negate,
            act,
            ..Default::default()
        };
        let notice = Notice {
            to: "me@phone.example".into(),
            text: "Someone you know".into(),
        };
        let draft = Filters {
            rules: vec![
                rule(
                    Match::List,
                    sieve_lists::DEFAULT_BOOK,
                    true,
                    Act::Folder("\\Junk".into()),
                ),
                rule(
                    Match::Contains,
                    "boss@example.com",
                    false,
                    Act::Notify(notice),
                ),
                crate::sync::sieve::Rule {
                    keep_copy: true,
                    no_failure_notices: true,
                    ..rule(
                        Match::Contains,
                        "alerts@example.com",
                        false,
                        Act::Redirect("me@phone.example".into()),
                    )
                },
                rule(
                    Match::Contains,
                    "news@example.com",
                    false,
                    Act::Snooze(Snooze {
                        time: "17:30".into(),
                        weekdays: vec![1, 5],
                        ..Snooze::default()
                    }),
                ),
            ],
            ..Filters::default()
        };
        self.filters.insert(
            id.clone(),
            FiltersUi {
                state: Some(state),
                draft,
                new_match: Match::List,
                new_act: match new {
                    Some("redirect") => Act::Redirect(String::new()),
                    Some("snooze") => Act::Snooze(Snooze {
                        weekdays: vec![1, 2],
                        ..Snooze::default()
                    }),
                    _ => Act::Notify(Notice::default()),
                },
                new_no_failure_notices: new == Some("redirect"),
                populate: true,
                ..FiltersUi::default()
            },
        );
        self.handle(Action::AccountSettings(id), w, cx);
    }

    /// A test or action added to the new filter, with a button removing it.
    /// What `Act::Calendar` does, as switches, and who it is safe for.
    fn calendar_options(&self, id: &str, options: CalendarOptions, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let choices: [(&str, &str, bool, CalendarOptions); 3] = [
            (
                "updates",
                t!("filters-calendar-updates-only"),
                options.updates_only,
                CalendarOptions {
                    updates_only: !options.updates_only,
                    ..options
                },
            ),
            (
                "public",
                t!("filters-calendar-public-events"),
                options.allow_public,
                CalendarOptions {
                    allow_public: !options.allow_public,
                    ..options
                },
            ),
            (
                "delete",
                t!("filters-calendar-delete-cancelled"),
                options.delete_cancelled,
                CalendarOptions {
                    delete_cancelled: !options.delete_cancelled,
                    ..options
                },
            ),
        ];
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .children(choices.into_iter().map(|(key, label, on, next)| {
                        self.act_option(
                            format!("filter-calendar-{key}-{id}"),
                            label,
                            on,
                            FilterAction::NewAct(id.to_owned(), Act::Calendar(next)),
                            cx,
                        )
                    })),
            )
            .child(
                div()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(t!("filters-calendar-caption")),
            )
    }
    /// When `Act::Snooze` brings mail back.
    fn snooze_options(&self, id: &str, snooze: &Snooze, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let days = (0..7).map(|n| {
            let day = chrono::Weekday::Mon;
            let day = (0..n).fold(day, |day, _| day.succ());
            let number = day.num_days_from_sunday() as u8;
            let on = snooze.weekdays.contains(&number);
            let mut weekdays = snooze.weekdays.clone();
            if on {
                weekdays.retain(|d| *d != number);
            } else {
                weekdays.push(number);
                weekdays.sort_unstable();
            }
            let next = Snooze {
                weekdays,
                ..snooze.clone()
            };
            self.act_option(
                format!("filter-snooze-{number}-{id}"),
                &crate::i18n::dates::weekday(day, true),
                on,
                FilterAction::NewAct(id.to_owned(), Act::Snooze(next)),
                cx,
            )
        });
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().max_w(px(160.)).child(field(
                Input::new(&self.filter_inputs.wake),
                c,
                false,
            )))
            .child(div().flex().flex_wrap().gap_1().children(days))
            .child(
                div()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(t!("filters-snooze-caption")),
            )
    }
    /// Whether mail sent on goes without failure notices, and what that means.
    fn failure_notices_option(&self, id: &str, off: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().flex().child(self.act_option(
                format!("filter-no-failure-notices-{id}"),
                t!("filters-no-failure-notices"),
                off,
                FilterAction::ToggleFailureNotices(id.to_owned()),
                cx,
            )))
            .child(
                div()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(t!("filters-no-failure-notices-caption")),
            )
    }
    /// A choice of an action's own, on or off.
    fn act_option(
        &self,
        id: String,
        label: &str,
        on: bool,
        toggle: FilterAction,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        self.button(
            id,
            label,
            if on { "check" } else { "plus" },
            Action::Filters(toggle),
            false,
            cx,
        )
        .role(Role::CheckBox)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .when(!c.touch, |d| d.h(px(26.)))
        .border_1()
        .border_color(rgb(if on { c.accent } else { c.border }))
        .when(on, |d| d.bg(rgb(c.soft)))
    }
    fn filter_chip(
        &self,
        id: String,
        text: String,
        remove: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(SharedString::from(id.clone()))
            .debug_selector(move || id.clone())
            .max_w_full()
            .h(px(24.))
            .pl_2()
            .pr_1()
            .flex()
            .items_center()
            .gap_1()
            .rounded(px(radius_lg()))
            .bg(rgb(c.soft))
            .text_size(c.ts(12.))
            .child(div().min_w_0().truncate().child(text.clone()))
            .child(
                div()
                    .id("remove")
                    .role(Role::Button)
                    .aria_label(t!("filters-remove-part", part = text))
                    .size(px(18.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.border)))
                    .child(icon_el("close", 10., c.muted))
                    .on_click(
                        cx.listener(move |this, _, w, cx| this.handle(remove.clone(), w, cx)),
                    ),
            )
    }
}

/// `Act::Redirect` in a filter's description.
fn describe_redirect(to: &str, keep_copy: bool, no_failure_notices: bool) -> String {
    let action = if keep_copy {
        t!("filters-send-a-copy-to", to = to)
    } else {
        t!("filters-send-on-to", to = to)
    };
    if no_failure_notices {
        t!("filters-act-without-failure-notices", action = action)
    } else {
        action
    }
}

/// `Act::Notify` in a filter's description.
fn describe_notice(n: &Notice) -> String {
    if n.text.is_empty() {
        t!("filters-act-notify", to = n.to)
    } else {
        t!("filters-act-notify-with", to = n.to, text = n.text)
    }
}

/// `Act::Snooze` in a filter's description, with its time zone where that
/// isn't this computer's.
fn describe_snooze(s: &Snooze) -> String {
    let days: Vec<String> = s
        .weekdays
        .iter()
        .filter_map(|d| chrono::Weekday::try_from((d + 6) % 7).ok())
        .map(|d| crate::i18n::dates::weekday(d, true))
        .collect();
    let mut time = s.time.clone();
    if !s.zone.is_empty()
        && crate::manage::backend::calendar::local_zone().as_deref() != Some(&*s.zone)
    {
        time = format!("{time} {}", s.zone);
    }
    if days.is_empty() {
        t!("filters-act-snooze", time = time)
    } else {
        t!(
            "filters-act-snooze-days",
            time = time,
            days = days.join(", ")
        )
    }
}

/// `Act::Calendar` in a filter's description, with its switches that are on.
fn describe_calendar(o: &CalendarOptions) -> String {
    let on: Vec<&str> = [
        (o.updates_only, t!("filters-act-calendar-updates-only")),
        (o.allow_public, t!("filters-act-calendar-public-events")),
        (
            o.delete_cancelled,
            t!("filters-act-calendar-delete-cancelled"),
        ),
    ]
    .into_iter()
    .filter_map(|(on, label)| on.then_some(label))
    .collect();
    if on.is_empty() {
        t!("filters-act-calendar").to_owned()
    } else {
        t!("filters-act-calendar-with", options = on.join(", "))
    }
}
