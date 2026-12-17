use super::*;
use protected_email_bridge::crypto::UnlockedKey;

fn ring() -> KeyRing {
    let armored = pcrypto::generate_key("Ana <ana@proton.me>", b"pass").unwrap();
    KeyRing::new(vec![UnlockedKey::unlock(&armored, b"pass").unwrap()])
}

fn member(id: &str, address: &str, email: &str, permissions: i64) -> Member {
    Member {
        id: id.into(),
        address_id: address.into(),
        email: email.into(),
        permissions,
        ..Default::default()
    }
}

fn invitation(id: &str, email: &str, status: i64, permissions: i64) -> ShareInvitation {
    ShareInvitation {
        id: id.into(),
        email: email.into(),
        status,
        permissions,
        ..Default::default()
    }
}

/// Members other than yourself, invitations waiting or declined; an
/// accepted invitation is its member already.
#[test]
fn shares_are_others_members_and_open_invitations() {
    let mine = HashSet::from(["addr-1".to_owned()]);
    let shares = share_entries(
        &[
            member("m-own", "addr-1", "ana@proton.me", permission::OWNS),
            member("m-bo", "addr-9", "bo@proton.me", permission::EDIT),
            member("../x", "addr-8", "evil@proton.me", permission::FULL_VIEW),
        ],
        &[
            invitation(
                "i-cy",
                "cy@proton.me",
                share_status::PENDING,
                permission::FULL_VIEW,
            ),
            invitation(
                "i-di",
                "di@proton.me",
                share_status::REJECTED,
                permission::EDIT,
            ),
            invitation(
                "i-bo",
                "bo@proton.me",
                share_status::ACCEPTED,
                permission::EDIT,
            ),
        ],
        &mine,
    );
    assert_eq!(
        shares,
        [
            CalendarShare {
                id: "m-bo".into(),
                email: "bo@proton.me".into(),
                writes: true,
                state: ShareState::Member,
            },
            CalendarShare {
                id: "i-cy".into(),
                email: "cy@proton.me".into(),
                writes: false,
                state: ShareState::Invited,
            },
            CalendarShare {
                id: "i-di".into(),
                email: "di@proton.me".into(),
                writes: true,
                state: ShareState::Declined,
            },
        ]
    );
}

#[test]
fn access_is_protons_presets() {
    assert_eq!(share_permissions(false), 96);
    assert_eq!(share_permissions(true), 112);
    assert!(permission::is_preset(share_permissions(false)));
    assert!(permission::is_preset(share_permissions(true)));
}

#[test]
fn addresses_and_purposes_are_checked() {
    assert_eq!(
        plain_address(" mailto:bo@proton.me ").unwrap(),
        "bo@proton.me"
    );
    assert!(plain_address("bo").is_err());
    assert!(plain_address("bo@proton.me, cy@proton.me").is_err());
    assert!(plain_address("bo@proton.me\r\nX: y").is_err());
    assert_eq!(clean_purpose("  ").unwrap(), None);
    assert_eq!(
        clean_purpose("Family\nphones  ").unwrap().as_deref(),
        Some("Family phones")
    );
    assert!(clean_purpose(&"x".repeat(MAX_PURPOSE + 1)).is_err());
}

/// A link made with the calendar's passphrase opens again from what
/// Proton keeps of it: the same address, with its key for every event.
#[test]
fn public_links_are_rebuilt_from_what_proton_keeps() {
    use protected_email_bridge::util::random_bytes;
    let r = ring();
    let passphrase = b64(random_bytes(32));
    let link = links::NewLink::generate(access_level::FULL, Some((&passphrase, "pid"))).unwrap();
    let body = link.body(&r.public_keys(), Some("Family")).unwrap();
    let kept = CalendarUrl {
        id: "U1".into(),
        access_level: access_level::FULL,
        encrypted_cache_key: body["EncryptedCacheKey"].as_str().unwrap().into(),
        encrypted_passphrase: body["EncryptedPassphrase"].as_str().map(str::to_owned),
        encrypted_purpose: body["EncryptedPurpose"].as_str().map(str::to_owned),
        ..Default::default()
    };
    let url = links::rebuild(spec::CALENDAR_PUBLIC_LINK_BASE_URL, &kept, &r, &passphrase).unwrap();
    assert!(
        url.starts_with("https://calendar.proton.me/api/calendar/v1/url/U1/calendar.ics?CacheKey=")
            && url.contains("&PassphraseKey="),
        "{url}"
    );
    assert_eq!(
        spec::classify_link(&url::Url::parse(&url).unwrap()),
        Some(spec::ProtonLink::PublicCalendar)
    );
    assert_eq!(link_purpose(&kept, &r), "Family");
    // Someone else's keys read no purpose (never the ciphertext).
    assert_eq!(link_purpose(&kept, &ring()), "");
    // Busy times alone: no key to the passphrase in the address.
    let limited = links::NewLink::generate(access_level::LIMITED, None).unwrap();
    let body = limited.body(&r.public_keys(), None).unwrap();
    assert!(body["EncryptedPassphrase"].is_null() && body["PassphraseID"].is_null());
}

/// An invitation's signature is over the passphrase's session key, in
/// the sharing context, and the key goes to the invitee alone.
#[test]
fn invitations_carry_the_passphrase_key_for_the_invitee() {
    let owner = ring();
    let invitee = ring();
    let p = SessionKey::generate();
    let context = SigContext::new(
        super::super::super::drive::SIG_CONTEXT_NOTATION,
        context::SHARING_INVITE,
        true,
    );
    let signature = sharing::invite_signature(&p, owner.first().unwrap(), &context).unwrap();
    let body = sharing::invite_body(
        "addr-1",
        &signature,
        &[(
            "bo@proton.me".into(),
            invitee.first().unwrap().public_key(),
            share_permissions(true),
        )],
        &p,
    )
    .unwrap();
    assert_eq!(body["AddressID"], "addr-1");
    assert_eq!(body["Members"][0]["Permissions"], 112);
    let packet = b64_decode(body["Members"][0]["PassphraseKeyPacket"].as_str().unwrap()).unwrap();
    assert!(invitee.decrypt_session_key(&packet).is_ok());
    assert!(owner.decrypt_session_key(&packet).is_err());
}

/// An invitation shows who shares what, one line each, and whether it
/// may be changed.
#[test]
fn invitations_to_shared_calendars_read_as_one_line_each() {
    use protected_email_bridge::calendar::model::ShareInvitationCalendar;
    let shown = shared_invitation(ShareInvitation {
        id: "i1".into(),
        calendar_id: "c1".into(),
        email: "ana@proton.me".into(),
        permissions: permission::EDIT,
        calendar: Some(ShareInvitationCalendar {
            name: "Team\r\nX-Evil: 1".into(),
            sender_email: "bo@proton.me".into(),
            ..Default::default()
        }),
        ..Default::default()
    });
    assert_eq!(shown.name, "Team  X-Evil: 1");
    assert_eq!(
        (shown.from.as_str(), shown.to.as_str()),
        ("bo@proton.me", "ana@proton.me")
    );
    assert!(shown.writes);
    assert_eq!((shown.id.as_str(), shown.calendar.as_str()), ("i1", "c1"));
    let long = shared_invitation(ShareInvitation {
        calendar: Some(ShareInvitationCalendar {
            name: "x".repeat(1_000),
            ..Default::default()
        }),
        ..Default::default()
    });
    assert_eq!(long.name.chars().count(), MAX_SHARED_NAME);
    assert!(!long.writes);
}

/// Accepting checks the sharer's signature against the keys pinned for
/// them: another's key is refused; none pinned is said to be unchecked.
#[test]
fn accepting_checks_the_sharers_pinned_key() {
    let owner = ring();
    let invitee = ring();
    let p = SessionKey::generate();
    let ctx = SigContext::new(
        super::super::super::drive::SIG_CONTEXT_NOTATION,
        context::SHARING_INVITE,
        true,
    );
    let signature = sharing::invite_signature(&p, owner.first().unwrap(), &ctx).unwrap();
    // The passphrase as Proton hands it to the invitee: their key packet
    // joined with the passphrase's data packet.
    let passphrase = b64(random_passphrase());
    let data = p.encrypt_data(passphrase.as_bytes()).unwrap();
    let mut joined = p
        .encrypt_to(&invitee.first().unwrap().public_key())
        .unwrap();
    joined.extend(data);
    let inv = ShareInvitation {
        passphrase: pcrypto::armor_message(&joined, None).unwrap(),
        signature,
        ..Default::default()
    };
    let required = Some((
        super::super::super::drive::SIG_CONTEXT_NOTATION,
        context::SHARING_INVITE,
    ));
    let accept = |pinned: &[pgp::composed::SignedPublicKey]| {
        sharing::accept_payload(&inv, &invitee, pinned, required, false).map(|(_, v)| v)
    };
    assert_eq!(accept(&owner.public_keys()).unwrap(), Some(true));
    assert!(accept(&ring().public_keys()).is_err());
    assert_eq!(accept(&[]).unwrap(), None);
}

fn random_passphrase() -> Vec<u8> {
    protected_email_bridge::util::random_bytes(32)
}
