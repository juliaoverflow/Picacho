use super::*;

#[test]
fn reminders_cross_between_seconds_and_tutas_triggers() {
    for (seconds, trigger) in [
        (0, "0M"),
        (600, "10M"),
        (3600, "1H"),
        (5400, "90M"),
        (86_400, "1D"),
        (2 * 86_400, "2D"),
        (7 * 86_400, "1W"),
    ] {
        assert_eq!(trigger_of(seconds).as_deref(), Some(trigger), "{seconds}");
        assert_eq!(seconds_of(trigger), Some(seconds), "{trigger}");
    }
    assert_eq!(trigger_of(-60), None, "after the start");
    assert_eq!(trigger_of(90), None, "not whole minutes");
    for bad in ["", "M", "10", "10S", "-5M", "x1H", "99999999999W"] {
        assert_eq!(seconds_of(bad), None, "{bad:?}");
    }
}

#[test]
fn settings_are_read_with_their_bounds() {
    let mut g = Entity::new()
        .with(COLOR, "#3A86FF")
        .with(NAME, "  Team  ")
        .with(SOURCE_URL, "https://example.org/team.ics");
    g.set_refs(GROUP, &["grp1".to_owned()]);
    g.set_aggregates(
        DEFAULT_ALARMS,
        ["10M", "1D", "10M", "bogus"]
            .into_iter()
            .map(|t| Entity::new().with(ALARM_TRIGGER, t))
            .collect(),
    );
    let s = setting_of(&g).unwrap();
    assert_eq!(s.group, "grp1");
    assert_eq!(s.color.as_deref(), Some("#3a86ff"));
    assert_eq!(s.name.as_deref(), Some("Team"));
    assert_eq!(
        s.source_url.as_deref(),
        Some("https://example.org/team.ics")
    );
    assert_eq!(s.default_alarms, [600, 86_400, 600]);
    let mut bare = Entity::new().with(COLOR, "not a colour");
    bare.set_refs(GROUP, &["grp2".to_owned()]);
    let s = setting_of(&bare).unwrap();
    assert_eq!((s.color, s.name, s.source_url), (None, None, None));
    assert!(setting_of(&Entity::new()).is_none(), "no calendar named");
}

#[test]
fn subscription_addresses_are_checked() {
    assert!(source_address("webcal://example.org/h.ics").is_ok());
    assert!(source_address(" https://example.org/h.ics ").is_ok());
    assert!(source_address("file:///etc/passwd").is_err());
    assert!(source_address(&format!("https://example.org/{}", "a".repeat(MAX_URL))).is_err());
}
