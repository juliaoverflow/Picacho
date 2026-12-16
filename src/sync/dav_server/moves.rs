//! COPY and MOVE (RFC 4918 §9.8, §9.9) of items, within a collection or
//! to another of their kind; and bindings (RFC 5842): BIND puts an item in
//! another collection too, the same item by either path; UNBIND takes one
//! path away (the item goes with its last); REBIND moves a path.
//! Collections aren't copied, moved or bound: they're the accounts'.
//! Each item's `resource-id` and `parent-set` say what it is and where.
use super::*;
use locks::Change;

/// Why a collection isn't copied, moved or bound.
fn items_only() -> Response {
    Response::text(403, t!("sync-dav-server-items-only"))
}

/// COPY or MOVE of an item to `Destination`.
pub(super) fn copy_or_move(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Item(kind, from, name) = *t else {
        return Ok(items_only());
    };
    let Some(dest) = r.destination.as_deref().filter(|d| !d.trim().is_empty()) else {
        return Ok(Response::status(400));
    };
    if !same_server(dest, r) {
        return Ok(Response::status(502));
    }
    let dest = path_of(dest);
    let (to, to_name) = match target(&dest) {
        Target::Item(k, to, to_name) if k == kind => (to, to_name),
        Target::Item(..) => return Ok(Response::text(403, t!("sync-dav-server-wrong-kind"))),
        Target::Collection(..) | Target::Home(_) => return Ok(items_only()),
        _ => return Ok(Response::status(409)),
    };
    let moving = r.method == "MOVE";
    transfer(repo, r, t, moving, kind, (from, name), (to, to_name), 204)
}

/// Whether a `Destination` is on this server: a path, or a URL naming
/// the host the request did (or loopback).
fn same_server(dest: &str, r: &Request) -> bool {
    let Some((_, rest)) = dest.trim().split_once("://") else {
        return true;
    };
    let authority = rest
        .split('/')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if r.host
        .as_deref()
        .is_some_and(|h| h.trim().eq_ignore_ascii_case(&authority))
    {
        return true;
    }
    let host = match authority.rsplit_once(':') {
        Some((h, p)) if !h.ends_with(':') && p.chars().all(|c| c.is_ascii_digit()) => h,
        _ => authority.as_str(),
    };
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
}

/// An item copied or moved from `(from, name)` to `(to, to_name)`, answered
/// 201 where nothing was there, else `replaced`.
#[allow(clippy::too_many_arguments)]
fn transfer(
    repo: &dyn Repository,
    r: &Request,
    t: &Target,
    moving: bool,
    kind: Kind,
    (from, name): (&str, &str),
    (to, to_name): (&str, &str),
    replaced: u16,
) -> Result<Response> {
    let Some(source) = collection(repo, kind, from)? else {
        return Ok(Response::status(404));
    };
    let Some((_, text)) = repo.read(from, name)? else {
        return Ok(Response::status(404));
    };
    let Some(target_c) = collection(repo, kind, to)? else {
        return Ok(Response::status(409));
    };
    if !target_c.writable || moving && !source.writable {
        return Ok(Response::text(403, t!("sync-dav-server-read-only")));
    }
    if from == to && name == to_name {
        return Ok(Response::status(403));
    }
    let exists = repo.read(to, to_name)?.is_some();
    if exists && !r.overwrites() {
        return Ok(Response::status(412));
    }
    let source_path = item_path(kind, from, name);
    let target_path = item_path(kind, to, to_name);
    let mut changes = vec![Change::Member(
        collection_path(kind, to),
        target_path.clone(),
    )];
    if moving {
        changes.push(Change::Member(
            collection_path(kind, from),
            source_path.clone(),
        ));
    }
    if let Some(refusal) = locks::guard(repo, r, t, &changes)? {
        return Ok(refusal);
    }
    let dead = repo.dead_props(from, Some(name))?;
    // RFC 4918 §9.8.4: what's there goes first.
    if exists {
        repo.remove(to, to_name, None)?;
    }
    if moving {
        repo.relocate(from, name, to, to_name, &Condition::New)?;
        repo.locks().release_under(&source_path);
    } else {
        let text = post::copied_attachments(repo, r, &text, to, to_name)?;
        repo.write_copy(from, to, to_name, &text, &Condition::New)?;
    }
    if !dead.is_empty() {
        repo.set_dead_props(to, Some(to_name), dead)?;
    }
    let status = if exists { replaced } else { 201 };
    Ok(Response::status(status).header("Location", target_path))
}

/// The `segment` and `href` of a BIND, UNBIND or REBIND body named `root`.
fn bind_body(r: &Request, root: &str) -> Result<(String, Option<String>), Response> {
    let doc = xml_body(r)?;
    let el = doc.root_element();
    if !el.has_tag_name((DAV, root)) {
        return Err(Response::status(400));
    }
    let text = |name: &str| {
        el.children()
            .find(|n| n.has_tag_name((DAV, name)))
            .and_then(|n| n.text())
            .map(|t| t.trim().to_owned())
    };
    let segment = text("segment").ok_or_else(|| Response::status(400))?;
    let href = text("href");
    if href.as_ref().is_some_and(|h| h.len() > MAX_TOKEN) {
        return Err(Response::status(400));
    }
    Ok((segment, href))
}

/// The item an href names, as (collection, name) of `kind`.
fn source_of(href: &str, kind: Kind) -> Result<(String, String), Response> {
    let path = path_of(href);
    match target(&path) {
        Target::Item(k, id, name) if k == kind => Ok((id.to_owned(), name.to_owned())),
        Target::Item(..) | Target::Collection(..) | Target::Home(_) => {
            Err(refused(403, "<d:binding-allowed/>"))
        }
        _ => Err(refused(403, "<d:bind-source-exists/>")),
    }
}

/// BIND (RFC 5842 §4): the item at `href` bound in this collection as
/// `segment` too.
pub(super) fn bind(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Collection(kind, to) = *t else {
        return Ok(items_only());
    };
    let (segment, href) = match bind_body(r, "bind") {
        Ok(b) => b,
        Err(refusal) => return Ok(refusal),
    };
    if !item_name_ok(&segment, kind) {
        return Ok(refused(403, "<d:name-allowed/>"));
    }
    let Some(href) = href else {
        return Ok(Response::status(400));
    };
    let (from, from_name) = match source_of(&href, kind) {
        Ok(s) => s,
        Err(refusal) => return Ok(refusal),
    };
    let Some(target_c) = collection(repo, kind, to)? else {
        return Ok(Response::status(404));
    };
    if collection(repo, kind, &from)?.is_none() || repo.read(&from, &from_name)?.is_none() {
        return Ok(refused(403, "<d:bind-source-exists/>"));
    }
    if !target_c.writable {
        return Ok(Response::text(403, t!("sync-dav-server-read-only")));
    }
    if from == to {
        return Ok(refused(403, "<d:binding-allowed/>"));
    }
    let exists = repo.read(to, &segment)?.is_some();
    if exists && !r.overwrites() {
        return Ok(refused(412, "<d:can-overwrite/>"));
    }
    let path = item_path(kind, to, &segment);
    let change = Change::Member(collection_path(kind, to), path.clone());
    if let Some(refusal) = locks::guard(repo, r, t, &[change])? {
        return Ok(refusal);
    }
    if exists {
        repo.remove(to, &segment, None)?;
    }
    repo.bind(to, &segment, &from, &from_name)?;
    Ok(Response::status(if exists { 200 } else { 201 }).header("Location", path))
}

/// UNBIND (RFC 5842 §5): `segment` taken out of this collection.
pub(super) fn unbind(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Collection(kind, id) = *t else {
        return Ok(items_only());
    };
    let (segment, _) = match bind_body(r, "unbind") {
        Ok(b) => b,
        Err(refusal) => return Ok(refusal),
    };
    if !item_name_ok(&segment, kind) {
        return Ok(Response::status(404));
    }
    let Some(c) = collection(repo, kind, id)? else {
        return Ok(Response::status(404));
    };
    if repo.read(id, &segment)?.is_none() {
        return Ok(Response::status(404));
    }
    if !c.writable {
        return Ok(Response::text(403, t!("sync-dav-server-read-only")));
    }
    let path = item_path(kind, id, &segment);
    let change = Change::Member(collection_path(kind, id), path.clone());
    if let Some(refusal) = locks::guard(repo, r, t, &[change])? {
        return Ok(refusal);
    }
    repo.remove(id, &segment, None)?;
    repo.locks().release_under(&path);
    Ok(Response::status(200))
}

/// REBIND (RFC 5842 §6): the item at `href` moved here as `segment`.
pub(super) fn rebind(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Collection(kind, to) = *t else {
        return Ok(items_only());
    };
    let (segment, href) = match bind_body(r, "rebind") {
        Ok(b) => b,
        Err(refusal) => return Ok(refusal),
    };
    if !item_name_ok(&segment, kind) {
        return Ok(refused(403, "<d:name-allowed/>"));
    }
    let Some(href) = href else {
        return Ok(Response::status(400));
    };
    let (from, from_name) = match source_of(&href, kind) {
        Ok(s) => s,
        Err(refusal) => return Ok(refusal),
    };
    if collection(repo, kind, &from)?.is_none() || repo.read(&from, &from_name)?.is_none() {
        return Ok(refused(403, "<d:rebind-source-exists/>"));
    }
    transfer(
        repo,
        r,
        t,
        true,
        kind,
        (&from, &from_name),
        (to, &segment),
        200,
    )
}

/// A resource id (RFC 5842 §3.1) made from what names it.
pub(super) fn resource_id(what: &str) -> String {
    use sha2::Digest;
    let hash: [u8; 32] = sha2::Sha256::digest(what.as_bytes()).into();
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&hash[..16]);
    format!(
        "urn:uuid:{}",
        uuid::Builder::from_sha1_bytes(bytes).into_uuid()
    )
}

/// `resource-id` and `parent-set` of collections and items.
pub(super) fn value(
    repo: &dyn Repository,
    path: &str,
    resource: &Resource,
    p: &Prop,
) -> Option<String> {
    if !p.is(DAV, "resource-id") && !p.is(DAV, "parent-set") {
        return None;
    }
    let (id, parents) = match (resource, target(path)) {
        (Resource::Item(..), Target::Item(kind, c, name)) => {
            match repo.bound(c, name).ok().flatten() {
                Some(b) => (
                    b.resource_id,
                    b.parents
                        .into_iter()
                        .map(|(c, n)| (collection_path(kind, &c), n))
                        .collect(),
                ),
                None => (
                    resource_id(path),
                    vec![(collection_path(kind, c), name.to_owned())],
                ),
            }
        }
        (Resource::Collection(..), Target::Collection(kind, c)) => (
            resource_id(path),
            vec![(kind.home().to_owned(), c.to_owned())],
        ),
        _ => return None,
    };
    if p.is(DAV, "resource-id") {
        return Some(format!(
            "<d:resource-id><d:href>{}</d:href></d:resource-id>",
            escape(&id)
        ));
    }
    let mut out = String::from("<d:parent-set>");
    for (parent, segment) in parents {
        let _ = write!(
            out,
            "<d:parent><d:href>{}</d:href><d:segment>{}</d:segment></d:parent>",
            href(&parent),
            escape(&segment)
        );
    }
    out.push_str("</d:parent-set>");
    Some(out)
}

#[cfg(test)]
#[path = "moves_tests.rs"]
mod tests;
