//! Which files of a message a removal means, and that a detached one is
//! safe on disk: what Delete and Detach Attachment check for mail
//! (`detach`) and Local Folders alike, before `sync::mime::removal` takes
//! anything out.
//!
//! A file is picked from a listing, which may be out of date: another
//! removal may have rewritten the message since, and numbered its files
//! anew. So it's looked for in the source as it is now, and gone on with
//! by what it holds. A listing that can't be told to be of this source is
//! refused, never guessed at by a name.
use super::*;
use crate::sync::mime::removal::{Hash, Pick, contents};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// A file picked, as the source lists it now, and what it holds.
#[derive(Clone, Debug)]
pub(super) struct Found {
    pub(super) attachment: Attachment,
    pub(super) holds: Hash,
}

/// How many rewritten messages' listings are kept.
const PAST: usize = 64;

/// What messages rewritten in place listed before, with what each file
/// held: a file picked from there is found by that.
struct Past {
    key: String,
    files: Vec<Found>,
}
static REWRITTEN: LazyLock<Mutex<VecDeque<Past>>> = LazyLock::new(Mutex::default);

fn changed() -> anyhow::Error {
    anyhow::anyhow!(t!("manage-detach-message-changed"))
}

fn same(a: &Attachment, b: &Attachment) -> bool {
    a.part == b.part && a.name == b.name && a.size == b.size && a.mime == b.mime
}

/// The files `now`, a message read from `plain`, lists, with what each
/// holds. Those inside a language version have nothing to go by.
pub(super) fn files(now: &Mail, plain: &[u8]) -> Result<Vec<(Attachment, Option<Hash>)>> {
    let held = contents(&mailparse::parse_mail(plain)?);
    Ok(now
        .attachments()
        .iter()
        .map(|x| (x.clone(), held.get(&x.part).copied()))
        .collect())
}

/// The files `picked` (none: all) from the listing `listed` of message
/// `key`, in its source as it is now (`now`, read from `plain`).
pub(super) fn find(
    key: &str,
    now: &Mail,
    plain: &[u8],
    listed: &[Attachment],
    picked: &[Attachment],
) -> Result<Vec<Found>> {
    let files = files(now, plain)?;
    ensure!(
        !files.is_empty(),
        t!("manage-detach-this-message-has-no-attachments")
    );
    // Listed by its parts, with what sizes and names a server gives.
    let apart = listed.iter().any(|x| !x.section.is_empty());
    let every = picked.is_empty()
        || picked.len() == listed.len() && picked.iter().zip(listed).all(|(a, b)| same(a, b));
    let current =
        listed.len() == files.len() && listed.iter().zip(&files).all(|(a, (b, _))| same(a, b));
    let rewritten = {
        let parsed = mailparse::parse_mail(plain)?;
        let mut leaves = Vec::new();
        crate::sync::mime::collect_leaves(&parsed, &mut leaves);
        leaves
            .iter()
            .any(|l| crate::sync::mime::strip::is_removed(&l.ctype.mimetype))
    };
    let at = |i: usize| -> Result<Found> {
        let (attachment, holds) = &files[i];
        Ok(Found {
            attachment: attachment.clone(),
            holds: holds.with_context(|| t!("manage-detach-inside-a-language-version"))?,
        })
    };
    // Nothing was listed yet, or all of it was picked. All of what was
    // listed by its parts is what that named, and nothing it didn't.
    let by_parts = every && !listed.is_empty() && !current && apart && !rewritten;
    ensure!(!by_parts || only_listed(&files, plain, listed)?, changed());
    if every && (listed.is_empty() || current || by_parts) {
        let found: Vec<Found> = (0..files.len())
            .filter(|&i| files[i].1.is_some())
            .map(at)
            .collect::<Result<_>>()?;
        ensure!(
            !found.is_empty(),
            t!("manage-detach-inside-a-language-version")
        );
        return Ok(found);
    }
    let picked = if picked.is_empty() { listed } else { picked };
    ensure!(
        picked.iter().all(|x| listed.iter().any(|l| same(l, x))),
        changed()
    );
    if current || !rewritten {
        return picked
            .iter()
            .map(|x| {
                let one = |matches: &dyn Fn(&Attachment) -> bool| {
                    let mut at = (0..files.len()).filter(|&i| matches(&files[i].0));
                    at.next().filter(|_| at.next().is_none())
                };
                let here = one(&|f| same(f, x));
                // The name alone, where the listing had only that to give.
                let named = || {
                    let once = listed.iter().filter(|l| l.name == x.name).count() == 1;
                    one(&|f| f.name == x.name).filter(|_| apart && once)
                };
                at(here.or_else(named).ok_or_else(changed)?)
            })
            .collect();
    }
    let past = REWRITTEN.lock().unwrap();
    let past = past
        .iter()
        .find(|p| {
            p.key == key
                && p.files.len() == listed.len()
                && p.files
                    .iter()
                    .zip(listed)
                    .all(|(f, l)| same(&f.attachment, l))
        })
        .ok_or_else(changed)?;
    picked
        .iter()
        .map(|x| {
            let i = past
                .files
                .iter()
                .position(|f| same(&f.attachment, x))
                .ok_or_else(changed)?;
            let holds = past.files[i].holds;
            let alike = |f: &Attachment, h: Option<Hash>| h == Some(holds) && f.name == x.name;
            let then: Vec<usize> = (0..past.files.len())
                .filter(|&n| alike(&past.files[n].attachment, Some(past.files[n].holds)))
                .collect();
            let now: Vec<usize> = (0..files.len())
                .filter(|&n| alike(&files[n].0, files[n].1))
                .collect();
            // One of several the same is gone: which can't be told.
            let nth = then.iter().position(|&n| n == i);
            match nth {
                Some(nth) if then.len() == now.len() => at(now[nth]),
                _ => Err(changed()),
            }
        })
        .collect()
}

/// Whether each of the `files` in `plain` is one of those `listed` by its
/// parts, or came out of one (winmail.dat, a Mac file). Names are all such
/// a listing has to go by: one listed stands for one part.
fn only_listed(
    files: &[(Attachment, Option<Hash>)],
    plain: &[u8],
    listed: &[Attachment],
) -> Result<bool> {
    let parsed = mailparse::parse_mail(plain)?;
    let mut leaves = Vec::new();
    crate::sync::mime::collect_leaves(&parsed, &mut leaves);
    let mut names: Vec<&str> = listed.iter().map(|x| x.name.as_str()).collect();
    let mut known = std::collections::HashSet::new();
    Ok(files
        .iter()
        // Those in a language version aren't taken out.
        .filter(|(_, holds)| holds.is_some())
        .all(|(x, _)| {
            let outer = crate::sync::mime::outer_part(x.part);
            if known.contains(&outer) {
                return true;
            }
            let own = leaves.get(outer).and_then(|leaf| {
                let disposition = leaf.get_content_disposition();
                let name = disposition.params.get("filename");
                name.or_else(|| leaf.ctype.params.get("name")).cloned()
            });
            let nested = crate::sync::mime::is_nested(x.part);
            let at = names
                .iter()
                .position(|n| own.as_deref() == Some(*n) || !nested && *n == x.name);
            at.map(|at| {
                names.swap_remove(at);
                known.insert(outer);
            })
            .is_some()
        }))
}

/// Remembers what message `key` listed before it was rewritten in place.
pub(super) fn rewritten(key: &str, files: Vec<(Attachment, Option<Hash>)>) {
    let files: Option<Vec<Found>> = files
        .into_iter()
        .map(|(attachment, holds)| {
            Some(Found {
                attachment,
                holds: holds?,
            })
        })
        .collect();
    let Some(files) = files else { return };
    let mut past = REWRITTEN.lock().unwrap();
    if past.len() >= PAST {
        past.pop_front();
    }
    past.push_back(Past {
        key: key.to_owned(),
        files,
    });
}

/// One file being detached: written, then read back from the disk.
struct Detaching<'d> {
    found: &'d Found,
    write: &'d mut dyn FnMut(&Found, &mut crate::sys::fs::File) -> Result<()>,
}
impl saving::Contents<()> for Detaching<'_> {
    fn write(&mut self, file: &mut crate::sys::fs::File) -> Result<()> {
        (self.write)(self.found, file)
    }
    fn check(&self, path: &Path) -> Result<()> {
        on_disk(path, &self.found.holds)
    }
}

/// Saves the files `found` in `plain` where the person chose, each as
/// `write` gives it and never over another (`saving`): their places. Not
/// one is, where a file saved wouldn't be all there is of it.
pub(super) fn save(
    found: &[Found],
    plain: &[u8],
    to: &DetachTo,
    write: &mut dyn FnMut(&Found, &mut crate::sys::fs::File) -> Result<()>,
) -> Result<Vec<PathBuf>> {
    let parts: Vec<usize> = found.iter().map(|x| x.attachment.part).collect();
    crate::sync::mime::removal::whole(&mailparse::parse_mail(plain)?, &parts)?;
    match to {
        DetachTo::File(_) => ensure!(
            found.len() == 1,
            t!("manage-detach-choose-a-folder-for-several-attachments")
        ),
        DetachTo::Folder(dir) => {
            ensure!(dir.is_dir(), t!("manage-detach-the-folder-isnt-there"));
        }
    }
    found
        .iter()
        .map(|x| {
            let mut contents = Detaching { found: x, write };
            let path = match to {
                DetachTo::File(chosen) => {
                    saving::save_as(chosen, &mut contents).map(|()| chosen.path().to_owned())
                }
                DetachTo::Folder(dir) => {
                    saving::save_in(dir, &x.attachment.name, &mut contents).map(|(path, ())| path)
                }
            }
            .map_err(|e| not_saved(std::slice::from_ref(x), e))?;
            // Saved as any attachment saved is: marked as from the internet.
            opened::mark_from_internet(&path);
            Ok(path)
        })
        .collect()
}

pub(super) fn not_saved(files: &[Found], e: anyhow::Error) -> anyhow::Error {
    let names: Vec<&str> = files.iter().map(|x| x.attachment.name.as_str()).collect();
    e.context(t!(
        "manage-detach-couldnt-save-nothing-was-removed",
        name = names.join(", ")
    ))
}

/// Puts the files `saved` where the person chose: each one's place.
pub(super) fn published(
    found: &[Found],
    saved: &[PathBuf],
    publish: detach::Publish<'_>,
) -> Result<Vec<String>> {
    let places = publish(saved).map_err(|e| not_saved(found, e))?;
    if places.len() != saved.len() {
        return Err(not_saved(found, changed()));
    }
    Ok(places)
}

/// `found` to take out, saved at `places` (none where they're deleted).
pub(super) fn picks(found: &[Found], places: Vec<String>) -> Vec<Pick> {
    let mut places = places.into_iter();
    found
        .iter()
        .map(|x| Pick {
            part: x.attachment.part,
            holds: x.holds,
            saved_as: places.next(),
        })
        .collect()
}

/// That the file at `path` holds what it should, read back from the disk
/// it's written through to.
pub(super) fn on_disk(path: &Path, holds: &Hash) -> Result<()> {
    use sha2::Digest as _;
    use std::io::Read as _;
    // Windows writes a file through only for who may write to it.
    let mut file = crate::sys::fs::File::options()
        .read(true)
        .write(true)
        .open(path)?;
    file.sync_all()?;
    #[cfg(unix)]
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty())
        && let Ok(dir) = crate::sys::fs::File::open(dir)
    {
        let _ = dir.sync_all();
    }
    let mut hasher = sha2::Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        match file.read(&mut buffer)? {
            0 => break,
            n => hasher.update(&buffer[..n]),
        }
    }
    let read: Hash = hasher.finalize().into();
    ensure!(read == *holds, t!("manage-detach-saved-copy-differs"));
    Ok(())
}

#[cfg(test)]
#[path = "removal_tests.rs"]
mod tests;
