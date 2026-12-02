use super::*;
use gpui::TestAppContext;

fn clipboard(cx: &TestAppContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|c| c.text())
}

#[test]
fn only_short_codes_without_control_characters_are_copied() {
    assert!(acceptable("482913"));
    assert!(acceptable("A1B2-C3"));
    assert!(acceptable(&"9".repeat(MAX_LEN)));
    assert!(!acceptable(""));
    assert!(!acceptable(&"9".repeat(MAX_LEN + 1)));
    assert!(!acceptable("482913\n"));
    assert!(!acceptable("48\r2913"));
    assert!(!acceptable("\u{1b}[31m482913"));
    assert!(!acceptable("482\u{0}913"));
}

#[gpui::test]
fn a_refused_code_leaves_the_clipboard_alone(cx: &mut TestAppContext) {
    cx.write_to_clipboard(ClipboardItem::new_string("mine".into()));
    assert!(!cx.update(|cx| copy("482913\nrm -rf ~", cx)));
    assert!(!cx.update(|cx| copy("", cx)));
    assert_eq!(clipboard(cx).as_deref(), Some("mine"));
}

#[gpui::test]
fn a_copied_code_is_cleared_once_it_expires(cx: &mut TestAppContext) {
    assert!(cx.update(|cx| copy("482913", cx)));
    assert_eq!(clipboard(cx).as_deref(), Some("482913"));
    cx.executor()
        .advance_clock(LIFETIME - std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(clipboard(cx).as_deref(), Some("482913"), "not yet");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(clipboard(cx).unwrap_or_default(), "");
}

#[gpui::test]
fn something_copied_since_is_left_on_the_clipboard(cx: &mut TestAppContext) {
    assert!(cx.update(|cx| copy("482913", cx)));
    cx.write_to_clipboard(ClipboardItem::new_string("a note".into()));
    cx.executor().advance_clock(LIFETIME);
    cx.run_until_parked();
    assert_eq!(clipboard(cx).as_deref(), Some("a note"));
}

#[gpui::test]
fn a_later_code_lasts_its_own_lifetime(cx: &mut TestAppContext) {
    assert!(cx.update(|cx| copy("482913", cx)));
    cx.executor().advance_clock(LIFETIME / 2);
    cx.run_until_parked();
    assert!(cx.update(|cx| copy("482913", cx)));
    // The first copy's expiry: the same code, copied again, stays.
    cx.executor().advance_clock(LIFETIME / 2);
    cx.run_until_parked();
    assert_eq!(clipboard(cx).as_deref(), Some("482913"));
    cx.executor().advance_clock(LIFETIME / 2);
    cx.run_until_parked();
    assert_eq!(clipboard(cx).unwrap_or_default(), "");
}
