//! Security keys on phones and tablets, which have no smart card service:
//! OpenPGP cards and PIV keys plugged in (USB-C) or held to the device
//! (NFC). `pcsc::cards` hands these to openpgp-card and the PIV code as it
//! hands the desktop's readers.
//!
//! The platform reaches the keys (`Platform`: Android's `SmartCards` in
//! `android/cards.rs`, CryptoTokenKit and Core NFC in `ios/cards.rs`) and
//! moves APDUs; this turns each into a `CardBackend`.
//!
//! A key held to the phone is there for a moment only, so a key is waited
//! for only where someone is waiting on it: inside a `Tap` (unlocking,
//! adding, reading a message with **Read with Security Key**, sending signed
//! mail), never in the background; `cancel` stops the wait. A key found stays in use for `GRACE`
//! after the last `Tap` ends, so what follows at once (the message read
//! again once the key is unlocked) still reaches it.
// Computers reach keys through `pcsc`: only `Tap`, `waiting` and
// `supported`, saying so, are used there (and the tests).
#![cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
use card_backend::{CardBackend, CardCaps, CardTransaction, PinType, SmartcardError};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;
use web_time::Instant;

/// How long a key is waited for.
pub const WAIT: Duration = Duration::from_secs(45);
/// How long a key found stays in use after the last `Tap` ends.
pub const GRACE: Duration = Duration::from_secs(4);
/// How often the platform is asked whether a key came.
const POLL: Duration = Duration::from_millis(150);

/// One key the platform reaches.
pub trait Link: Send {
    /// Sends one command APDU; the answer with its status word.
    fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>, String>;
    /// Whether extended-length APDUs go through whole. Where they don't,
    /// long commands are chained and long answers come in parts (61xx).
    fn extended(&self) -> bool;
}

/// Whether the device reads NFC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nfc {
    Missing,
    Off,
    On,
}

/// What a search for a key held to the device found so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NfcState {
    Looking,
    Connected,
    /// The person cancelled the system's sheet (iOS's; Android has none).
    #[cfg_attr(target_os = "android", allow(dead_code))]
    Cancelled,
    /// The search ended: timed out, failed, or the key moved away.
    Ended,
}

/// How the platform reaches keys.
pub trait Platform: Sync {
    /// Whether keys can be plugged in here at all (an iPhone or iPad signed
    /// without the smart card entitlement can't reach USB-C ones).
    fn usb_available(&self) -> bool;
    /// The plugged-in readers' names. Asks for permission to use new ones
    /// (Android), which they're listed with once given.
    fn usb_readers(&self) -> Vec<String>;
    fn usb_open(&self, name: &str) -> Result<Box<dyn Link>, String>;
    fn nfc(&self) -> Nfc;
    /// Starts looking for a key held to the device, saying `prompt` where
    /// the system shows its own sheet (iOS).
    fn nfc_begin(&self, prompt: &str) -> bool;
    fn nfc_poll(&self) -> NfcState;
    /// The key found, once `nfc_poll` says it's connected.
    fn nfc_link(&self) -> Box<dyn Link>;
    /// Stops looking and lets go of the key, saying `error` on the sheet.
    fn nfc_end(&self, error: Option<&str>);
    /// Whether the system shows its own sheet while a key is looked for.
    fn system_sheet(&self) -> bool;
}

/// What the person is asked to do while a key is waited for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    /// Hold it to the device, or plug it in.
    Hold,
    /// Plug it in (the device reads no NFC, or it's off).
    PlugIn,
}

/// One key, shared by the operations using it, one at a time.
struct Shared {
    inner: Mutex<Inner>,
    free: Condvar,
}
struct Inner {
    link: Box<dyn Link>,
    busy: bool,
    /// The application selected last, which another operation (PIV after
    /// OpenPGP) may have changed: selected again before it's used.
    selected: Option<Vec<u8>>,
    /// The link failed: the key is gone.
    lost: bool,
}

impl Shared {
    fn new(link: Box<dyn Link>) -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(Inner {
                link,
                busy: false,
                selected: None,
                lost: false,
            }),
            free: Condvar::new(),
        })
    }
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// A key as openpgp-card and the PIV code use a card.
pub struct ApduCard {
    shared: Arc<Shared>,
    /// The key held to the device, whose use keeps it found.
    tag: bool,
}

impl CardBackend for ApduCard {
    fn limit_card_caps(&self, caps: CardCaps) -> CardCaps {
        if self.shared.lock().link.extended() {
            return caps;
        }
        CardCaps::new(
            false,
            caps.chaining_support(),
            caps.max_cmd_bytes().min(255),
            caps.max_rsp_bytes().min(256),
            caps.pw1_max_len(),
            caps.pw3_max_len(),
        )
    }

    fn transaction(
        &mut self,
        reselect_application: Option<&[u8]>,
    ) -> Result<Box<dyn CardTransaction + Send + Sync + '_>, SmartcardError> {
        {
            let mut inner = self.shared.lock();
            let deadline = Instant::now() + WAIT;
            while inner.busy {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err(SmartcardError::Error(t!("security-keys-busy").into()));
                }
                inner = self
                    .shared
                    .free
                    .wait_timeout(inner, left)
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
            if inner.lost {
                return Err(SmartcardError::Error(
                    t!("security-keys-connection-lost").into(),
                ));
            }
            inner.busy = true;
        }
        if self.tag {
            used();
        }
        let mut tx = Box::new(ApduTransaction {
            shared: &self.shared,
        });
        if let Some(app) = reselect_application {
            let selected = tx.shared.lock().selected.clone();
            if selected.as_deref() != Some(app) {
                tx.select(app)?;
            }
        }
        Ok(tx)
    }
}

struct ApduTransaction<'c> {
    shared: &'c Shared,
}

impl Drop for ApduTransaction<'_> {
    fn drop(&mut self) {
        self.shared.lock().busy = false;
        self.shared.free.notify_one();
    }
}

impl CardTransaction for ApduTransaction<'_> {
    fn transmit(&mut self, cmd: &[u8], _buf_size: usize) -> Result<Vec<u8>, SmartcardError> {
        let mut inner = self.shared.lock();
        let answer = match inner.link.transmit(cmd) {
            Ok(answer) => answer,
            Err(e) => {
                inner.lost = true;
                return Err(SmartcardError::Error(e));
            }
        };
        // SELECT by name: which application commands now go to.
        if cmd.len() >= 5 && cmd[1] == 0xa4 && cmd[2] == 0x04 {
            let len = usize::from(cmd[4]);
            let ok = answer.ends_with(&[0x90, 0x00])
                || (answer.len() >= 2 && answer[answer.len() - 2] == 0x61);
            inner.selected = (ok && cmd.len() >= 5 + len).then(|| cmd[5..5 + len].to_vec());
        }
        Ok(answer)
    }
    fn feature_pinpad_verify(&self) -> bool {
        false
    }
    fn feature_pinpad_modify(&self) -> bool {
        false
    }
    fn pinpad_verify(
        &mut self,
        _pin: PinType,
        _caps: &Option<CardCaps>,
    ) -> Result<Vec<u8>, SmartcardError> {
        Err(SmartcardError::Error(t!("security-keys-no-pinpad").into()))
    }
    fn pinpad_modify(
        &mut self,
        _pin: PinType,
        _caps: &Option<CardCaps>,
    ) -> Result<Vec<u8>, SmartcardError> {
        Err(SmartcardError::Error(t!("security-keys-no-pinpad").into()))
    }
    fn was_reset(&self) -> bool {
        false
    }
}

/// The key held to the device, while it's in use; and the search.
struct State {
    tag: Option<Arc<Shared>>,
    /// The platform is looking for, or holding, a key held to the device.
    nfc_open: bool,
    waiting: Option<Waiting>,
    /// `Tap`s open now, on any thread.
    taps: usize,
    /// When a `Tap` or the key held to the device was last used.
    used: Option<Instant>,
    reaper: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    tag: None,
    nfc_open: false,
    waiting: None,
    taps: 0,
    used: None,
    reaper: false,
});

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn used() {
    state().used = Some(Instant::now());
}

thread_local! {
    /// How many `Tap`s are open on this thread.
    static TAP: Cell<usize> = const { Cell::new(0) };
    /// A wait in this thread's `Tap` came to nothing (cancelled, or no key
    /// came): the rest of its work isn't asked for the key again.
    static GAVE_UP: Cell<bool> = const { Cell::new(false) };
}

/// Raised by `cancel`: the key being waited for no longer is.
static CANCEL: AtomicBool = AtomicBool::new(false);

/// Someone is waiting on this thread's work: a key may be asked for. Held
/// for the work's length, on its thread.
pub struct Tap {
    platform: &'static dyn Platform,
    /// Not `Send`: it belongs to its thread.
    _thread: std::marker::PhantomData<*const ()>,
}

impl Tap {
    pub fn new() -> Self {
        Self::on(platform())
    }

    fn on(platform: &'static dyn Platform) -> Self {
        TAP.with(|t| {
            if t.get() == 0 {
                GAVE_UP.with(|g| g.set(false));
            }
            t.set(t.get() + 1)
        });
        state().taps += 1;
        Self {
            platform,
            _thread: std::marker::PhantomData,
        }
    }
}

impl Default for Tap {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Tap {
    fn drop(&mut self) {
        TAP.with(|t| t.set(t.get().saturating_sub(1)));
        let mut s = state();
        s.taps = s.taps.saturating_sub(1);
        s.used = Some(Instant::now());
        if s.taps == 0 && s.nfc_open && !s.reaper {
            s.reaper = true;
            let platform = self.platform;
            crate::sys::thread::Builder::new()
                .name("picacho-key-grace".into())
                .spawn(move || reap(platform))
                .ok();
        }
    }
}

/// Stops waiting for a key (the person's Cancel).
pub fn cancel() {
    CANCEL.store(true, Ordering::Relaxed);
}

/// Lets go of the key held to the device once no `Tap` has used it for
/// `GRACE`.
fn reap(platform: &'static dyn Platform) {
    loop {
        crate::sys::thread::sleep(Duration::from_millis(500));
        let mut s = state();
        if !s.nfc_open {
            s.reaper = false;
            return;
        }
        if s.taps == 0 && s.used.is_none_or(|u| u.elapsed() >= GRACE) {
            s.tag = None;
            s.nfc_open = false;
            s.reaper = false;
            drop(s);
            platform.nfc_end(None);
            return;
        }
    }
}

/// Whether a `Tap` is open on this thread.
fn tapping() -> bool {
    TAP.with(|t| t.get() > 0)
}

/// What the person is asked to do now, while a key is waited for.
pub fn waiting() -> Option<Waiting> {
    state().waiting
}

/// Whether the system shows its own sheet while a key is waited for.
pub fn system_sheet() -> bool {
    platform().system_sheet()
}

/// Whether keys can be used here at all: phones and tablets that reach
/// them over USB or NFC; computers through `pcsc`. Asked once.
pub fn supported() -> bool {
    static SUPPORTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SUPPORTED.get_or_init(|| {
        let p = platform();
        cfg!(any(target_os = "android", target_os = "ios"))
            && (p.usb_available() || p.nfc() != Nfc::Missing)
    })
}

/// This device's way to keys.
fn platform() -> &'static dyn Platform {
    #[cfg(target_os = "android")]
    return &crate::android::cards::ANDROID;
    #[cfg(target_os = "ios")]
    return &crate::ios::cards::IOS;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    &Nowhere
}

/// A computer's: none (it has the smart card service).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
struct Nowhere;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Platform for Nowhere {
    fn usb_available(&self) -> bool {
        false
    }
    fn usb_readers(&self) -> Vec<String> {
        Vec::new()
    }
    fn usb_open(&self, _: &str) -> Result<Box<dyn Link>, String> {
        Err(t!("security-keys-not-on-this-device").into())
    }
    fn nfc(&self) -> Nfc {
        Nfc::Missing
    }
    fn nfc_begin(&self, _: &str) -> bool {
        false
    }
    fn nfc_poll(&self) -> NfcState {
        NfcState::Ended
    }
    fn nfc_link(&self) -> Box<dyn Link> {
        unreachable!("never connected")
    }
    fn nfc_end(&self, _: Option<&str>) {}
    fn system_sheet(&self) -> bool {
        false
    }
}

type Cards = Vec<Box<dyn CardBackend + Send + Sync>>;

/// The keys reachable now: those plugged in, and the one held to the
/// device. With none, inside a `Tap`, one is waited for.
pub fn cards() -> Result<Cards, SmartcardError> {
    cards_on(platform())
}

fn cards_on(p: &'static dyn Platform) -> Result<Cards, SmartcardError> {
    let mut out = plugged_in(p)?;
    if let Some(tag) = held(p) {
        out.push(Box::new(ApduCard {
            shared: tag,
            tag: true,
        }));
    }
    if out.is_empty() && tapping() && !GAVE_UP.with(Cell::get) {
        let waited = wait_for_key(p);
        if waited.is_err() {
            GAVE_UP.with(|g| g.set(true));
        }
        return waited;
    }
    Ok(out)
}

fn plugged_in(p: &dyn Platform) -> Result<Cards, SmartcardError> {
    let mut out: Cards = Vec::new();
    let mut failure = None;
    for name in p.usb_readers() {
        match p.usb_open(&name) {
            Ok(link) => out.push(Box::new(ApduCard {
                shared: Shared::new(link),
                tag: false,
            })),
            Err(e) => failure = Some(e),
        }
    }
    match failure {
        Some(e) if out.is_empty() => Err(SmartcardError::SmartCardConnectionError(e)),
        _ => Ok(out),
    }
}

/// The key held to the device, while it's connected.
fn held(p: &dyn Platform) -> Option<Arc<Shared>> {
    let mut s = state();
    let tag = s.tag.clone()?;
    if !tag.lock().lost && p.nfc_poll() == NfcState::Connected {
        return Some(tag);
    }
    s.tag = None;
    None
}

fn cancelled() -> SmartcardError {
    SmartcardError::Error(t!("security-keys-cancelled").into())
}

/// Waits for a key to be held to the device or plugged in, until `WAIT`
/// or the `Tap` is cancelled.
fn wait_for_key(p: &'static dyn Platform) -> Result<Cards, SmartcardError> {
    CANCEL.store(false, Ordering::Relaxed);
    let nfc = p.nfc();
    // A search left open (by an earlier `Tap`'s grace) starts over.
    {
        let mut s = state();
        if s.nfc_open {
            s.nfc_open = false;
            s.tag = None;
            drop(s);
            p.nfc_end(None);
        }
    }
    let mut looking = nfc == Nfc::On && p.nfc_begin(t!("security-keys-hold-to-device"));
    {
        let mut s = state();
        s.nfc_open = looking;
        s.waiting = Some(if looking {
            Waiting::Hold
        } else {
            Waiting::PlugIn
        });
    }
    let _waiting = ClearWaiting;
    let deadline = Instant::now() + WAIT;
    loop {
        if CANCEL.load(Ordering::Relaxed) {
            end_search(p, looking, None);
            return Err(cancelled());
        }
        if looking {
            match p.nfc_poll() {
                NfcState::Connected => {
                    let tag = Shared::new(p.nfc_link());
                    let mut s = state();
                    s.tag = Some(tag.clone());
                    s.used = Some(Instant::now());
                    return Ok(vec![Box::new(ApduCard {
                        shared: tag,
                        tag: true,
                    })]);
                }
                NfcState::Cancelled => {
                    end_search(p, looking, None);
                    return Err(cancelled());
                }
                NfcState::Ended => {
                    // The sheet timed out (iOS gives it a minute): a key
                    // may still be plugged in.
                    state().nfc_open = false;
                    looking = false;
                }
                NfcState::Looking => {}
            }
        }
        if !p.usb_readers().is_empty() {
            end_search(p, looking, None);
            let found = plugged_in(p)?;
            if !found.is_empty() {
                return Ok(found);
            }
        }
        if Instant::now() >= deadline {
            let error = t!("security-keys-none-found");
            end_search(p, looking, Some(error));
            return Err(SmartcardError::Error(
                match nfc {
                    Nfc::Off => t!("security-keys-none-found-nfc-off"),
                    _ => error,
                }
                .into(),
            ));
        }
        crate::sys::thread::sleep(POLL);
    }
}

fn end_search(p: &dyn Platform, looking: bool, error: Option<&str>) {
    if looking {
        let mut s = state();
        s.nfc_open = false;
        s.tag = None;
        drop(s);
        p.nfc_end(error);
    }
}

/// Clears what the person is asked to do once the wait is over.
struct ClearWaiting;
impl Drop for ClearWaiting {
    fn drop(&mut self) {
        state().waiting = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// A card answering every command with its data and 9000, noting the
    /// commands.
    struct Echo {
        sent: Arc<Mutex<Vec<Vec<u8>>>>,
        extended: bool,
    }
    impl Link for Echo {
        fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>, String> {
            self.sent.lock().unwrap().push(apdu.to_vec());
            Ok(vec![0x90, 0x00])
        }
        fn extended(&self) -> bool {
            self.extended
        }
    }

    /// A phone: a key comes after `after` polls, by NFC or USB.
    struct Phone {
        polls: AtomicUsize,
        after: usize,
        usb: bool,
        nfc: Nfc,
        ended: AtomicUsize,
        sent: Arc<Mutex<Vec<Vec<u8>>>>,
    }
    impl Phone {
        fn leak(after: usize, usb: bool, nfc: Nfc) -> &'static Phone {
            Box::leak(Box::new(Phone {
                polls: AtomicUsize::new(0),
                after,
                usb,
                nfc,
                ended: AtomicUsize::new(0),
                sent: Arc::default(),
            }))
        }
        fn there(&self) -> bool {
            self.polls.load(Ordering::SeqCst) >= self.after
        }
    }
    impl Platform for Phone {
        fn usb_available(&self) -> bool {
            self.usb
        }
        fn usb_readers(&self) -> Vec<String> {
            if self.usb && self.there() {
                vec!["key".into()]
            } else {
                Vec::new()
            }
        }
        fn usb_open(&self, _: &str) -> Result<Box<dyn Link>, String> {
            Ok(Box::new(Echo {
                sent: self.sent.clone(),
                extended: true,
            }))
        }
        fn nfc(&self) -> Nfc {
            self.nfc
        }
        fn nfc_begin(&self, _: &str) -> bool {
            true
        }
        fn nfc_poll(&self) -> NfcState {
            let polls = self.polls.fetch_add(1, Ordering::SeqCst) + 1;
            if !self.usb && polls >= self.after {
                NfcState::Connected
            } else {
                NfcState::Looking
            }
        }
        fn nfc_link(&self) -> Box<dyn Link> {
            Box::new(Echo {
                sent: self.sent.clone(),
                extended: false,
            })
        }
        fn nfc_end(&self, _: Option<&str>) {
            self.ended.fetch_add(1, Ordering::SeqCst);
        }
        fn system_sheet(&self) -> bool {
            false
        }
    }

    /// The tests share the one search state: one at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn a_key_is_waited_for_only_inside_a_tap() {
        let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let phone = Phone::leak(3, false, Nfc::On);
        // Outside one: nothing is there, and nothing is asked for.
        assert!(cards_on(phone).unwrap().is_empty());
        assert_eq!(phone.polls.load(Ordering::SeqCst), 0);
        {
            let _tap = Tap::on(phone);
            let found = cards_on(phone).unwrap();
            assert_eq!(found.len(), 1);
            // Held to the phone, it takes short APDUs only.
            let caps = found[0].limit_card_caps(CardCaps::new(true, true, 2048, 2048, 127, 127));
            assert!(!caps.ext_support());
            assert_eq!(caps.max_cmd_bytes(), 255);
            // Found again, while it's held there, without another search.
            assert_eq!(cards_on(phone).unwrap().len(), 1);
        }
        // Within the grace, work after the tap still reaches it.
        assert_eq!(cards_on(phone).unwrap().len(), 1);
        crate::sys::thread::sleep(GRACE + Duration::from_secs(1));
        assert_eq!(phone.ended.load(Ordering::SeqCst), 1);
        assert!(state().tag.is_none() && !state().nfc_open);
    }

    #[test]
    fn a_key_plugged_in_ends_the_search_and_cancelling_stops_it() {
        let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let phone = Phone::leak(2, true, Nfc::On);
        {
            let _tap = Tap::on(phone);
            let found = cards_on(phone).unwrap();
            assert_eq!(found.len(), 1);
            assert!(phone.ended.load(Ordering::SeqCst) >= 1);
            assert!(waiting().is_none());
        }
        let never = Phone::leak(usize::MAX, true, Nfc::Off);
        let _tap = Tap::on(never);
        crate::sys::thread::spawn(|| {
            crate::sys::thread::sleep(Duration::from_millis(300));
            cancel();
        });
        let started = Instant::now();
        assert!(cards_on(never).is_err());
        assert!(started.elapsed() < WAIT);
        // The rest of the work isn't asked for the key again.
        assert!(cards_on(never).unwrap().is_empty());
    }

    #[test]
    fn another_application_is_selected_again_before_use() {
        let sent = Arc::new(Mutex::new(Vec::new()));
        let shared = Shared::new(Box::new(Echo {
            sent: sent.clone(),
            extended: false,
        }));
        let openpgp = [0xd2, 0x76, 0x00, 0x01, 0x24, 0x01];
        let piv = [0xa0, 0x00, 0x00, 0x03, 0x08];
        let mut a = ApduCard {
            shared: shared.clone(),
            tag: false,
        };
        let mut b = ApduCard { shared, tag: false };
        drop(a.transaction(Some(&openpgp)).unwrap());
        drop(a.transaction(Some(&openpgp)).unwrap());
        assert_eq!(sent.lock().unwrap().len(), 1, "selected once");
        b.transaction(None).unwrap().select(&piv).unwrap();
        drop(a.transaction(Some(&openpgp)).unwrap());
        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 3);
        assert_eq!(sent[2][5..11], openpgp);
    }
}
