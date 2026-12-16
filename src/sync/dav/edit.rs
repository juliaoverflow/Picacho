//! What an editor does with one resource besides writing it, alike for a
//! calendar's events, tasks and journal entries (CalDAV) and an address
//! book's cards (CardDAV): locking it while it's edited (WebDAV class 2,
//! RFC 4918 §9.10–§9.11), showing it in another collection of the same
//! server too (BIND, RFC 5842 §4) or taking it out of one (UNBIND, §5),
//! and copying it to another collection (COPY, RFC 4918 §9.8).
//!
//! A lock taken here is kept by `locks`, so every request to the resource
//! submits it. A server's compliance classes (its DAV header) are asked
//! once per server in a run (`classes`).
use super::{Answered, Busy, Changed, Client, Forbidden, Lock, Locked, NotFound, locks};
use anyhow::{Context, Result, bail, ensure};

/// What a collection's server lets an editor do besides saving.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditSupport {
    /// Lock what's edited (RFC 4918 §18.2, class 2).
    pub locks: bool,
    /// Show it in more than one collection (RFC 5842 §8.1, BIND).
    pub binds: bool,
}

/// What locking a resource while it's edited came to (`lock`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Locking {
    /// Held here: requests to it submit the lock (`locks`).
    Held(Lock),
    /// Someone else holds a lock on it.
    Taken,
    /// The server doesn't lock it.
    Unsupported,
}

/// The compliance classes of the server at `url` (its DAV header), asked
/// once per server in a run; `None` where it couldn't be asked (asked
/// again next time).
pub fn classes(c: &Client, url: &url::Url) -> Option<Vec<String>> {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    /// The most servers remembered: past them, all are asked again.
    const MOST: usize = 64;
    static KNOWN: LazyLock<Mutex<HashMap<String, Vec<String>>>> = LazyLock::new(Default::default);
    let origin = url.origin().ascii_serialization();
    if let Some(known) = KNOWN.lock().unwrap_or_else(|e| e.into_inner()).get(&origin) {
        return Some(known.clone());
    }
    let found = c.compliance(url).ok()?;
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if known.len() >= MOST {
        known.clear();
    }
    known.insert(origin, found.clone());
    Some(found)
}

/// Whether the server at `url` binds (RFC 5842 §8.1).
pub fn binds(c: &Client, url: &url::Url) -> bool {
    classes(c, url).is_some_and(|k| k.iter().any(|c| c == "bind"))
}

/// What the server of `collection` lets an editor do (`EditSupport`).
pub fn edit_support(c: &Client, collection: &str) -> Result<EditSupport> {
    let at = url::Url::parse(collection)?;
    let found = classes(c, &at).with_context(|| {
        t!(
            "sync-dav-couldnt-reach",
            host = at.host_str().unwrap_or(t!("sync-dav-the-server"))
        )
    })?;
    Ok(EditSupport {
        locks: found.iter().any(|k| k == "2"),
        binds: found.iter().any(|k| k == "bind"),
    })
}

/// Locks the resource at `href` for writing while it's edited (RFC 4918
/// §9.10) for `seconds`, `owner` telling other clients who holds it; once
/// held, every request to it here submits the lock.
pub fn lock(c: &Client, href: &str, owner: &str, seconds: u32) -> Result<Locking> {
    let at = url::Url::parse(href)?;
    match c.lock(&at, owner, seconds) {
        Ok(lock) => {
            locks::hold(&at, &lock.token);
            Ok(Locking::Held(lock))
        }
        Err(e) if e.is::<Locked>() => Ok(Locking::Taken),
        // RFC 4918 §9.10: a resource that can't be locked.
        Err(e)
            if e.downcast_ref::<Answered>()
                .is_some_and(|a| matches!(a.status().as_u16(), 405 | 501)) =>
        {
            Ok(Locking::Unsupported)
        }
        Err(e) => Err(e),
    }
}

/// Keeps the lock `token` on the resource at `href` for `seconds` more,
/// returning how long the server keeps it. A lock the server no longer
/// has (`lock_lost`) is no longer submitted.
pub fn refresh_lock(c: &Client, href: &str, token: &str, seconds: u32) -> Result<Option<u32>> {
    let at = url::Url::parse(href)?;
    c.refresh_lock(&at, token, seconds).inspect_err(|e| {
        if lock_lost(e) {
            locks::forget(&at, token);
        }
    })
}

/// Whether a lock's refresh failing says the server answered (it no longer
/// has the lock), rather than that it couldn't be reached now or was busy
/// (the lock may still be there, and is still submitted).
pub fn lock_lost(e: &anyhow::Error) -> bool {
    e.downcast_ref::<reqwest::Error>().is_none() && !e.is::<Busy>()
}

/// Releases the lock `token` on the resource at `href` (RFC 4918 §9.11),
/// which requests here stop submitting first. One the server no longer
/// has is released already.
pub fn unlock(c: &Client, href: &str, token: &str) -> Result<()> {
    let at = url::Url::parse(href)?;
    locks::forget(&at, token);
    match c.unlock(&at, token) {
        Ok(()) => Ok(()),
        Err(e)
            if e.is::<NotFound>()
                || e.downcast_ref::<Answered>()
                    .is_some_and(|a| a.status().as_u16() == 409) =>
        {
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// Where a resource is listed after a change: its address, ETag and
/// (CalDAV scheduling's) Schedule-Tag; either tag empty where the server
/// didn't say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    pub href: String,
    pub etag: String,
    pub schedule_tag: String,
}

/// `href` and `collection` on one server, over http(s).
fn same_server(href: &url::Url, collection: &url::Url) -> Result<()> {
    ensure!(
        matches!(collection.scheme(), "https" | "http") && href.origin() == collection.origin(),
        t!("sync-dav-a-copy-or-move-stays-on")
    );
    Ok(())
}

/// Shows the resource at `href` in `collection` too, on the same server
/// (BIND, RFC 5842 §4): the same resource in both, so a change in one is
/// the other's; nothing is copied. `refused`: what to say where the server
/// doesn't bind (§8.1). Returns it as listed there.
pub fn bind(c: &Client, href: &str, collection: &str, refused: &str) -> Result<Listed> {
    let from = url::Url::parse(href)?;
    let to = url::Url::parse(collection)?;
    same_server(&from, &to)?;
    let segment = super::last_segment(&from)?;
    let bound = c.bind(&to, &segment, &from).map_err(|e| {
        if e.downcast_ref::<Answered>()
            .is_some_and(|a| matches!(a.status().as_u16(), 405 | 501))
        {
            anyhow::anyhow!(refused.to_owned())
        } else {
            e
        }
    })?;
    let (etag, schedule_tag) = c.etag_of(&bound).unwrap_or_default();
    Ok(Listed {
        href: bound.to_string(),
        etag,
        schedule_tag,
    })
}

/// Takes the resource at `href` out of `collection` alone (UNBIND, RFC
/// 5842 §5), where it is in others too: the resource stays in those.
/// `href` must be `collection`'s member, by its name there (else
/// `misplaced` is said).
pub fn unbind(c: &Client, href: &str, collection: &str, misplaced: &str) -> Result<()> {
    let at = url::Url::parse(href)?;
    let from = url::Url::parse(collection)?;
    let segment = super::last_segment(&at)?;
    let decoded = |path: &str| {
        percent_encoding::percent_decode_str(path.trim_end_matches('/'))
            .decode_utf8_lossy()
            .into_owned()
    };
    let parent = at.path().rsplit_once('/').map(|(p, _)| decoded(p));
    ensure!(
        at.origin() == from.origin() && parent == Some(decoded(from.path())),
        misplaced.to_owned()
    );
    match c.unbind(&from, &segment) {
        Err(e) if e.is::<NotFound>() => Ok(()),
        done => done,
    }
}

/// Whether two listings of a resource (their ETags) look like bindings of
/// one resource without asking the server: the same strong ETag, which
/// separate copies (another resource each) don't share.
pub fn same_version(a: &str, b: &str) -> bool {
    !a.is_empty() && !a.starts_with("W/") && a == b
}

/// Which of `others` (href, ETag: listings of the same UID in other
/// collections) are bindings of `first`'s resource (RFC 5842), rather than
/// separate copies: by `resource-id` (§3.1) where the server binds and
/// says, else by `same_version`. A server that doesn't bind has none.
pub fn bindings(c: &Client, first: (&str, &str), others: &[(&str, &str)]) -> Vec<bool> {
    if others.is_empty() {
        return Vec::new();
    }
    let by_version = || {
        others
            .iter()
            .map(|(_, etag)| same_version(first.1, etag))
            .collect()
    };
    let Ok(at) = url::Url::parse(first.0) else {
        return by_version();
    };
    match classes(c, &at) {
        Some(k) if !k.iter().any(|c| c == "bind") => return vec![false; others.len()],
        None => return by_version(),
        Some(_) => {}
    }
    let id = |href: &str| {
        url::Url::parse(href)
            .ok()
            .filter(|u| u.origin() == at.origin())
            .and_then(|u| c.resource_id(&u).ok().flatten())
    };
    let Some(mine) = id(first.0) else {
        return by_version();
    };
    others
        .iter()
        .map(|(href, etag)| match id(href) {
            Some(theirs) => theirs == mine,
            None => same_version(first.1, etag),
        })
        .collect()
}

/// The most names tried for a copy whose own name is taken there.
const MOST_COPY_NAMES: usize = 3;

/// Copies the resource at `href`, as it is now, into `collection` on the
/// same server (COPY, RFC 4918 §9.8): a resource of its own there,
/// which changes apart from the original. By its own name, else (taken
/// there) a new one ending in `extension` (`.ics`, `.vcf`); never over
/// what's there (`Overwrite: F`). A collection that has an item with its
/// UID already refuses it (RFC 4791 §5.3.2.1, RFC 6352 §6.3.2.1
/// `no-uid-conflict`). Returns it as listed there.
pub fn copy(c: &Client, href: &str, collection: &str, extension: &str) -> Result<Listed> {
    let from = url::Url::parse(href)?;
    let mut to_collection = url::Url::parse(collection)?;
    same_server(&from, &to_collection)?;
    if !to_collection.path().ends_with('/') {
        to_collection.set_path(&format!("{}/", to_collection.path()));
    }
    let own = super::last_segment(&from)?;
    for attempt in 0..MOST_COPY_NAMES {
        let name = if attempt == 0 {
            own.clone()
        } else {
            format!("{}{extension}", uuid::Uuid::new_v4())
        };
        let to = super::bind::member_url(&to_collection, &name)?;
        // Without If-Match: a 412 says only that the name is taken.
        match c.transfer(&from, &to, "", true) {
            Ok(tag) => {
                let (tag, schedule_tag) = if tag.is_empty() {
                    c.etag_of(&to).unwrap_or_default()
                } else {
                    (tag, String::new())
                };
                return Ok(Listed {
                    href: to.to_string(),
                    etag: tag,
                    schedule_tag,
                });
            }
            // §9.8.4: `Overwrite: F` and something is there by that name.
            Err(e) if e.is::<Changed>() && attempt + 1 < MOST_COPY_NAMES => {}
            Err(e) => {
                if let Some(Forbidden(body)) = e.downcast_ref::<Forbidden>()
                    && body.contains("no-uid-conflict")
                {
                    bail!(t!("sync-dav-edit-that-collection-has-it-already"));
                }
                return Err(e);
            }
        }
    }
    bail!(t!("sync-dav-something-already-has-that-name"))
}

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;
