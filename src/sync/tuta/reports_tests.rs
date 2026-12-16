use super::*;

#[test]
fn report_moved_is_tutas_setting() {
    for r in [
        ReportMoved::Ask,
        ReportMoved::Automatically,
        ReportMoved::Never,
    ] {
        assert_eq!(ReportMoved::from_number(r.number()), r);
    }
    assert_eq!(ReportMoved::from_number(0), ReportMoved::Ask);
    assert_eq!(ReportMoved::from_number(1), ReportMoved::Automatically);
    assert_eq!(ReportMoved::from_number(3), ReportMoved::Never);
    // Values Tuta may add later are asked about, never reported unasked.
    assert_eq!(ReportMoved::from_number(2), ReportMoved::Ask);
    assert_eq!(ReportMoved::from_number(99), ReportMoved::Ask);
}

#[test]
fn one_click_links_are_https_only() {
    assert_eq!(
        one_click_link(" https://news.example/u?t=abc ").unwrap(),
        "https://news.example/u?t=abc"
    );
    for bad in [
        "",
        "http://news.example/u",
        "mailto:unsubscribe@news.example",
        "https://user:pass@news.example/u",
        "https://user@news.example/u",
        "javascript:alert(1)",
        "not a link",
    ] {
        assert!(one_click_link(bad).is_err(), "{bad}");
    }
    let long = format!("https://news.example/{}", "a".repeat(MAX_LINK));
    assert!(one_click_link(&long).is_err());
}
