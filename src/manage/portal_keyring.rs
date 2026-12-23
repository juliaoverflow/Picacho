//! Credentials inside Flatpak: a keyring file in the sandbox's own data
//! folder, encrypted with a key that the Secret portal
//! (`org.freedesktop.portal.Secret`) hands this app alone, rather than the
//! host's whole Secret Service (`org.freedesktop.secrets`), through which
//! a compromised app could read every other app's passwords as well.
//!
//! oo7 keeps that file (`~/.var/app/tech.pinal.picacho/data/keyrings/`).
//! Where the desktop has no Secret portal, oo7 uses the host's Secret
//! Service as before (as long as the Flatpak may still talk to it).
//!
//! Credentials saved by earlier builds are in the host's Secret Service.
//! Each is moved into the file the first time it is asked for and isn't
//! there (`get`), as long as the host's service can still be reached: a
//! transition release keeps that permission in the Flatpak's manifest, so
//! that every account's credentials, read at each start, come across. A
//! credential deleted here is deleted there too, so it can't come back.
//!
//! oo7 is asynchronous; one thread of its own runs it (on async-io, as
//! ashpd and zbus are here), keeping the opened keyring between calls.
use keyring_core::api::CredentialApi;
use keyring_core::{Credential, Entry, Error, Result};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

/// Whether Picacho runs inside Flatpak (or another sandbox with portals).
pub fn sandboxed() -> bool {
    static SANDBOXED: OnceLock<bool> = OnceLock::new();
    *SANDBOXED.get_or_init(|| std::path::Path::new("/.flatpak-info").exists())
}

/// An entry kept in the portal's keyring, for `service` and `user`.
pub fn entry(service: &str, user: &str) -> Entry {
    Entry::new_with_credential(Arc::new(PortalCredential {
        service: service.to_owned(),
        user: user.to_owned(),
    }))
}

/// A credential in the portal's keyring, found by the same attributes the
/// Secret Service store wrote (and keyring 3 before it): `service` and
/// `username`.
#[derive(Debug)]
struct PortalCredential {
    service: String,
    user: String,
}

impl PortalCredential {
    fn attributes(&self) -> [(&str, &str); 2] {
        [
            ("service", self.service.as_str()),
            ("username", self.user.as_str()),
        ]
    }
}

impl CredentialApi for PortalCredential {
    fn set_secret(&self, secret: &[u8]) -> Result<()> {
        let label = format!("Picacho: {}", self.user);
        let attributes = self.attributes().map(|(k, v)| (k.to_owned(), v.to_owned()));
        let secret = secret.to_vec();
        run(move |keyring| async move {
            keyring
                .create_item(&label, &attributes, secret, true)
                .await
                .map_err(failed)
        })
    }
    fn get_secret(&self) -> Result<Vec<u8>> {
        let attributes = self.attributes().map(|(k, v)| (k.to_owned(), v.to_owned()));
        run(move |keyring| async move {
            let items = keyring.search_items(&attributes).await.map_err(failed)?;
            if let Some(item) = items.first() {
                return Ok(item.secret().await.map_err(failed)?.as_bytes().to_vec());
            }
            // Saved by an earlier build, in the host's Secret Service:
            // moved here now, if that can still be reached.
            let Some((label, secret)) = from_host(&attributes).await else {
                return Err(Error::NoEntry);
            };
            if file_backed(keyring) {
                keyring
                    .create_item(&label, &attributes, secret.clone(), true)
                    .await
                    .map_err(failed)?;
            }
            Ok(secret)
        })
    }
    fn delete_credential(&self) -> Result<()> {
        let attributes = self.attributes().map(|(k, v)| (k.to_owned(), v.to_owned()));
        run(move |keyring| async move {
            let here = !keyring
                .search_items(&attributes)
                .await
                .map_err(failed)?
                .is_empty();
            if here {
                keyring.delete(&attributes).await.map_err(failed)?;
            }
            // Its copy an earlier build left in the host's service, so that
            // it isn't moved back later.
            let there = file_backed(keyring) && delete_on_host(&attributes).await;
            if here || there {
                Ok(())
            } else {
                Err(Error::NoEntry)
            }
        })
    }
    fn get_credential(&self) -> Result<Option<Arc<Credential>>> {
        // A specifier and a wrapper alike: it names its credential by
        // service and user. Errs as `get_secret` does when there is none.
        self.get_secret().map(|_| None)
    }
    fn get_specifiers(&self) -> Option<(String, String)> {
        Some((self.service.clone(), self.user.clone()))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Whether `keyring` is the sandbox's own file, not the host's service.
fn file_backed(keyring: &oo7::Keyring) -> bool {
    matches!(keyring, oo7::Keyring::File(..))
}

/// An oo7 error, as keyring-core's: the storage couldn't be used.
fn failed(e: oo7::Error) -> Error {
    Error::PlatformFailure(Box::new(e))
}

/// The label and secret of the host Secret Service's item with these
/// attributes, if it can be reached and has one.
async fn from_host(attributes: &[(String, String); 2]) -> Option<(String, Vec<u8>)> {
    let service = oo7::dbus::Service::new().await.ok()?;
    let collection = service.default_collection().await.ok()?;
    let items = collection.search_items(attributes).await.ok()?;
    let item = items.first()?;
    let _ = item.unlock(None).await;
    let secret = item.secret().await.ok()?.as_bytes().to_vec();
    let label = item.label().await.unwrap_or_else(|_| "Picacho".into());
    Some((label, secret))
}

/// Deletes the host Secret Service's items with these attributes, where
/// it can be reached. Whether there were any.
async fn delete_on_host(attributes: &[(String, String); 2]) -> bool {
    let Ok(service) = oo7::dbus::Service::new().await else {
        return false;
    };
    let Ok(collection) = service.default_collection().await else {
        return false;
    };
    let items = collection
        .search_items(attributes)
        .await
        .unwrap_or_default();
    for item in &items {
        let _ = item.delete(None).await;
    }
    !items.is_empty()
}

/// Work for the keyring's thread.
type Job = Box<dyn FnOnce(&'static oo7::Keyring) + Send>;

/// Runs `work` with the opened keyring on the keyring's thread, and waits
/// for what it gives. The thread is started (the keyring opened) by the
/// first call, and again by a later one if it couldn't be.
fn run<T, F, Fut>(work: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce(&'static oo7::Keyring) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = Result<T>>,
{
    static JOBS: Mutex<Option<mpsc::Sender<Job>>> = Mutex::new(None);
    let unavailable = || {
        Error::NoStorageAccess(Box::new(std::io::Error::other(
            "the Secret portal's keyring couldn't be opened",
        )))
    };
    let (tx, rx) = mpsc::channel();
    let job: Job = Box::new(move |keyring| {
        let _ = tx.send(futures_lite::future::block_on(work(keyring)));
    });
    {
        let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
        if jobs.is_none() {
            *jobs = start();
        }
        let Some(sender) = jobs.as_ref() else {
            return Err(unavailable());
        };
        if sender.send(job).is_err() {
            *jobs = None;
            return Err(unavailable());
        }
    }
    rx.recv().unwrap_or_else(|_| Err(unavailable()))
}

/// Starts the keyring's thread, which opens the keyring (asking the portal
/// for its key) and then runs jobs with it. `None` when it can't start.
fn start() -> Option<mpsc::Sender<Job>> {
    let (tx, rx) = mpsc::channel::<Job>();
    let (opened_tx, opened_rx) = mpsc::channel::<std::result::Result<(), String>>();
    crate::sys::thread::Builder::new()
        .name("picacho-keyring".into())
        .spawn(move || {
            // Kept for the process's life, as the thread is.
            let keyring: &'static oo7::Keyring =
                match futures_lite::future::block_on(oo7::Keyring::new()) {
                    Ok(keyring) => Box::leak(Box::new(keyring)),
                    Err(e) => {
                        let _ = opened_tx.send(Err(e.to_string()));
                        return;
                    }
                };
            let _ = futures_lite::future::block_on(keyring.unlock());
            let _ = opened_tx.send(Ok(()));
            for job in rx {
                job(keyring);
            }
        })
        .ok()?;
    match opened_rx.recv() {
        Ok(Ok(())) => Some(tx),
        Ok(Err(e)) => {
            eprintln!("Picacho: the Secret portal's keyring couldn't be opened: {e}");
            None
        }
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    /// Saves, reads and deletes through oo7 (outside a sandbox, the
    /// session's Secret Service): needs one running, so not run by default.
    #[test]
    #[ignore]
    fn keeps_reads_and_deletes_credentials() {
        let service = format!("picacho-test-{}", uuid::Uuid::new_v4().simple());
        let entry = super::entry(&service, "ana@example.org");
        assert!(matches!(
            entry.get_password(),
            Err(keyring_core::Error::NoEntry)
        ));
        entry.set_password("hunter2").unwrap();
        assert_eq!(
            super::entry(&service, "ana@example.org")
                .get_password()
                .unwrap(),
            "hunter2"
        );
        entry.set_password("changed").unwrap();
        assert_eq!(entry.get_password().unwrap(), "changed");
        entry.delete_credential().unwrap();
        assert!(matches!(
            entry.get_password(),
            Err(keyring_core::Error::NoEntry)
        ));
        assert!(matches!(
            entry.delete_credential(),
            Err(keyring_core::Error::NoEntry)
        ));
    }
}
