//! OpenPGP cards and PIV keys on iPhones and iPads (`sync::phone_cards`):
//! plugged into the USB-C port, through CryptoTokenKit's smart card slots
//! (packaging/ios/SmartCards.swift), or held to the iPhone, through the
//! same Core NFC session as Proton's security keys
//! (packaging/ios/SecurityKeys.swift), which iOS shows its own sheet for.
//! Info.plist's select identifiers list the OpenPGP and PIV applications,
//! so iOS hands over keys that have them. USB-C needs the managed smart card
//! entitlement; a build signed without it lists no slots, and keys work
//! over NFC only.
use crate::sync::phone_cards::{Link, Nfc, NfcState, Platform};

unsafe extern "C" {
    /// Whether CryptoTokenKit's slot manager is there (the entitlement).
    fn picacho_ios_cards_available() -> bool;
    fn picacho_ios_cards_slots(out: *mut u8, cap: usize) -> isize;
    fn picacho_ios_cards_open(name: *const u8, len: usize) -> i64;
    fn picacho_ios_cards_transmit(
        id: i64,
        apdu: *const u8,
        len: usize,
        out: *mut u8,
        cap: usize,
    ) -> isize;
    fn picacho_ios_cards_close(id: i64);
    fn picacho_ios_nfc_available() -> bool;
    fn picacho_ios_nfc_begin(
        message: *const u8,
        len: usize,
        not_key: *const u8,
        not_key_len: usize,
        hold_still: *const u8,
        hold_still_len: usize,
    ) -> bool;
    fn picacho_ios_nfc_poll() -> i32;
    fn picacho_ios_nfc_transceive(apdu: *const u8, len: usize, out: *mut u8, cap: usize) -> isize;
    fn picacho_ios_nfc_end(error: *const u8, len: usize);
}

/// The longest answer to one APDU: an extended one's 65,536 bytes and the
/// status word.
const MOST: usize = 65_538;
/// The most slot names read: a few lines.
const MOST_SLOTS: usize = 4096;

pub(crate) struct Ios;

pub(crate) static IOS: Ios = Ios;

impl Platform for Ios {
    fn usb_available(&self) -> bool {
        // Safety: no arguments.
        unsafe { picacho_ios_cards_available() }
    }
    fn usb_readers(&self) -> Vec<String> {
        let mut out = vec![0u8; MOST_SLOTS];
        // Safety: `out` is valid for `MOST_SLOTS` bytes; Swift writes at
        // most that.
        let n = unsafe { picacho_ios_cards_slots(out.as_mut_ptr(), MOST_SLOTS) };
        let Ok(n) = usize::try_from(n) else {
            return Vec::new();
        };
        out.truncate(n.min(MOST_SLOTS));
        String::from_utf8_lossy(&out)
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect()
    }

    fn usb_open(&self, name: &str) -> Result<Box<dyn Link>, String> {
        // Safety: `name` is valid for the call; Swift copies it.
        let id = unsafe { picacho_ios_cards_open(name.as_ptr(), name.len()) };
        if id <= 0 {
            return Err(t!("security-keys-connection-lost").into());
        }
        Ok(Box::new(Plugged { id }))
    }

    fn nfc(&self) -> Nfc {
        // Safety: no arguments.
        if unsafe { picacho_ios_nfc_available() } {
            Nfc::On
        } else {
            Nfc::Missing
        }
    }

    fn nfc_begin(&self, prompt: &str) -> bool {
        let not_key = t!("ios-keys-that-isnt-a-security-key");
        let hold_still = t!("ios-keys-hold-your-security-key-still");
        // Safety: the strings are valid for the call; Swift copies them.
        unsafe {
            picacho_ios_nfc_begin(
                prompt.as_ptr(),
                prompt.len(),
                not_key.as_ptr(),
                not_key.len(),
                hold_still.as_ptr(),
                hold_still.len(),
            )
        }
    }

    fn nfc_poll(&self) -> NfcState {
        // Safety: no arguments.
        match unsafe { picacho_ios_nfc_poll() } {
            0 => NfcState::Looking,
            1 => NfcState::Connected,
            2 => NfcState::Cancelled,
            _ => NfcState::Ended,
        }
    }

    fn nfc_link(&self) -> Box<dyn Link> {
        Box::new(Held)
    }

    fn nfc_end(&self, error: Option<&str>) {
        let error = error.unwrap_or_default();
        // Safety: `error` is valid for the call.
        unsafe { picacho_ios_nfc_end(error.as_ptr(), error.len()) };
    }

    fn system_sheet(&self) -> bool {
        true
    }
}

/// An answer read into `MOST` bytes, `n` long, as data and status word.
fn answer(mut out: Vec<u8>, n: isize) -> Result<Vec<u8>, String> {
    match usize::try_from(n) {
        Ok(n) if (2..=MOST).contains(&n) => {
            out.truncate(n);
            Ok(out)
        }
        _ => Err(t!("security-keys-connection-lost").into()),
    }
}

/// A key plugged in, its card's session open.
struct Plugged {
    id: i64,
}

impl Link for Plugged {
    fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>, String> {
        let mut out = vec![0u8; MOST];
        // Safety: `apdu` and `out` are valid for the call, `out` for `MOST`
        // bytes; Swift writes at most that.
        let n = unsafe {
            picacho_ios_cards_transmit(self.id, apdu.as_ptr(), apdu.len(), out.as_mut_ptr(), MOST)
        };
        answer(out, n)
    }
    fn extended(&self) -> bool {
        false
    }
}

impl Drop for Plugged {
    fn drop(&mut self) {
        // Safety: the handle Swift gave, let go of once.
        unsafe { picacho_ios_cards_close(self.id) };
    }
}

/// The key held to the iPhone.
struct Held;

impl Link for Held {
    fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>, String> {
        let mut out = vec![0u8; MOST];
        // Safety: as above.
        let n = unsafe {
            picacho_ios_nfc_transceive(apdu.as_ptr(), apdu.len(), out.as_mut_ptr(), MOST)
        };
        answer(out, n)
    }
    fn extended(&self) -> bool {
        false
    }
}
