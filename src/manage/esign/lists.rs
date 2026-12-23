//! The EU's trusted lists as kept on this device: downloaded only when the
//! person asks about a signature, and then the EU's list of lists and the
//! one country's that is needed. The files are kept as they came and their
//! signatures checked whenever they are read, so nothing depends on the
//! folder being left alone.
use super::trusted_list::{LOTL_URL, List, Signers, open_lotl};
use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

/// How old a kept list may be before it's downloaded again when asked for.
const FRESH: std::time::Duration = std::time::Duration::from_secs(86_400);
/// The largest list downloaded. The largest country's is about 6 MB.
pub(super) const MAX_LIST: u64 = 32 << 20;

/// Downloads a list (at most `MAX_LIST` bytes).
pub(super) trait Fetch {
    fn list(&self, url: &str) -> Result<Vec<u8>>;
}

impl Fetch for crate::manage::smime::revocation::HttpFetcher {
    fn list(&self, url: &str) -> Result<Vec<u8>> {
        self.get_up_to(url, MAX_LIST)
    }
}

/// Lists read already, by file: reading one of several megabytes and
/// checking its signature takes a second or more.
type Read = HashMap<PathBuf, (SystemTime, u64, Arc<List>)>;
static READ: LazyLock<Mutex<Read>> = LazyLock::new(Mutex::default);

pub(super) struct Lists {
    folder: PathBuf,
    journal: Signers,
}

impl Lists {
    pub fn new(folder: PathBuf) -> Self {
        Self::with(folder, Signers::journal())
    }
    /// With other certificates in the Official Journal's place (tests).
    pub fn with(folder: PathBuf, journal: Signers) -> Self {
        Self { folder, journal }
    }
    /// `country`'s list, if there is one here that is current; with `fetch`,
    /// downloaded where it isn't, or is older than `FRESH`. An error where
    /// it can't be had, or isn't signed by who may.
    pub fn country(
        &self,
        country: &str,
        fetch: Option<&dyn Fetch>,
        now: i64,
    ) -> Result<Arc<List>, Missing> {
        // Part of a file's name; the lists name countries by two letters.
        if country.len() != 2 || !country.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(Missing);
        }
        let lotl = self.lotl(fetch, now)?;
        let (url, signers) = lotl.country(country).ok_or(Missing)?;
        let list = self.list(
            &format!("{country}.xml"),
            url,
            fetch,
            now,
            &|list| list.signed_by(&signers),
            &mut |bytes| List::open(bytes, &signers).ok(),
        )?;
        (list.territory == country).then_some(list).ok_or(Missing)
    }
    pub(super) fn lotl(&self, fetch: Option<&dyn Fetch>, now: i64) -> Result<Arc<List>, Missing> {
        let pivot = &mut |url: &str, open: &dyn Fn(&[u8]) -> Option<List>| {
            let path = self.folder.join(pivot_file(url)?);
            // Published once, and never changed.
            if let Some(kept) = std::fs::read(&path).ok().and_then(|b| open(&b)) {
                return Some(kept);
            }
            let bytes = fetch?.list(url).ok()?;
            // Kept once it is what it should be: a page saying the server
            // is busy would otherwise stay in its place.
            let list = open(&bytes)?;
            self.keep(&path, &bytes);
            Some(list)
        };
        self.list(
            "eu-lotl.xml",
            LOTL_URL,
            fetch,
            now,
            &|_| true,
            &mut |bytes| open_lotl(bytes, &self.journal, pivot).ok(),
        )
    }
    /// The list kept as `name`, or from `url`, read with `open`; one read
    /// before must still be by who `may` sign it.
    fn list(
        &self,
        name: &str,
        url: &str,
        fetch: Option<&dyn Fetch>,
        now: i64,
        may: &dyn Fn(&List) -> bool,
        open: &mut dyn FnMut(&[u8]) -> Option<List>,
    ) -> Result<Arc<List>, Missing> {
        let path = self.folder.join(name);
        let meta = std::fs::metadata(&path).ok();
        let stamp = meta
            .as_ref()
            .and_then(|m| Some((m.modified().ok()?, m.len())));
        let read = READ
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&path)
            .filter(|(at, len, list)| stamp == Some((*at, *len)) && may(list))
            .map(|(_, _, list)| list.clone());
        let kept = read.or_else(|| {
            let (at, len) = stamp.filter(|(_, len)| *len <= MAX_LIST)?;
            let list = Arc::new(open(&std::fs::read(&path).ok()?)?);
            remember(&path, at, len, &list);
            Some(list)
        });
        let fresh = stamp.is_some_and(|(at, _)| at.elapsed().is_ok_and(|age| age < FRESH));
        let current = kept.filter(|l| l.current(now));
        let Some(fetch) = fetch.filter(|_| !(fresh && current.is_some())) else {
            return current.ok_or(Missing);
        };
        let new = fetch.list(url).ok().and_then(|bytes| {
            let list = open(&bytes).filter(|l| {
                // An older list sent again could hide a withdrawal.
                l.current(now) && current.as_ref().is_none_or(|c| c.sequence <= l.sequence)
            })?;
            Some((bytes, Arc::new(list)))
        });
        match new {
            Some((bytes, list)) => {
                self.keep(&path, &bytes);
                if let Ok(meta) = std::fs::metadata(&path)
                    && let Ok(at) = meta.modified()
                {
                    remember(&path, at, meta.len(), &list);
                }
                Ok(list)
            }
            // Out of reach: what is here is still in force.
            None => current.ok_or(Missing),
        }
    }
    /// Written whole beside it, then put in its place. A list that can't be
    /// kept is downloaded again next time.
    fn keep(&self, path: &std::path::Path, bytes: &[u8]) {
        let partial = path.with_extension(format!("{}.partial", uuid::Uuid::new_v4().simple()));
        let written = std::fs::create_dir_all(&self.folder)
            .and_then(|()| std::fs::write(&partial, bytes))
            .and_then(|()| std::fs::rename(&partial, path));
        if written.is_err() {
            let _ = std::fs::remove_file(&partial);
        }
    }
}

fn remember(path: &std::path::Path, at: SystemTime, len: u64, list: &Arc<List>) {
    READ.lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(path.to_owned(), (at, len, list.clone()));
}

/// There is no list to go by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Missing;

/// What a pivot's file is kept as: the name its address ends in.
fn pivot_file(url: &str) -> Option<&str> {
    let name = url.rsplit('/').next()?;
    let plain = name.len() <= 64
        && name.starts_with("eu-lotl-pivot-")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'));
    plain.then_some(name)
}
