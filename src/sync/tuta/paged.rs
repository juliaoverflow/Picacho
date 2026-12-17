//! Reading and making list elements in bounded steps. The library's
//! `load_all` reads a whole list before anything can be left out; these
//! read a page at a time (§5.1) and stop at the most wanted, and make many
//! elements a request at a time (§5.3) rather than one each.
use super::TutaError;
use safe_email_bridge::entities::EntityClient;
use safe_email_bridge::entity::Entity;
use safe_email_bridge::entity::codec::{Decrypted, encrypt_instance};
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::model::{TypeModel, ValueType};

/// The most elements Tuta answers a range read with.
const PAGE: usize = 1000;

/// How many to ask for next: what's left of `most`, at most a page.
pub(super) fn next_count(read: usize, most: usize) -> usize {
    most.saturating_sub(read).min(PAGE)
}

/// The first `most` elements of list `list` (oldest first), each with its
/// wire form and as decrypted.
pub(super) async fn read_up_to(
    entities: &EntityClient,
    model: &TypeModel,
    list: &str,
    most: usize,
) -> Result<Vec<(Entity, Decrypted)>, TutaError> {
    let custom = model
        .system()
        .id
        .and_then(|a| model.value(a))
        .is_some_and(|v| v.value_type == ValueType::CustomId);
    let mut start = if custom {
        safe_email_bridge::ids::CUSTOM_MIN_ID
    } else {
        safe_email_bridge::ids::GENERATED_MIN_ID
    }
    .to_owned();
    let mut out = Vec::new();
    loop {
        let count = next_count(out.len(), most);
        if count == 0 {
            return Ok(out);
        }
        let page = entities
            .rest()
            .load_range(model, list, &start, count, false)
            .await?;
        let full = page.len() == count;
        let last = page
            .last()
            .and_then(|e| e.id_tuple(model))
            .map(|t| t.element_id);
        for wire in page.into_iter().take(count) {
            let d = entities.decrypt(model, &wire).await?;
            out.push((wire, d));
        }
        match last {
            Some(id) if full && id != start => start = id,
            _ => return Ok(out),
        }
    }
}

/// Makes elements `plain` in list `list`, owned by `group`, a hundred a
/// request; returns their ids, in order.
pub(super) async fn create_all(
    entities: &EntityClient,
    model: &TypeModel,
    list: &str,
    group: &str,
    plain: Vec<Entity>,
) -> Result<Vec<IdTuple>, TutaError> {
    let mut wires = Vec::with_capacity(plain.len());
    // A second copy of each under a key of its own: what's sent again one
    // at a time where Tuta refused a batch (§5.3 asks for a new session
    // key then, and the library's callback can't make one, being
    // synchronous). Small elements, at most `MAX_ENTRIES` of them.
    let mut fresh = Vec::with_capacity(plain.len());
    for p in plain {
        for out in [&mut wires, &mut fresh] {
            let mut p = p.clone();
            let key = entities.new_instance_key(model, &mut p, group).await?;
            out.push(encrypt_instance(entities.models(), model, &p, Some(&key))?);
        }
    }
    let again = |i: usize| {
        fresh
            .get(i)
            .cloned()
            .ok_or_else(|| TutaError::Malformed("no such element".into()))
    };
    let ids = entities
        .rest()
        .create_multiple(model, list, &wires, &again)
        .await?;
    ids.into_iter()
        .map(|id| {
            id.map(|id| IdTuple::new(list, id))
                .ok_or_else(|| TutaError::Malformed("create returned no ID".into()))
        })
        .collect()
}

#[cfg(test)]
#[path = "paged_tests.rs"]
mod tests;
