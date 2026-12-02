//! Right-to-left layouts: the window mirrored for Arabic, Hebrew, Persian
//! and Urdu (or as Settings chose), what stays put, and Settings' choice.
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

#[gpui::test]
fn a_right_to_left_window_is_mirrored(cx: &mut TestAppContext) {
    let (_view, cx, _store) = two_accounts(cx);
    frame(cx);
    let width = cx.update(|w, _| w.viewport_size().width);
    let sidebar = cx.debug_bounds("sidebar").expect("sidebar");
    let list = cx.debug_bounds("message-list").expect("message list");
    assert!(
        sidebar.left() < list.left(),
        "left to right, the sidebar leads on the left"
    );

    cx.update(|_, cx| cx.set_layout_direction(gpui::LayoutDirection::RightToLeft));
    frame(cx);
    let mirrored_sidebar = cx.debug_bounds("sidebar").expect("sidebar");
    let mirrored_list = cx.debug_bounds("message-list").expect("message list");
    assert!(
        mirrored_sidebar.left() > mirrored_list.left(),
        "right to left, the sidebar leads on the right"
    );
    // The same boxes, each where its mirror image is.
    assert_eq!(mirrored_sidebar.size, sidebar.size);
    assert_eq!(mirrored_sidebar.right(), width - sidebar.left());
    assert_eq!(mirrored_list.right(), width - list.left());
}

#[gpui::test]
fn settings_chooses_the_layout_direction(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    act(&view, Action::SetLayoutDirection("rtl".into()), cx);
    frame(cx);
    assert_eq!(
        store
            .preference(crate::i18n::DIRECTION_PREFERENCE)
            .as_deref(),
        Some("rtl")
    );
    cx.update(|w, cx| {
        assert_eq!(cx.layout_direction(), gpui::LayoutDirection::RightToLeft);
        assert_eq!(w.layout_direction(), gpui::LayoutDirection::RightToLeft);
    });
    // Anything but the two directions is the language's again.
    act(&view, Action::SetLayoutDirection("upside-down".into()), cx);
    frame(cx);
    assert_eq!(
        store
            .preference(crate::i18n::DIRECTION_PREFERENCE)
            .as_deref(),
        Some("")
    );
    cx.update(|_, cx| assert_eq!(cx.layout_direction(), gpui::LayoutDirection::LeftToRight));
}

#[test]
fn icons_that_point_the_way_text_reads_are_mirrored() {
    for name in [
        "chevron-right",
        "arrow-left",
        "reply",
        "reply-all",
        "forward",
        "send",
        "list",
    ] {
        assert!(mirrors_in_rtl(name), "{name}");
    }
    for name in [
        "clock",
        "lock",
        "trash",
        "arrow-up",
        "chevron-down",
        "search",
        "star",
    ] {
        assert!(!mirrors_in_rtl(name), "{name}");
    }
}
