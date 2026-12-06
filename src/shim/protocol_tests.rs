use super::*;
use std::ffi::OsString;

fn decoded(text: &str) -> Option<usize> {
    decode(&OsString::from(text))
}

#[test]
fn handles_round_trip() {
    for handle in [4, 0x1f8, 0x7ffc, 0xffff_fffc] {
        assert_eq!(decoded(&encode(handle)), Some(handle));
    }
}

#[test]
fn refuses_what_isnt_a_kernel_handle() {
    // Empty, signs, spaces, leading zeros, hex, non-ASCII digits.
    for text in ["", "-4", "+4", " 4", "4 ", "04", "0x10", "٤", "4\n"] {
        assert_eq!(decoded(text), None, "{text:?}");
    }
    // Zero, low bits set, pseudo-handles, beyond 32 bits, too long.
    for text in [
        "0",
        "1",
        "6",
        "4294967295",
        "18446744073709551615",
        "4294967296",
        "12345678912",
    ] {
        assert_eq!(decoded(text), None, "{text:?}");
    }
}

#[cfg(unix)]
#[test]
fn refuses_text_that_isnt_unicode() {
    use std::os::unix::ffi::OsStringExt as _;
    assert_eq!(decode(&OsString::from_vec(vec![b'4', 0xff])), None);
}
