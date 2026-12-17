//! Writes sent only while what they change is as it was read (RFC 8620
//! §5.3: `ifInState`). A write refused with `stateMismatch` asks what
//! changed since (`Foo/changes`, else the objects themselves): where what
//! it changes didn't, it goes again from the newer state; where it did,
//! it fails with `StateConflict` rather than overwrite what changed.
use super::*;
use std::collections::HashSet;

/// The most times a refused write is sent again from a newer state: a
/// busy account can keep moving on, and past this the write gives way.
const MAX_STATE_RETRIES: usize = 3;
/// The most pages of `Foo/changes` read to tell whether a refused write's
/// objects changed; past that they are read themselves.
const MAX_CHANGE_PAGES: usize = 10;
/// The most ids of one kind gathered from `Foo/changes`: past that they
/// are read themselves, so a long history can't fill memory.
const MAX_CHANGED_IDS: usize = 50_000;

/// A write refused because what it changes changed on the server since
/// it was read (`ifInState`, RFC 8620 §5.3): read it again rather than
/// overwrite that change.
#[derive(Debug)]
pub struct StateConflict;
impl std::fmt::Display for StateConflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("sync-jmap-it-changed-on-the-server-meanwhile"))
    }
}
impl std::error::Error for StateConflict {}

/// Whether a /set was refused for its `ifInState` (RFC 8620 §5.3).
pub(super) fn state_mismatch(e: &anyhow::Error) -> bool {
    e.downcast_ref::<MethodError>()
        .is_some_and(|m| m.is("stateMismatch"))
}

/// What changed in a data type since a state, for a write refused by its
/// `ifInState`: the state now, and the ids created or updated and those
/// destroyed, where the server could say.
#[derive(Clone, Debug, Default)]
pub(super) struct ChangedSince {
    pub state: String,
    pub ids: Option<(HashSet<String>, HashSet<String>)>,
}
impl ChangedSince {
    /// Of `ids`, those that changed or went (all, where unknown).
    pub fn touched<'a>(&self, ids: impl IntoIterator<Item = &'a String>) -> Vec<String> {
        ids.into_iter()
            .filter(|id| {
                self.ids
                    .as_ref()
                    .is_none_or(|(changed, gone)| changed.contains(*id) || gone.contains(*id))
            })
            .cloned()
            .collect()
    }
    /// Whether nothing of the type changed (as far as the server said).
    pub fn nothing(&self) -> bool {
        self.ids
            .as_ref()
            .is_some_and(|(changed, gone)| changed.is_empty() && gone.is_empty())
    }
}

/// What a write refused by `ifInState` does after looking at what changed.
pub(super) enum Recheck {
    /// Sent again from the newer state (its arguments perhaps narrowed).
    Again,
    /// What it changes changed: refused (`StateConflict`).
    Conflict,
}

impl Session {
    /// The state last read for `kind` where it is shown (`note_state`).
    pub(super) fn known_state(&self, kind: &str) -> Option<String> {
        self.seen_states
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(kind)
            .filter(|s| !s.is_empty())
            .cloned()
    }
    /// Notes the state `kind` was read in for what is shown of it, which
    /// later writes of it are conditional on.
    pub(super) fn note_state(&self, kind: &str, state: &str) {
        if state.is_empty() || state.len() > 1024 {
            return;
        }
        self.seen_states
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(kind.to_owned(), state.to_owned());
    }
    /// What changed in `kind` since `state` (`Foo/changes`, a page at a
    /// time); where the server can't say, the state now alone (`Foo/get`
    /// of no ids).
    pub(super) fn changed_since(&self, kind: &str, state: &str) -> Result<ChangedSince> {
        let mut changed = HashSet::new();
        let mut gone = HashSet::new();
        let mut since = state.to_owned();
        let method = format!("{kind}/changes");
        for _ in 0..MAX_CHANGE_PAGES {
            let v = match self.one(
                &method,
                json!({ "accountId": self.account_id, "sinceState": since, "maxChanges": 500 }),
            ) {
                Ok(v) => v,
                Err(e) if must_resync(&e) => break,
                Err(e) => return Err(e),
            };
            let ids = |key: &str| -> Vec<String> {
                v[key]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|i| i.as_str().map(str::to_owned))
                    .collect()
            };
            changed.extend(ids("created"));
            changed.extend(ids("updated"));
            gone.extend(ids("destroyed"));
            let Some(next) = v["newState"].as_str().filter(|s| !s.is_empty()) else {
                break;
            };
            since = next.to_owned();
            if changed.len() + gone.len() > MAX_CHANGED_IDS {
                break;
            }
            if !v["hasMoreChanges"].as_bool().unwrap_or(false) {
                return Ok(ChangedSince {
                    state: since,
                    ids: Some((changed, gone)),
                });
            }
        }
        let v = self.one(
            &format!("{kind}/get"),
            json!({ "accountId": self.account_id, "ids": [] }),
        )?;
        Ok(ChangedSince {
            state: v["state"].as_str().unwrap_or_default().to_owned(),
            ids: None,
        })
    }
    /// A /set (`method` with `args`) sent only while its type is in
    /// `state` (`ifInState`; sent plainly where no state is known). When
    /// refused for that, `recheck` looks at what changed since and says
    /// whether it goes again, from the newer state. The response's
    /// arguments.
    pub(super) fn set_in_state(
        &self,
        method: &str,
        mut args: Value,
        state: Option<String>,
        recheck: &mut dyn FnMut(&ChangedSince, &mut Value) -> Result<Recheck>,
    ) -> Result<Value> {
        let kind = method.split('/').next().unwrap_or_default();
        let mut state = state.filter(|s| !s.is_empty());
        let mut tries = 0;
        loop {
            if let Some(fields) = args.as_object_mut() {
                match &state {
                    Some(s) => fields.insert("ifInState".into(), json!(s)),
                    None => fields.remove("ifInState"),
                };
            }
            let err = match self.one(method, args.clone()) {
                Ok(v) => return Ok(v),
                Err(e) => e,
            };
            let Some(old) = state.take().filter(|_| state_mismatch(&err)) else {
                return Err(err);
            };
            tries += 1;
            if tries > MAX_STATE_RETRIES {
                bail!(StateConflict);
            }
            let since = self.changed_since(kind, &old)?;
            match recheck(&since, &mut args)? {
                Recheck::Again if !since.state.is_empty() => state = Some(since.state),
                Recheck::Again => {}
                Recheck::Conflict => bail!(StateConflict),
            }
        }
    }
    /// For a message write without a state the messages were seen in:
    /// the Email state now, read before the messages are looked at again
    /// (`recheck_emails` as for a refused write, as if anything might have
    /// changed), so the write is conditional on what was checked. A
    /// message moved since it was seen is a `StateConflict` (or, deleted,
    /// left out of `args`). `None` where the server gives no state.
    pub(super) fn precheck_emails(
        &self,
        args: &mut Value,
        key: &str,
        expected: &HashMap<String, String>,
    ) -> Result<Option<String>> {
        let state = self.state()?;
        if state.is_empty() {
            return Ok(None);
        }
        let since = ChangedSince {
            state: state.clone(),
            ids: None,
        };
        match self.recheck_emails(&since, args, key, expected)? {
            Recheck::Again => Ok(Some(state)),
            Recheck::Conflict => bail!(StateConflict),
        }
    }
    /// Looks again at messages a refused Email/set (`key`: `update` or
    /// `destroy`) changes, by `expected` (each message's mailbox where it
    /// was seen): one gone is left out; one moved elsewhere since is a
    /// conflict for a change replacing its mailboxes or keywords whole,
    /// and left out of a deletion (it isn't where it was deleted from).
    /// Changes of single keywords or mailboxes still hold as they are.
    pub(super) fn recheck_emails(
        &self,
        since: &ChangedSince,
        args: &mut Value,
        key: &str,
        expected: &HashMap<String, String>,
    ) -> Result<Recheck> {
        let destroying = key == "destroy";
        let touched: Vec<String> = if destroying {
            args[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i.as_str().map(str::to_owned))
                .collect()
        } else {
            args[key]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(id, _)| id.clone())
                .collect()
        };
        let suspects = since.touched(&touched);
        if suspects.is_empty() {
            return Ok(Recheck::Again);
        }
        let whole = |id: &str| {
            destroying
                || args[key][id]
                    .as_object()
                    .is_some_and(|p| p.keys().any(|k| !k.contains('/')))
        };
        let to_check: Vec<String> = suspects.iter().filter(|id| whole(id)).cloned().collect();
        let mut places: HashMap<String, HashSet<String>> = HashMap::new();
        for chunk in to_check.chunks(self.max_get()) {
            let v = self.one(
                "Email/get",
                json!({ "accountId": self.account_id, "ids": chunk, "properties": ["id", "mailboxIds"] }),
            )?;
            for e in v["list"].as_array().into_iter().flatten() {
                if let Some(id) = e["id"].as_str() {
                    places.insert(
                        id.to_owned(),
                        e["mailboxIds"]
                            .as_object()
                            .into_iter()
                            .flatten()
                            .filter(|(_, on)| on.as_bool() == Some(true))
                            .map(|(m, _)| m.clone())
                            .collect(),
                    );
                }
            }
        }
        let gone_before = |id: &str| {
            since
                .ids
                .as_ref()
                .is_some_and(|(_, gone)| gone.contains(id))
        };
        let mut drop: HashSet<String> = HashSet::new();
        for id in &suspects {
            if !whole(id) {
                if gone_before(id) {
                    drop.insert(id.clone());
                }
                continue;
            }
            let Some(now) = places.get(id) else {
                drop.insert(id.clone());
                continue;
            };
            let still = expected.get(id).is_some_and(|m| now.contains(m))
                && args[key][id.as_str()]
                    .as_object()
                    .is_none_or(|p| !p.contains_key("keywords"));
            match (still, destroying) {
                (true, _) => {}
                (false, true) => {
                    drop.insert(id.clone());
                }
                (false, false) => return Ok(Recheck::Conflict),
            }
        }
        if destroying {
            if let Some(list) = args[key].as_array_mut() {
                list.retain(|i| i.as_str().is_none_or(|i| !drop.contains(i)));
            }
        } else if let Some(map) = args[key].as_object_mut() {
            map.retain(|id, _| !drop.contains(id));
        }
        Ok(Recheck::Again)
    }
}

#[cfg(test)]
#[path = "states_tests.rs"]
mod tests;
