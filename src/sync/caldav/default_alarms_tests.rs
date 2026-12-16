use super::*;

#[test]
fn all_day_default_reminders_are_set_on_the_calendar() -> Result<()> {
    let (port, server) = dav::test_server(1, |method, path, body| {
        assert_eq!((method, path), ("PROPPATCH", "/cal/ana/home/"));
        assert!(
            body.contains("<c:default-alarm-vevent-date>BEGIN:VALARM"),
            "{body}"
        );
        // At 9:00 on the day, and at 9:00 the day before.
        assert!(
            body.contains("TRIGGER:PT9H") && body.contains("TRIGGER:-PT15H"),
            "{body}"
        );
        (
            "207 Multi-Status",
            "<d:multistatus xmlns:d=\"DAV:\"/>".into(),
        )
    });
    let srv = Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    };
    let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
    let href = format!("http://127.0.0.1:{port}/cal/ana/home/");
    set_default_all_day_alarms(&srv, "secret", tls(), &href, &[-32_400, 54_000])?;
    server.join().unwrap();
    let many = vec![0; MAX_DEFAULT_ALARMS + 1];
    assert!(set_default_all_day_alarms(&srv, "secret", tls(), &href, &many).is_err());
    Ok(())
}
