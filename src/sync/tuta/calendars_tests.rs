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

fn invitation(
    group_type: Option<safe_email_bridge::keys::GroupType>,
    capability: Option<ShareCapability>,
) -> safe_email_bridge::groups::ReceivedInvitation {
    safe_email_bridge::groups::ReceivedInvitation {
        id: IdTuple::new("list", "inv1"),
        shared_group: "grp1".into(),
        shared_group_key: safe_email_bridge::crypto::AesKey::generate(),
        shared_group_key_version: 0,
        shared_group_name: "  Team\u{202E}gnp.exe \n".into(),
        inviter_address: "bo@tuta.com".into(),
        inviter_name: "Bo\u{0007}".into(),
        invitee_address: "ana@tuta.com".into(),
        capability,
        group_type,
    }
}

#[test]
fn received_invitations_are_calendars_shown_safely() {
    use safe_email_bridge::keys::GroupType;
    let cal = GroupType::Calendar;
    let r = received_of(
        invitation(Some(GroupType::Calendar), Some(ShareCapability::Invite)),
        cal,
    )
    .unwrap();
    assert_eq!(r.id, IdTuple::new("list", "inv1"));
    assert_eq!(r.group, "grp1");
    assert_eq!(r.name, "Teamgnp.exe", "no direction overrides or controls");
    assert_eq!(r.inviter_name, "Bo");
    assert_eq!(r.inviter_address, "bo@tuta.com");
    assert_eq!(r.capability, ShareCapability::Invite);
    let unknown = received_of(invitation(Some(GroupType::Calendar), None), cal).unwrap();
    assert_eq!(unknown.capability, ShareCapability::Read, "the least");
    for other in [
        Some(GroupType::Template),
        Some(GroupType::ContactList),
        None,
    ] {
        assert!(
            received_of(invitation(other, None), cal).is_none(),
            "{other:?}"
        );
    }
    let mut no_group = invitation(Some(GroupType::Calendar), None);
    no_group.shared_group.clear();
    assert!(received_of(no_group, cal).is_none());
}

/// Invitations to contact lists are read apart from calendars'.
#[test]
fn received_list_invitations_are_lists_alone() {
    use safe_email_bridge::keys::GroupType;
    let list = GroupType::ContactList;
    let r = received_of(
        invitation(Some(GroupType::ContactList), Some(ShareCapability::Write)),
        list,
    )
    .unwrap();
    assert_eq!(r.capability, ShareCapability::Write);
    assert_eq!(r.name, "Teamgnp.exe");
    assert!(received_of(invitation(Some(GroupType::Calendar), None), list).is_none());
}

#[test]
fn shown_text_is_cut_at_a_character() {
    assert_eq!(shown_text("  plain  ", 64), "plain");
    assert_eq!(shown_text("ééé", 5), "éé", "a two-byte character not split");
    assert_eq!(shown_text("a\u{2066}b\u{200F}c", 64), "abc");
    assert_eq!(shown_text(&"x".repeat(1000), MAX_NAME).len(), MAX_NAME);
}

#[test]
fn capabilities_read_from_tutas_numbers() {
    assert_eq!(capability_of(Some(0)), ShareCapability::Read);
    assert_eq!(capability_of(Some(1)), ShareCapability::Write);
    assert_eq!(capability_of(Some(2)), ShareCapability::Invite);
    assert_eq!(capability_of(Some(9)), ShareCapability::Read);
    assert_eq!(capability_of(None), ShareCapability::Read);
}
