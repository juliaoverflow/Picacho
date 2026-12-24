use super::*;
use crate::manage::model::{Account, Provider, Secret};
use crate::manage::store::Store;
use crate::sync::jmap::invitations_fake::{Running, Server, answer, invitation, start};
use serde_json::json;

struct Fixture {
    b: Backend,
    a: Account,
    running: Running,
    path: std::path::PathBuf,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.path);
    }
}

/// A profile whose first calendar source is a JMAP account at `server`.
fn fixture(server: Server) -> Result<Fixture> {
    let running = start(server);
    let path = crate::sys::temp_dir().join(format!("picacho-jmap-inv-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(std::sync::Arc::new(Store::open(&path)?));
    b.set_test_secret(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    let mut a = Account::new(Provider::Jmap);
    a.email = "ana@example.com".into();
    a.incoming_host = "jmap.invalid".into();
    b.store.save_account(&a)?;
    // The loopback server's address, as after a redirect.
    let entered = crate::sync::jmap::session_url(&a.incoming_host, a.incoming_port);
    b.store.set_preference(
        &format!("jmap_session_url:{}:{entered}", a.id),
        &format!("{}/.well-known/jmap", running.origin),
    )?;
    let server = caldav::Server {
        url: running.origin.clone(),
        user: a.email.clone(),
        jmap_account: a.id.clone(),
        ..Default::default()
    };
    b.store
        .set_preference("calendar_server", &serde_json::to_string(&server)?)?;
    Ok(Fixture {
        b,
        a,
        running,
        path,
    })
}
/// A second calendar source, over CalDAV, with `user`'s sign-in.
fn add_dav(f: &Fixture, user: &str) -> Result<()> {
    let server = caldav::Server {
        url: format!("{}/dav/", f.running.origin),
        user: user.into(),
        ..Default::default()
    };
    f.b.store
        .set_preference("calendar_server@s2", &serde_json::to_string(&server)?)?;
    f.b.store.set_preference("calendar_sources", "[\"s2\"]")
}
fn dav_invitation(id: &str, name: &str) -> Invitation {
    Invitation {
        id: id.into(),
        calendar_server: false,
        uid: String::new(),
        sharee: String::new(),
        host: "/dav/bo/work/".into(),
        name: name.into(),
        from: "Bo".into(),
        address: "BO@example.com".into(),
        access: crate::sync::dav::Access::ReadWrite,
        address_book: false,
    }
}
const WORK: &str = "2026-12-20T10:00:00Z";

#[test]
fn an_accepted_calendar_joins_the_others() -> Result<()> {
    let f = fixture(Server::default())?;
    f.running
        .lock()
        .put("ShareInvitation", invitation("I1", "Work", WORK));
    let mut book = invitation("I2", "Team", WORK);
    book["objectType"] = json!("AddressBook");
    book["rights"] = json!({ "mayRead": true });
    f.running.lock().put("ShareInvitation", book);
    assert_eq!(f.b.read_share_invitations(false), 2);
    let shown = f.b.jmap_shares(Pim::Calendar);
    assert!(shown.offered);
    assert_eq!(
        shown.invitations.len(),
        1,
        "the address book's isn't a calendar's"
    );
    assert_eq!(shown.invitations[0].1.name, "Work");
    // Contacts don't come from this account.
    assert_eq!(f.b.jmap_shares(Pim::Contacts), JmapShares::default());
    // Not asked again before it's time.
    let calls = f.running.lock().calls.len();
    assert_eq!(f.b.read_share_invitations(false), 0);
    assert_eq!(f.running.lock().calls.len(), calls);

    f.b.answer_jmap_invitation(&f.a.id, "I1", true, " Thanks\u{7} ")?;
    let sent = f.running.lock().called("ShareInvitation/respond");
    assert_eq!(
        sent[0]["responses"]["I1"],
        json!({ "accept": true, "comment": "Thanks" })
    );
    assert!(f.b.jmap_shares(Pim::Calendar).invitations.is_empty());
    let calendars = f.b.calendars();
    assert!(
        calendars.iter().any(|c| c.href == "jmap:a3:c-I1"),
        "{calendars:?}"
    );
    // It isn't also told as a calendar newly shared.
    assert_eq!(f.b.calendar_notices(), Vec::<String>::new());
    assert!(f.b.answer_jmap_invitation(&f.a.id, "I1", true, "").is_err());
    Ok(())
}

#[test]
fn refused_answers_change_nothing() -> Result<()> {
    let f = fixture(Server::default())?;
    f.running
        .lock()
        .put("ShareInvitation", invitation("I1", "Work", WORK));
    f.b.read_share_invitations(true);
    let left = || f.b.jmap_shares(Pim::Calendar).invitations.len();
    let long = "é".repeat(21);
    assert!(
        f.b.answer_jmap_invitation(&f.a.id, "I1", true, &long)
            .is_err()
    );
    assert!(f.b.answer_jmap_invitation(&f.a.id, "I9", true, "").is_err());
    assert!(f.b.answer_jmap_invitation("other", "I1", true, "").is_err());
    assert!(
        f.running
            .lock()
            .called("ShareInvitation/respond")
            .is_empty()
    );
    f.running.lock().refuse = Some("forbidden");
    assert!(f.b.answer_jmap_invitation(&f.a.id, "I1", true, "").is_err());
    assert_eq!(left(), 1);
    f.running.lock().refuse = None;
    f.b.answer_jmap_invitation(&f.a.id, "I1", false, &"é".repeat(20))?;
    assert_eq!(left(), 0);
    // Taken back meanwhile: said, and off the list.
    f.running
        .lock()
        .put("ShareInvitation", invitation("I2", "Trips", WORK));
    f.b.read_share_invitations(true);
    f.running.lock().remove("ShareInvitation", "I2");
    assert!(f.b.answer_jmap_invitation(&f.a.id, "I2", true, "").is_err());
    assert_eq!(left(), 0);
    Ok(())
}

#[test]
fn pushed_changes_and_answers_are_read() -> Result<()> {
    let f = fixture(Server::default())?;
    f.b.read_share_invitations(true);
    f.running
        .lock()
        .put("ShareInvitationAnswer", answer("R1", "Home", true, "Hi"));
    let heard = Heard {
        invitations: true,
        ..Default::default()
    };
    crate::manage::backend::jmap_push::note_pim(&f.a.id, heard);
    // Another test's refresh may take what was noted: read it here then.
    if !f.b.refresh_pushed_pim().invitations {
        let (mut read, mut failed) = Default::default();
        f.b.read_pushed_invitations(&f.a.id, heard, &mut read, &mut failed);
        assert!(read.invitations && !failed.invitations);
    }
    let answers = f.b.jmap_shares(Pim::Calendar).answers;
    assert_eq!((answers.len(), answers[0].1.comment.as_str()), (1, "Hi"));
    assert_eq!(
        f.running.lock().called("ShareInvitationAnswer/query").len(),
        1
    );
    f.b.dismiss_share_answer(&f.a.id, "R1")?;
    assert!(f.b.jmap_shares(Pim::Calendar).answers.is_empty());
    assert_eq!(
        f.running.lock().called("ShareInvitationAnswer/set").len(),
        1
    );
    Ok(())
}

#[test]
fn a_server_without_them_shows_nothing() -> Result<()> {
    let f = fixture(Server::default())?;
    f.running
        .lock()
        .put("ShareInvitation", invitation("I1", "Work", WORK));
    f.b.read_share_invitations(true);
    f.running.lock().offered = false;
    // The session is read again (another state would say so).
    f.b.jmap.lock().unwrap().clear();
    f.b.read_share_invitations(true);
    assert_eq!(f.b.jmap_shares(Pim::Calendar), JmapShares::default());
    Ok(())
}

#[test]
fn webdavs_copy_of_an_invitation_is_left_out() -> Result<()> {
    let f = fixture(Server::default())?;
    add_dav(&f, "Ana@example.com")?;
    let both = [
        dav_invitation("https://x/1", "Work"),
        dav_invitation("https://x/2", "Old"),
    ];
    f.b.keep_invitations(Pim::Calendar, "s2", &both)?;
    let dav = || -> Vec<String> {
        let waiting = f.b.dav_calendar_invitations();
        waiting.into_iter().map(|w| w.invitation.name).collect()
    };
    assert_eq!(dav(), ["Work", "Old"]);
    f.running
        .lock()
        .put("ShareInvitation", invitation("I1", "Work", WORK));
    f.b.read_jmap_shares(&f.a.id)?;
    assert_eq!(dav(), ["Old"]);
    // Answered in another app: WebDAV's copy doesn't come back for it.
    f.running.lock().remove("ShareInvitation", "I1");
    f.b.read_jmap_shares(&f.a.id)?;
    assert_eq!(dav(), ["Old"]);

    // Someone else's sign-in at the same server has invitations of its own.
    f.running
        .lock()
        .put("ShareInvitation", invitation("I1", "Work", WORK));
    f.b.read_jmap_shares(&f.a.id)?;
    add_dav(&f, "dee@example.com")?;
    f.b.keep_invitations(Pim::Calendar, "s2", &both)?;
    assert_eq!(dav(), ["Work", "Old"]);
    Ok(())
}
