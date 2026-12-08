use super::*;
use crate::manage::model::Provider;

fn account() -> Account {
    let mut a = Account::new(Provider::Outlook);
    a.email = "ana@contoso.example".into();
    a.name = "Ana Ruiz".into();
    a.identities = vec![
        Identity {
            id: "sales".into(),
            email: "sales@contoso.example".into(),
            name: "Sales".into(),
            delegation: Delegation::SendAs,
            ..Default::default()
        },
        Identity {
            id: "boss".into(),
            email: "boss@contoso.example".into(),
            name: "Bo Chief".into(),
            delegation: Delegation::OnBehalf,
            ..Default::default()
        },
        Identity {
            id: "alias".into(),
            email: "ana.ruiz@contoso.example".into(),
            ..Default::default()
        },
    ];
    a
}

fn draft(identity: &str) -> Draft {
    Draft {
        identity: identity.into(),
        to: "cy@example.org".into(),
        subject: "Quote".into(),
        body: "Here it is.".into(),
        ..Draft::default()
    }
}

fn headers(m: &crate::sync::smtp::Built) -> String {
    let text = String::from_utf8_lossy(&m.formatted().unwrap()).into_owned();
    text.split("\r\n\r\n").next().unwrap_or_default().to_owned()
}

#[test]
fn send_as_names_the_shared_mailbox_alone() -> anyhow::Result<()> {
    let a = account();
    let m = crate::sync::smtp::build(&a, &draft("sales"), false)?;
    let h = headers(&m);
    assert!(h.contains("From: Sales <sales@contoso.example>"), "{h}");
    assert!(!h.contains("Sender:"), "{h}");
    assert!(!h.contains("ana@contoso.example"), "{h}");
    // The envelope (and so the key that signs) is the shared mailbox's.
    assert_eq!(
        m.envelope().from().map(|f| f.to_string()).as_deref(),
        Some("sales@contoso.example")
    );
    Ok(())
}

#[test]
fn on_behalf_names_you_as_sender_and_on_the_envelope() -> anyhow::Result<()> {
    let a = account();
    let m = crate::sync::smtp::build(&a, &draft("boss"), false)?;
    let h = headers(&m);
    assert!(
        h.contains("From: \"Bo Chief\" <boss@contoso.example>"),
        "{h}"
    );
    assert!(
        h.contains("Sender: \"Ana Ruiz\" <ana@contoso.example>"),
        "{h}"
    );
    // Bounces come back to you, and your own keys sign it.
    assert_eq!(
        m.envelope().from().map(|f| f.to_string()).as_deref(),
        Some("ana@contoso.example")
    );
    let to: Vec<String> = m.envelope().to().iter().map(|t| t.to_string()).collect();
    assert_eq!(to, ["cy@example.org"]);
    // Its draft copy too.
    let copy = crate::sync::smtp::build(&a, &draft("boss"), true)?;
    assert!(headers(&copy).contains("Sender: "), "{}", headers(&copy));
    // One's own other addresses have no Sender.
    let own = crate::sync::smtp::build(&a, &draft("alias"), false)?;
    assert!(!headers(&own).contains("Sender:"));
    Ok(())
}

#[test]
fn server_refusals_say_which_permission_to_ask_for() {
    let a = account();
    let smtp = anyhow::anyhow!(
        "554 5.2.252 SendAsDenied; ana@contoso.example not allowed to send as sales@contoso.example"
    );
    assert!(refused(&smtp));
    let graph = anyhow::anyhow!(
        "403: {{\"error\":{{\"code\":\"ErrorSendAsDenied\",\"message\":\"The user account which was used to submit this request does not have the right to send mail on behalf of the specified sending account.\"}}}}"
    );
    assert!(refused(&graph));
    assert!(refused(&anyhow::anyhow!("ErrorSendOnBehalfDenied")));
    assert!(refused(&anyhow::anyhow!(
        "Delegation denied for ana@contoso.example"
    )));
    assert!(!refused(&anyhow::anyhow!("550 5.1.1 No such user")));

    let explained = explain(&a, &draft("sales"), smtp);
    let denied = explained.downcast_ref::<Denied>().unwrap();
    assert_eq!(denied.mailbox, "sales@contoso.example");
    assert_eq!(denied.delegation, Delegation::SendAs);
    // The server's own words are kept after it.
    assert!(format!("{explained:#}").contains("5.2.252"));
    assert_eq!(
        explained.to_string(),
        t!(
            "manage-delegation-send-as-denied",
            account = "ana@contoso.example",
            mailbox = "sales@contoso.example"
        )
    );
    // Explained once, however often it passes through.
    let again = explain(&a, &draft("sales"), explained);
    assert_eq!(
        format!("{again:#}").matches("Send As permission").count(),
        1
    );

    let on_behalf = explain(&a, &draft("boss"), graph);
    assert_eq!(
        on_behalf.downcast_ref::<Denied>().unwrap().delegation,
        Delegation::OnBehalf
    );
    // Not from a delegated address, or another failure: as it was.
    for (identity, e) in [
        ("alias", anyhow::anyhow!("SendAsDenied")),
        ("", anyhow::anyhow!("SendAsDenied")),
        ("sales", anyhow::anyhow!("421 Try again later")),
    ] {
        let after = explain(&a, &draft(identity), e);
        assert!(after.downcast_ref::<Denied>().is_none(), "{identity}");
    }
    // An alias at a forwarding service is never a delegated address.
    let mut alias = draft("sales");
    alias.send_as = "x@alias.example".into();
    assert!(of(&a, &alias).is_none());
}

#[test]
fn refusals_are_looked_for_in_a_bounded_part_of_long_errors() {
    let long = format!("{}SendAsDenied", "é".repeat(MAX_SCANNED));
    assert!(!refused(&anyhow::anyhow!(long)));
}

#[test]
fn the_composer_shows_whose_mailbox_it_is() {
    let a = account();
    let sales = &a.identities[0];
    let boss = &a.identities[1];
    assert_eq!(
        caption(&a, sales),
        t!(
            "manage-delegation-send-as-caption",
            email = "ana@contoso.example"
        )
    );
    assert_eq!(
        caption(&a, boss),
        t!("manage-delegation-on-behalf-caption", name = "Ana Ruiz")
    );
    assert_eq!(caption(&a, &a.identities[2]), "");
    assert_eq!(
        from_line(&a, sales, "sales@contoso.example"),
        "Sales <sales@contoso.example>"
    );
    assert_eq!(
        from_line(&a, boss, "boss@contoso.example"),
        t!(
            "manage-delegation-on-behalf-line",
            name = "Ana Ruiz",
            mailbox = "Bo Chief <boss@contoso.example>"
        )
    );
}

#[test]
fn delegation_is_saved_only_when_it_isnt_ones_own() {
    let a = account();
    let json = serde_json::to_string(&a.identities).unwrap();
    assert!(json.contains("\"delegation\":\"send_as\""), "{json}");
    assert!(json.contains("\"delegation\":\"on_behalf\""), "{json}");
    assert_eq!(json.matches("delegation").count(), 2, "{json}");
    let back: Vec<Identity> = serde_json::from_str(&json).unwrap();
    assert_eq!(back, a.identities);
    // Addresses saved before delegation existed are one's own.
    let old: Identity = serde_json::from_str(r#"{"id":"x","email":"x@example.com"}"#).unwrap();
    assert_eq!(old.delegation, Delegation::Own);
    assert!(!old.delegated());
}

#[test]
fn copies_are_kept_in_the_shared_mailbox_only_where_the_account_can() {
    let mut a = account();
    a.identities[0].copy_to_mailbox = true;
    // Through IMAP and SMTP: Picacho files the copy in the account's Sent.
    assert_eq!(copy_to(&a, &draft("sales")), None);
    a.api = true;
    assert!(a.graph());
    assert_eq!(copy_to(&a, &draft("sales")), Some("sales@contoso.example"));
    // Not asked for, one's own, or through an outgoing server of its own.
    assert_eq!(copy_to(&a, &draft("boss")), None);
    assert_eq!(copy_to(&a, &draft("alias")), None);
    a.identities[0].smtp = Some(crate::manage::model::OutgoingServer {
        host: "smtp.example".into(),
        port: 587,
        ..Default::default()
    });
    assert_eq!(copy_to(&a, &draft("sales")), None);
    assert!(!graph_shared_granted(""));
    assert!(!graph_shared_granted(crate::sync::oauth::GRAPH_SEND_SHARED));
    assert!(graph_shared_granted(&format!(
        "{} x {}",
        crate::sync::oauth::GRAPH_MAIL_SHARED,
        crate::sync::oauth::GRAPH_SEND_SHARED
    )));
    // A mailbox out of reach (by Graph's code), not a refusal to send as
    // it; the words alone say nothing.
    let rest = crate::sync::rest::Rest::new(
        "http://127.0.0.1",
        "t",
        "Microsoft 365",
        native_tls::TlsConnector::new().unwrap(),
    )
    .unwrap();
    let problem = |status: u16, code: &str, message: &str| {
        rest.problem(
            reqwest::StatusCode::from_u16(status).unwrap(),
            &serde_json::json!({"error": {"code": code, "message": message}}).to_string(),
            None,
        )
    };
    assert!(shared_unreachable(&problem(
        403,
        "ErrorAccessDenied",
        "Access is denied."
    )));
    assert!(shared_unreachable(&problem(404, "ResourceNotFound", "x")));
    assert!(!shared_unreachable(&problem(
        403,
        "ErrorSendAsDenied",
        "The user account which was used to submit this request does not have the right to send mail on behalf of the specified sending account."
    )));
    assert!(!shared_unreachable(&problem(
        500,
        "InternalServerError",
        "x"
    )));
    assert!(!shared_unreachable(&anyhow::anyhow!("ErrorAccessDenied")));
}
