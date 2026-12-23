//! A fingerprint, read by fprintd (fprint.freedesktop.org) over the system
//! bus: the reader the desktop's own sign-in uses, with the fingers
//! enrolled in the system's settings.
//!
//! fprintd draws nothing: the lock screen says what the reader wants
//! (`Asking::status`). Its own authorization (polkit's
//! `net.reactivated.fprint.device.verify`, allowed for the active
//! session) decides whether Picacho may use the reader; inside Flatpak it
//! needs `--system-talk-name=net.reactivated.Fprint`.
//!
//! The reader is claimed only while a prompt is up, and released as soon
//! as it ends (matched, cancelled, timed out), so the screen locker and
//! other apps can use it.
use super::{Answer, Asking, Failure};
use async_io::Timer;
use futures::StreamExt;
use futures_lite::future::or;
use std::cell::Cell;
use std::future::Future;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedObjectPath;
use zbus::{Connection, Proxy};

const BUS: &str = "net.reactivated.Fprint";
const MANAGER_PATH: &str = "/net/reactivated/Fprint/Manager";
const MANAGER: &str = "net.reactivated.Fprint.Manager";
const DEVICE: &str = "net.reactivated.Fprint.Device";
/// fprintd's devices' object paths start with this.
const DEVICE_PATHS: &str = "/net/reactivated/Fprint/Device/";

/// Finding the reader and its fingers, including starting fprintd (it is
/// started by D-Bus when first asked, and probes its devices then).
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
/// One call to the reader (claiming it, starting and stopping a scan).
const CALL_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a prompt waits for a finger before it gives up quietly (the
/// lock screen's button asks again).
const PROMPT_TIMEOUT: Duration = Duration::from_secs(60);
/// Fingers not recognized before a prompt gives up.
const TRIES: u32 = 3;
/// Fingers not recognized in a row, across prompts, before the reader is
/// no longer offered until the passcode is used (as LocalAuthentication
/// asks for the password after five).
const LOCKOUT: u32 = 5;
/// Scans asked for again (too short, off-center) in one prompt before it
/// gives up: a reader that keeps reporting them never matches.
const MAX_RESCANS: u32 = 20;

/// Fingers not recognized in a row, since the last match or passcode.
static MISSES: AtomicU32 = AtomicU32::new(0);

/// Whether a reader is there with at least one finger of this account's
/// enrolled, and fprintd answers. Waits on the system bus (at most
/// `PROBE_TIMEOUT`).
pub fn available() -> bool {
    async_io::block_on(within(PROBE_TIMEOUT, async {
        probe(&Connection::system().await?, BUS).await
    }))
    .and_then(|r| {
        r.map_err(|e| {
            // No fprintd, no reader, no fingers: the usual answers.
            if !quiet(&e) {
                eprintln!("Picacho: fprintd: {e}");
            }
        })
        .ok()
    })
    .unwrap_or(false)
}

/// Fingerprints not recognized in a row, since the last match or passcode.
pub fn misses() -> u32 {
    MISSES.load(Ordering::Relaxed)
}

/// Sets that count: 0 when the passcode unlocked (the reader is offered
/// again), or the count kept from before a restart.
pub fn restore_misses(misses: u32) {
    MISSES.store(misses, Ordering::Relaxed);
}

async fn probe(connection: &Connection, bus: &str) -> zbus::Result<bool> {
    let device = device(connection, bus).await?;
    // The empty name is the caller's own account, as fprintd finds it
    // from the bus (never a name Picacho passes).
    match device
        .call::<_, _, Vec<String>>("ListEnrolledFingers", &("",))
        .await
    {
        Ok(fingers) => Ok(!fingers.is_empty()),
        Err(e) if error_name(&e) == Some("net.reactivated.Fprint.Error.NoEnrolledPrints") => {
            Ok(false)
        }
        Err(e) => Err(e),
    }
}

/// The default reader of fprintd (at `bus`), checked to be one of its own.
async fn device(connection: &Connection, bus: &str) -> zbus::Result<Proxy<'static>> {
    let manager = proxy(connection, bus, MANAGER_PATH.try_into()?, MANAGER).await?;
    let path: OwnedObjectPath = manager.call("GetDefaultDevice", &()).await?;
    if !path.as_str().starts_with(DEVICE_PATHS) {
        return Err(zbus::Error::Failure(format!(
            "fprintd named an unexpected device: {}",
            super::tidy(path.as_str())
        )));
    }
    proxy(connection, bus, path, DEVICE).await
}

/// A proxy without a property cache: it reads the one property it needs
/// when needed, rather than subscribing to every change.
async fn proxy(
    connection: &Connection,
    bus: &str,
    path: OwnedObjectPath,
    interface: &'static str,
) -> zbus::Result<Proxy<'static>> {
    zbus::proxy::Builder::new(connection)
        .destination(bus.to_owned())?
        .path(path)?
        .interface(interface)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

/// Reads a fingerprint for the app lock: claims the reader, scans until a
/// finger matches, `TRIES` don't, the prompt is cancelled or
/// `PROMPT_TIMEOUT` passes, and releases the reader.
pub fn authenticate(asking: &mut Asking) {
    authenticate_with(asking, Connection::system(), BUS);
}

/// `authenticate`, with fprintd at `bus` on the bus `connect` connects to.
fn authenticate_with(
    asking: &mut Asking,
    connect: impl Future<Output = zbus::Result<Connection>>,
    bus: &str,
) {
    if MISSES.load(Ordering::Relaxed) >= LOCKOUT {
        asking.answer(Err(Failure::Failed(
            t!("biometric-too-many-tries-enter-passcode").into(),
        )));
        return;
    }
    let cancelled = asking.cancelled();
    let answer = async_io::block_on(async {
        let connection = match within(PROBE_TIMEOUT, connect).await {
            Some(Ok(c)) => c,
            Some(Err(e)) => return Err(unusable(&e)),
            None => return Err(Failure::Failed(t!("biometric-reader-not-answering").into())),
        };
        let device = match within(PROBE_TIMEOUT, device(&connection, bus)).await {
            Some(Ok(d)) => d,
            Some(Err(e)) => return Err(unusable(&e)),
            None => return Err(Failure::Failed(t!("biometric-reader-not-answering").into())),
        };
        let state = State::default();
        let answer = or(
            or(verify(&device, asking, &state), async {
                cancelled.await;
                Err(Failure::Cancelled)
            }),
            async {
                Timer::after(PROMPT_TIMEOUT).await;
                Err(Failure::Cancelled)
            },
        )
        .await;
        // Whichever way it ended, the reader goes back. (fprintd would
        // also release it once this connection closes.)
        if state.verifying.get() {
            let _ = within(CALL_TIMEOUT, call(&device, "VerifyStop", &())).await;
        }
        if state.claimed.get() {
            let _ = within(CALL_TIMEOUT, call(&device, "Release", &())).await;
        }
        answer
    });
    asking.answer(answer);
}

/// What the reader holds, for releasing it however the prompt ended.
#[derive(Default)]
struct State {
    claimed: Cell<bool>,
    verifying: Cell<bool>,
}

async fn verify(device: &Proxy<'_>, asking: &mut Asking, state: &State) -> Answer {
    // Listening before scanning, so no answer comes before it is heard.
    // The match rule names fprintd's bus name and this device's path; and
    // each signal's sender is checked against the name's owner (root's
    // daemon, by the system bus's policy), so a signal another process
    // sends straight to this connection is never taken for a match.
    let mut statuses = within(CALL_TIMEOUT, device.receive_signal("VerifyStatus"))
        .await
        .unwrap_or_else(|| Err(timed_out()))
        .map_err(|e| unusable(&e))?;
    let owner = within(CALL_TIMEOUT, owner(device))
        .await
        .unwrap_or_else(|| Err(timed_out()))
        .map_err(|e| unusable(&e))?;
    within(CALL_TIMEOUT, call(device, "Claim", &("",)))
        .await
        .unwrap_or_else(|| Err(timed_out()))
        .map_err(|e| claim_failed(&e))?;
    state.claimed.set(true);
    let swipe = matches!(
        within(CALL_TIMEOUT, device.get_property::<String>("scan-type")).await,
        Some(Ok(kind)) if kind == "swipe"
    );
    let ready = if swipe {
        t!("biometric-swipe-your-finger")
    } else {
        t!("biometric-touch-the-reader")
    };
    let mut tries = 0;
    let mut rescans = 0;
    loop {
        within(CALL_TIMEOUT, call(device, "VerifyStart", &("any",)))
            .await
            .unwrap_or_else(|| Err(timed_out()))
            .map_err(|e| unusable(&e))?;
        state.verifying.set(true);
        if tries == 0 && rescans == 0 {
            asking.status(ready);
        }
        // Until this scan is done.
        loop {
            let Some(signal) = statuses.next().await else {
                return Err(Failure::Failed(t!("biometric-reader-not-answering").into()));
            };
            let header = signal.header();
            if header.sender().map(|s| s.as_str()) != Some(owner.as_str()) {
                continue;
            }
            // Anything else under that name is ignored rather than trusted.
            let Ok((result, done)) = signal.body().deserialize::<(String, bool)>() else {
                continue;
            };
            match classify(&result) {
                Verdict::Match => {
                    MISSES.store(0, Ordering::Relaxed);
                    return Ok(());
                }
                Verdict::NoMatch => {
                    tries += 1;
                    let misses = MISSES.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                    if misses >= LOCKOUT {
                        return Err(Failure::Failed(
                            t!("biometric-too-many-tries-enter-passcode").into(),
                        ));
                    }
                    if tries >= TRIES {
                        return Err(Failure::Failed(t!("biometric-not-recognized").into()));
                    }
                    asking.status(t!("biometric-not-recognized-try-again"));
                    if done {
                        break;
                    }
                }
                Verdict::Rescan(hint) => {
                    rescans += 1;
                    if rescans > MAX_RESCANS {
                        return Err(Failure::Failed(t!("biometric-reader-couldnt-read").into()));
                    }
                    asking.status(hint);
                    if done {
                        break;
                    }
                }
                Verdict::Fatal(why) => return Err(Failure::Failed(why.into())),
            }
        }
        // A finished scan is stopped before the next starts.
        within(CALL_TIMEOUT, call(device, "VerifyStop", &()))
            .await
            .unwrap_or_else(|| Err(timed_out()))
            .map_err(|e| unusable(&e))?;
        state.verifying.set(false);
    }
}

/// The unique name that owns the device's bus name now.
async fn owner(device: &Proxy<'_>) -> zbus::Result<zbus::names::OwnedUniqueName> {
    let dbus = zbus::fdo::DBusProxy::new(device.connection()).await?;
    let name = zbus::names::BusName::try_from(device.destination().as_str())?;
    Ok(dbus.get_name_owner(name).await?)
}

/// What one of fprintd's `VerifyStatus` results means.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Match,
    NoMatch,
    /// Scan again; what to tell the person.
    Rescan(&'static str),
    /// The reader can't go on; why.
    Fatal(&'static str),
}

fn classify(result: &str) -> Verdict {
    match result {
        "verify-match" => Verdict::Match,
        "verify-no-match" => Verdict::NoMatch,
        "verify-retry-scan" => Verdict::Rescan(t!("biometric-scan-again")),
        "verify-swipe-too-short" => Verdict::Rescan(t!("biometric-swipe-too-short")),
        "verify-finger-not-centered" => Verdict::Rescan(t!("biometric-finger-not-centered")),
        "verify-remove-and-retry" => Verdict::Rescan(t!("biometric-remove-and-retry")),
        "verify-disconnected" => Verdict::Fatal(t!("biometric-reader-disconnected")),
        // "verify-unknown-error", and whatever later versions add.
        _ => Verdict::Fatal(t!("biometric-reader-couldnt-read")),
    }
}

async fn call<B>(device: &Proxy<'_>, method: &'static str, body: &B) -> zbus::Result<()>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    device.call_method(method, body).await.map(drop)
}

/// `future`'s output, or `None` once `limit` passes.
async fn within<T>(limit: Duration, future: impl Future<Output = T>) -> Option<T> {
    or(async { Some(future.await) }, async {
        Timer::after(limit).await;
        None
    })
    .await
}

fn timed_out() -> zbus::Error {
    zbus::Error::Failure("fprintd didn't answer in time".into())
}

fn error_name(e: &zbus::Error) -> Option<&str> {
    match e {
        zbus::Error::MethodError(name, _, _) => Some(name.as_str()),
        zbus::Error::FDO(fdo) => match **fdo {
            zbus::fdo::Error::ServiceUnknown(_) => {
                Some("org.freedesktop.DBus.Error.ServiceUnknown")
            }
            zbus::fdo::Error::AccessDenied(_) => Some("org.freedesktop.DBus.Error.AccessDenied"),
            _ => None,
        },
        _ => None,
    }
}

/// Answers that just mean there is no reader to offer.
fn quiet(e: &zbus::Error) -> bool {
    matches!(
        error_name(e),
        Some(
            "org.freedesktop.DBus.Error.ServiceUnknown"
                | "org.freedesktop.DBus.Error.NameHasNoOwner"
                | "org.freedesktop.DBus.Error.AccessDenied"
                | "net.reactivated.Fprint.Error.NoSuchDevice"
                | "net.reactivated.Fprint.Error.NoEnrolledPrints"
        )
    ) || matches!(e, zbus::Error::InputOutput(_) | zbus::Error::Address(_))
}

/// Claiming the reader failed: why, in the person's words.
fn claim_failed(e: &zbus::Error) -> Failure {
    match error_name(e) {
        Some("net.reactivated.Fprint.Error.AlreadyInUse") => {
            Failure::Failed(t!("biometric-reader-in-use").into())
        }
        Some("net.reactivated.Fprint.Error.PermissionDenied")
        | Some("org.freedesktop.DBus.Error.AccessDenied") => {
            Failure::Failed(t!("biometric-reader-not-allowed").into())
        }
        _ => unusable(e),
    }
}

/// The reader couldn't be used; the details go to the log, not the screen.
fn unusable(e: &zbus::Error) -> Failure {
    eprintln!("Picacho: fprintd: {e}");
    match error_name(e) {
        Some("net.reactivated.Fprint.Error.NoEnrolledPrints") => {
            Failure::Failed(t!("biometric-no-fingerprints-enrolled").into())
        }
        Some("net.reactivated.Fprint.Error.PermissionDenied")
        | Some("org.freedesktop.DBus.Error.AccessDenied") => {
            Failure::Failed(t!("biometric-reader-not-allowed").into())
        }
        _ => Failure::Failed(t!("biometric-reader-couldnt-be-used").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_are_classified() {
        assert_eq!(classify("verify-match"), Verdict::Match);
        assert_eq!(classify("verify-no-match"), Verdict::NoMatch);
        for rescan in [
            "verify-retry-scan",
            "verify-swipe-too-short",
            "verify-finger-not-centered",
            "verify-remove-and-retry",
        ] {
            assert!(matches!(classify(rescan), Verdict::Rescan(_)), "{rescan}");
        }
        assert!(matches!(classify("verify-disconnected"), Verdict::Fatal(_)));
        assert!(matches!(
            classify("verify-unknown-error"),
            Verdict::Fatal(_)
        ));
        // Unknown (and hostile-looking) results never unlock.
        assert!(matches!(classify("verify-match "), Verdict::Fatal(_)));
        assert!(matches!(classify("VERIFY-MATCH"), Verdict::Fatal(_)));
        assert!(matches!(classify(""), Verdict::Fatal(_)));
    }

    #[test]
    fn reader_errors_are_named() {
        let e = zbus::Error::MethodError(
            "net.reactivated.Fprint.Error.AlreadyInUse"
                .try_into()
                .unwrap(),
            Some("Device was already claimed".into()),
            dummy_message(),
        );
        assert_eq!(
            claim_failed(&e),
            Failure::Failed(t!("biometric-reader-in-use").into())
        );
        let e = zbus::Error::MethodError(
            "net.reactivated.Fprint.Error.NoSuchDevice"
                .try_into()
                .unwrap(),
            None,
            dummy_message(),
        );
        assert!(quiet(&e));
        assert!(!quiet(&zbus::Error::Failure("x".into())));
    }

    fn dummy_message() -> zbus::message::Message {
        zbus::message::Message::method_call("/", "Ping")
            .unwrap()
            .build(&())
            .unwrap()
    }

    /// MISSES is the process's: the tests that count it take turns.
    static TURNS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn misses_reset_with_the_passcode() {
        let _turn = TURNS.lock().unwrap_or_else(|e| e.into_inner());
        MISSES.store(LOCKOUT, Ordering::Relaxed);
        let (answer_tx, mut answer) = futures::channel::oneshot::channel();
        let (status, _status_rx) = futures::channel::mpsc::channel(2);
        let mut asking = Asking {
            answer: Some(answer_tx),
            status,
            cancelled: None,
        };
        // Locked out: refused without touching the bus.
        authenticate(&mut asking);
        assert_eq!(
            answer.try_recv(),
            Ok(Some(Err(Failure::Failed(
                t!("biometric-too-many-tries-enter-passcode").into()
            ))))
        );
        restore_misses(0);
        assert_eq!(misses(), 0);
    }

    mod mock {
        use super::super::super::testbus::PrivateBus;
        use super::super::*;
        use std::sync::{Arc, Mutex};
        use zbus::message::Header;
        use zbus::object_server::SignalEmitter;

        pub const PATH: &str = "/net/reactivated/Fprint/Device/0";

        struct Manager;

        #[zbus::interface(name = "net.reactivated.Fprint.Manager")]
        impl Manager {
            fn get_default_device(&self) -> OwnedObjectPath {
                OwnedObjectPath::try_from(PATH).unwrap()
            }
        }

        /// What the mock reader was asked, and by whom.
        #[derive(Default)]
        pub struct Seen {
            pub calls: Vec<String>,
            pub claimer: Option<String>,
        }

        pub struct Device {
            /// Each scan's results, in order; a scan without any never ends.
            pub scans: Vec<Vec<(&'static str, bool)>>,
            pub seen: Arc<Mutex<Seen>>,
        }

        impl Device {
            fn log(&self, call: &str) {
                self.seen.lock().unwrap().calls.push(call.to_owned());
            }
        }

        #[zbus::interface(name = "net.reactivated.Fprint.Device")]
        impl Device {
            fn list_enrolled_fingers(&self, _user: &str) -> Vec<String> {
                vec!["right-index-finger".into()]
            }
            fn claim(&self, user: &str, #[zbus(header)] header: Header<'_>) {
                self.log(&format!("Claim({user})"));
                self.seen.lock().unwrap().claimer = header.sender().map(|s| s.to_string());
            }
            fn release(&self) {
                self.log("Release");
            }
            async fn verify_start(
                &mut self,
                finger: &str,
                #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
            ) -> zbus::fdo::Result<()> {
                self.log(&format!("VerifyStart({finger})"));
                let scan = if self.scans.is_empty() {
                    Vec::new()
                } else {
                    self.scans.remove(0)
                };
                for (result, done) in scan {
                    Self::verify_status(&emitter, result, done).await?;
                }
                Ok(())
            }
            fn verify_stop(&self) {
                self.log("VerifyStop");
            }
            #[zbus(signal)]
            async fn verify_status(
                emitter: &SignalEmitter<'_>,
                result: &str,
                done: bool,
            ) -> zbus::Result<()>;
            #[zbus(property, name = "scan-type")]
            fn scan_type(&self) -> String {
                "press".into()
            }
        }

        /// A mock fprintd under `name` on `bus`; it serves while kept.
        pub fn serve(bus: &PrivateBus, name: &str, device: Device) -> zbus::Connection {
            async_io::block_on(async {
                zbus::connection::Builder::address(bus.address.as_str())?
                    .name(name.to_owned())?
                    .serve_at(MANAGER_PATH, Manager)?
                    .serve_at(PATH, device)?
                    .build()
                    .await
            })
            .unwrap()
        }
    }

    fn statuses(rx: &mut futures::channel::mpsc::Receiver<String>) -> Vec<String> {
        std::iter::from_fn(|| rx.try_recv().ok()).collect()
    }

    #[test]
    fn a_finger_matches_after_a_rescan_and_a_miss() {
        let _turn = TURNS.lock().unwrap_or_else(|e| e.into_inner());
        let Some(bus) = super::super::testbus::PrivateBus::start() else {
            return;
        };
        MISSES.store(0, Ordering::Relaxed);
        let seen = std::sync::Arc::new(std::sync::Mutex::new(mock::Seen::default()));
        let name = "tech.pinal.picacho.test.Fprint";
        let _fprintd = mock::serve(
            &bus,
            name,
            mock::Device {
                scans: vec![
                    vec![("verify-retry-scan", false), ("verify-no-match", true)],
                    vec![("verify-match", true)],
                ],
                seen: seen.clone(),
            },
        );
        assert!(async_io::block_on(async { probe(&bus.connect().await?, name).await }).unwrap());
        let (mut asking, mut answer, mut status, _cancel) = super::super::test_asking();
        authenticate_with(&mut asking, bus.connect(), name);
        assert_eq!(answer.try_recv(), Ok(Some(Ok(()))));
        assert_eq!(
            seen.lock().unwrap().calls,
            [
                "Claim()",
                "VerifyStart(any)",
                "VerifyStop",
                "VerifyStart(any)",
                "VerifyStop",
                "Release"
            ],
            "every scan stopped, and the reader released"
        );
        assert_eq!(
            statuses(&mut status),
            [
                t!("biometric-touch-the-reader"),
                t!("biometric-scan-again"),
                t!("biometric-not-recognized-try-again"),
            ]
        );
        assert_eq!(
            MISSES.load(Ordering::Relaxed),
            0,
            "a match counts misses again"
        );
    }

    #[test]
    fn three_misses_give_up_and_five_lock_the_reader() {
        let _turn = TURNS.lock().unwrap_or_else(|e| e.into_inner());
        let Some(bus) = super::super::testbus::PrivateBus::start() else {
            return;
        };
        MISSES.store(0, Ordering::Relaxed);
        let seen = std::sync::Arc::new(std::sync::Mutex::new(mock::Seen::default()));
        let name = "tech.pinal.picacho.test.Fprint";
        let _fprintd = mock::serve(
            &bus,
            name,
            mock::Device {
                scans: vec![vec![("verify-no-match", true)]; 10],
                seen: seen.clone(),
            },
        );
        let (mut asking, mut answer, _status, _cancel) = super::super::test_asking();
        authenticate_with(&mut asking, bus.connect(), name);
        assert_eq!(
            answer.try_recv(),
            Ok(Some(Err(Failure::Failed(
                t!("biometric-not-recognized").into()
            ))))
        );
        assert_eq!(MISSES.load(Ordering::Relaxed), TRIES);
        assert_eq!(seen.lock().unwrap().calls.last().unwrap(), "Release");
        let (mut asking, mut answer, _status, _cancel) = super::super::test_asking();
        authenticate_with(&mut asking, bus.connect(), name);
        assert_eq!(
            answer.try_recv(),
            Ok(Some(Err(Failure::Failed(
                t!("biometric-too-many-tries-enter-passcode").into()
            )))),
            "the fifth miss in a row locks the reader"
        );
        let claims =
            |seen: &mock::Seen| seen.calls.iter().filter(|c| c.starts_with("Claim")).count();
        let before = claims(&seen.lock().unwrap());
        let (mut asking, mut answer, _status, _cancel) = super::super::test_asking();
        authenticate_with(&mut asking, bus.connect(), name);
        assert!(matches!(
            answer.try_recv(),
            Ok(Some(Err(Failure::Failed(_))))
        ));
        assert_eq!(
            claims(&seen.lock().unwrap()),
            before,
            "not claimed while locked out"
        );
        restore_misses(0);
    }

    #[test]
    fn cancelling_releases_the_reader_and_others_cant_answer_for_it() {
        let _turn = TURNS.lock().unwrap_or_else(|e| e.into_inner());
        let Some(bus) = super::super::testbus::PrivateBus::start() else {
            return;
        };
        MISSES.store(0, Ordering::Relaxed);
        let seen = std::sync::Arc::new(std::sync::Mutex::new(mock::Seen::default()));
        let name = "tech.pinal.picacho.test.Fprint";
        // A reader that never reads a finger.
        let _fprintd = mock::serve(
            &bus,
            name,
            mock::Device {
                scans: Vec::new(),
                seen: seen.clone(),
            },
        );
        // Another process on the bus says "match", broadcast and straight
        // to Picacho's connection, as the device.
        let spoofer = async_io::block_on(bus.connect()).unwrap();
        let (mut asking, mut answer, _status, cancel) = super::super::test_asking();
        let spoofing = crate::sys::thread::spawn({
            let seen = seen.clone();
            move || {
                for _ in 0..15 {
                    crate::sys::thread::sleep(Duration::from_millis(40));
                    let claimer = seen.lock().unwrap().claimer.clone();
                    let _ = async_io::block_on(spoofer.emit_signal(
                        claimer.as_deref(),
                        mock::PATH,
                        DEVICE,
                        "VerifyStatus",
                        &("verify-match", true),
                    ));
                    let _ = async_io::block_on(spoofer.emit_signal(
                        None::<&str>,
                        mock::PATH,
                        DEVICE,
                        "VerifyStatus",
                        &("verify-match", true),
                    ));
                }
                drop(cancel);
            }
        });
        authenticate_with(&mut asking, bus.connect(), name);
        spoofing.join().unwrap();
        assert_eq!(answer.try_recv(), Ok(Some(Err(Failure::Cancelled))));
        assert!(
            seen.lock().unwrap().claimer.is_some(),
            "the spoofer knew whom to send to"
        );
        assert_eq!(
            seen.lock().unwrap().calls,
            ["Claim()", "VerifyStart(any)", "VerifyStop", "Release"]
        );
    }

    /// Against this computer's fprintd, if it has one: finds it (or not)
    /// within the time allowed, never hanging. `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn probes_the_system_bus() {
        let started = web_time::Instant::now();
        let found = available();
        assert!(started.elapsed() < PROBE_TIMEOUT + Duration::from_secs(1));
        eprintln!("fprintd fingerprint available: {found}");
    }
}
