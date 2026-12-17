//! Sharing, delegates and WebDAV Push against a real server, ignored unless
//! named: `PICACHO_LIVE_SHARING=url,user,password,someone` (`someone`: text
//! the server's principal search finds another user by). Makes a
//! calendar, shares it with them to read, then to change, stops, makes
//! them a read delegate and takes that back, lists invitations and asks
//! whether the calendar pushes; then deletes the calendar. What the server
//! lacks (delegates, push) is said, not failed.
use super::*;

#[test]
#[ignore]
fn live_dav_sharing() -> Result<()> {
    let Ok(spec) = std::env::var("PICACHO_LIVE_SHARING") else {
        return Ok(());
    };
    let mut parts = spec.splitn(4, ',');
    let mut next = || parts.next().unwrap_or_default().to_owned();
    let (url, user, password, someone) = (next(), next(), next(), next());
    let srv = Server {
        url,
        user,
        ..Default::default()
    };
    let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
    let tag = uuid::Uuid::new_v4().simple().to_string();
    let cal = create_calendar(
        &srv,
        &password,
        tls(),
        &format!("Live sharing {tag}"),
        "",
        &dav::CollectionSetup::default(),
    )?;
    eprintln!("made {}", cal.href);
    let checked = (|| -> Result<()> {
        let c = dav_client(&srv, &password, tls())?;
        let at = url::Url::parse(&cal.href)?;
        eprintln!("sharing: {:?}", c.sharing(&at, true));
        let them = find_people(&srv, &password, tls(), &someone)?
            .into_iter()
            .next()
            .context("the server found no one to share with")?;
        eprintln!("sharing with {} ({})", them.name, them.href);
        let theirs = |list: Vec<Share>| list.into_iter().find(|s| s.principal == them.href);
        for access in [dav::Access::Read, dav::Access::ReadWrite] {
            share(&srv, &password, tls(), &cal.href, &them.href, Some(access))?;
            let found = theirs(shares(&srv, &password, tls(), &cal.href)?)
                .context("not listed after sharing")?;
            assert_eq!(found.access, access, "{found:?}");
        }
        share(&srv, &password, tls(), &cal.href, &them.href, None)?;
        assert!(theirs(shares(&srv, &password, tls(), &cal.href)?).is_none());
        eprintln!(
            "invitations waiting: {}",
            invitations(&srv, &password, tls())?.len()
        );
        match proxy::set_delegate(&srv, &password, tls(), &them.href, Some(false)) {
            Ok(()) => {
                let listed = proxy::delegates(&srv, &password, tls())?;
                assert!(
                    listed.iter().any(|d| d.principal.trim_end_matches('/')
                        == them.href.trim_end_matches('/')
                        && !d.writes),
                    "{listed:?}"
                );
                proxy::set_delegate(&srv, &password, tls(), &them.href, None)?;
                eprintln!("delegates: made and taken back");
            }
            Err(e) => eprintln!("no delegates here: {e:#}"),
        }
        match c.push_support(&at)? {
            Some(p) => eprintln!("pushes: topic {}, VAPID {}", p.topic, p.vapid.is_some()),
            None => eprintln!("no WebDAV Push here"),
        }
        Ok(())
    })();
    delete_calendar(&srv, &password, tls(), &cal.href)?;
    checked
}
