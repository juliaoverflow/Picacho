//! What Picacho's console shim (`picacho-cli`, `src/shim/main.rs`) and the
//! Picacho it starts (`display/console_shim.rs`, Windows) agree on. Both
//! include this file: it uses nothing of either.
//!
//! On Windows the shim makes an inheritable, manual-reset event and passes
//! its handle to Picacho in [`RELEASE_VAR`]. Picacho signals it when it
//! turns out to be a window rather than a command, so the shim returns at
//! once instead of holding the console until the window closes.

use std::ffi::OsStr;

/// The environment variable the shim names its release event's handle in,
/// as decimal digits ([`encode`]).
pub const RELEASE_VAR: &str = "PICACHO_CONSOLE_SHIM_RELEASE";

/// The most digits a handle is written with: Windows' kernel handles fit in
/// 32 bits on every architecture (so 32- and 64-bit processes can share
/// them), at most ten digits.
const MAX_DIGITS: usize = 10;

/// `handle` as [`RELEASE_VAR`] carries it.
pub fn encode(handle: usize) -> String {
    handle.to_string()
}

/// The handle [`RELEASE_VAR`] names, read strictly: one to [`MAX_DIGITS`]
/// ASCII digits without a leading zero, a value within 32 bits, not zero
/// and a multiple of four (a kernel handle's low two bits are never set;
/// pseudo-handles such as the current process's `-1` are refused).
pub fn decode(value: &OsStr) -> Option<usize> {
    let text = value.to_str()?;
    if text.is_empty()
        || text.len() > MAX_DIGITS
        || text.starts_with('0')
        || !text.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let handle = text.parse::<u32>().ok()?;
    if handle == 0 || handle % 4 != 0 {
        return None;
    }
    usize::try_from(handle).ok()
}

#[cfg(test)]
#[path = "protocol_tests.rs"]
mod tests;
