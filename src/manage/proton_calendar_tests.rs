//! Proton Calendar's sharing and answers, as the calendar keeps them here.
use super::*;

fn backend() -> Backend {
    let path = crate::sys::temp_dir().join(format!("picacho-proton-cal-{}", uuid::Uuid::new_v4()));
    let keys = std::sync::Arc::new(crate::manage::vault::MemoryKeys::default());
    Backend::new(std::sync::Arc::new(
        Store::open_with_keys(&path, keys).expect("a store"),
    ))
}

/// Members by their address, invitations not taken up saying so, each by
/// its own principal and with the access they have.
#[test]
fn proton_shares_are_listed_by_who_and_how() {
    use crate::sync::dav::Access;
    use crate::sync::proton::{CalendarShare, ShareState};
    let share = |id: &str, writes, state| CalendarShare {
        id: id.into(),
        email: "bo@proton.me".into(),
        writes,
        state,
    };
    let member = proton_share(share("m1", true, ShareState::Member));
    assert_eq!(member.principal, "proton-member:m1");
    assert_eq!(member.name, "bo@proton.me");
    assert_eq!(member.access, Access::ReadWrite);
    let invited = proton_share(share("i1", false, ShareState::Invited));
    assert_eq!(invited.principal, "proton-invitation:i1");
    assert!(invited.name.contains("bo@proton.me") && invited.name != "bo@proton.me");
    assert_eq!(invited.addresses, ["bo@proton.me"]);
    assert_eq!(invited.access, Access::Read);
    let declined = proton_share(share("i2", false, ShareState::Declined));
    assert_eq!(declined.principal, "proton-invitation:i2");
    assert_ne!(declined.name, invited.name);
}

/// An answer to one repeat Proton keeps no event of apart makes it the
/// guest's own there, so the mail doesn't claim Proton has it; one Proton
/// has apart is answered there.
#[test]
fn repeats_proton_keeps_apart_are_told_from_the_rest() -> Result<()> {
    let b = backend();
    b.store.set_preference(
        SERVER,
        &serde_json::to_string(&caldav::Server {
            url: "https://calendar.proton.me".into(),
            proton_account: "p1".into(),
            ..Default::default()
        })?,
    )?;
    let start = 1_800_000_000;
    let series = Event {
        uid: "u1@proton.me".into(),
        summary: "Planning".into(),
        start,
        end: start + 3_600,
        recurrence: "FREQ=WEEKLY;COUNT=4".into(),
        ..Default::default()
    };
    let second = start + 7 * 86_400;
    let changed = Event {
        recurrence_id: Some(second),
        start: second,
        end: second + 3_600,
        kept: "X-PICACHO-PROTON-ID:e2\r\n".into(),
        ..series.clone()
    };
    b.save_events(vec![Stored {
        event: series.clone(),
        overrides: vec![changed],
        calendar: "proton:own".into(),
        href: "proton:e1".into(),
        etag: String::new(),
        schedule_tag: String::new(),
    }])?;
    let answering = |at: Option<i64>| Event {
        recurrence_id: at,
        ..series.clone()
    };
    assert!(!b.proton_repeat_apart(&answering(None)), "the series");
    assert!(
        !b.proton_repeat_apart(&answering(Some(second))),
        "an event of its own at Proton"
    );
    assert!(b.proton_repeat_apart(&answering(Some(start + 14 * 86_400))));
    // Not one of Proton's.
    let other = Event {
        uid: "elsewhere".into(),
        recurrence_id: Some(start),
        ..series
    };
    assert!(!b.proton_repeat_apart(&other));
    Ok(())
}
