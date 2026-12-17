use super::*;

#[test]
fn eo_links_name_their_message_on_protons_hosts_only() {
    assert_eq!(
        eo_id("https://mail.proton.me/eo/aB3_-x=?lang=en#top").as_deref(),
        Some("aB3_-x=")
    );
    assert_eq!(
        eo_id("https://mail.protonmail.com/eo/abc").as_deref(),
        Some("abc")
    );
    assert_eq!(eo_id("http://mail.proton.me/eo/abc"), None, "https only");
    assert_eq!(eo_id("https://proton.me.example.com/eo/abc"), None);
    assert_eq!(eo_id("https://mail.proton.me/inbox/abc"), None);
    assert_eq!(eo_id("https://mail.proton.me/eo/a%2Fb"), None);
    assert_eq!(
        eo_id(&format!("https://mail.proton.me/eo/{}", "a".repeat(600))),
        None
    );
}

#[test]
fn scribe_answers_are_read_a_piece_at_a_time() {
    assert_eq!(
        scribe_piece(r#"{"choices":[{"delta":{"content":"Hel"}}]}"#).as_deref(),
        Some("Hel")
    );
    assert_eq!(
        scribe_piece(r#"{"choices":[{"message":{"content":"Hi"}}]}"#).as_deref(),
        Some("Hi")
    );
    assert_eq!(scribe_piece(r#"{"content":"lo"}"#).as_deref(), Some("lo"));
    assert_eq!(scribe_piece("not json"), None);
    assert_eq!(scribe_piece(r#"{"choices":[]}"#), None);
}

#[test]
fn easy_switch_maps_each_folder_to_its_counterpart() {
    let folders = vec![
        json!({"Source": "INBOX", "Separator": ".", "DestinationFolder": "Inbox"}),
        json!({"Source": "Work.Clients", "Separator": "."}),
        json!({"Separator": "/"}),
    ];
    let mapping = import_mapping(&folders);
    assert_eq!(mapping.len(), 2, "a folder without a source is left out");
    assert_eq!(mapping[0]["Destinations"]["FolderPath"], "Inbox");
    assert_eq!(mapping[1]["Source"], "Work.Clients");
    assert_eq!(mapping[1]["Destinations"]["FolderPath"], "Work/Clients");
}

#[test]
fn send_options_are_checked_before_sending() {
    let now = 1_800_000_000;
    assert!(SendOptions::default().plain());
    assert!(
        !SendOptions {
            delay_seconds: Some(5),
            ..Default::default()
        }
        .plain()
    );
    let too_soon = SendOptions {
        expiration_time: Some(now + 60),
        ..Default::default()
    };
    assert!(too_soon.check(now).is_err());
    let fine = SendOptions {
        expiration_time: Some(now + MIN_EXPIRATION),
        delivery_time: Some(now + 3600),
        password: Some(Zeroizing::new("correct horse".into())),
        hint: "the stable".into(),
        ..Default::default()
    };
    assert!(fine.check(now).is_ok());
    let short = SendOptions {
        password: Some(Zeroizing::new("short".into())),
        ..Default::default()
    };
    assert!(short.check(now).is_err());
    let past = SendOptions {
        delivery_time: Some(now - 1),
        ..Default::default()
    };
    assert!(past.check(now).is_err());
    assert!(
        !format!("{fine:?}").contains("correct horse"),
        "the password stays out of logs"
    );
}

#[test]
fn recipients_outside_proton_get_the_password() {
    let clear = prefs::SendPreferences {
        encrypt: false,
        sign: false,
        scheme: prefs::scheme::CLEAR,
        signature_type: prefs::signature_type::NONE,
        mime_type: "text/html".into(),
        pub_key: None,
        internal: false,
    };
    let p = recipient_prefs(clear.clone(), true, "text/html");
    assert_eq!(p.scheme, prefs::scheme::ENCRYPTED_OUTSIDE);
    assert!(p.encrypt && p.sign);
    assert_eq!(p.mime_type, "text/html");
    let p = recipient_prefs(clear.clone(), false, "text/html");
    assert_eq!(p.scheme, prefs::scheme::CLEAR);
    let internal = prefs::SendPreferences {
        internal: true,
        encrypt: true,
        scheme: prefs::scheme::INTERNAL,
        ..clear
    };
    assert_eq!(
        recipient_prefs(internal, true, "text/html").scheme,
        prefs::scheme::INTERNAL,
        "Proton users are written to encrypted already"
    );
}

#[test]
fn proton_says_where_a_script_goes_wrong() {
    let issues = vec![filters::SieveIssue {
        from: filters::SievePosition { line: 2, ch: 4 },
        message: "unknown command".into(),
        ..Default::default()
    }];
    let said = sieve_problem(&issues).unwrap();
    assert!(said.contains('3') && said.contains('5') && said.contains("unknown command"));
    assert!(sieve_problem(&[]).is_none());
}

#[test]
fn opened_eo_messages_become_mime() -> Result<()> {
    let message = eo::EoMessage {
        subject: "Secret".into(),
        sender_name: "Ana".into(),
        sender_address: "ana@proton.me".into(),
        to_list: vec![Addr::new("Bo", "bo@example.com")],
        time: 1_800_000_000,
        mime_type: "text/html".into(),
        ..Default::default()
    };
    let raw = eo_message(
        &message,
        b"<p>Hello</p>",
        &[("a.txt".into(), "text/plain".into(), b"file".to_vec())],
    )?;
    let text = String::from_utf8_lossy(&raw);
    assert!(text.contains("Subject: Secret"));
    assert!(text.contains("ana@proton.me"));
    assert!(text.contains("bo@example.com"));
    assert!(text.contains("a.txt"));
    // A sender without a readable address: refused rather than guessed.
    let nameless = eo::EoMessage {
        sender_address: "not an address".into(),
        ..message
    };
    assert!(eo_message(&nameless, b"x", &[]).is_err());
    Ok(())
}

#[test]
fn replies_to_password_protected_messages_are_escaped_html() {
    assert_eq!(
        reply_html("Hi <b>\r\nthanks & bye"),
        "<div>Hi &lt;b&gt;<br>thanks &amp; bye</div>"
    );
    assert!(reply_eo("id", "", "text", &[]).is_err(), "a password first");
    assert!(
        reply_eo("id", "password", "  ", &[]).is_err(),
        "nothing to send"
    );
    assert!(reply_eo("id", "password", &"x".repeat(MAX_EO_REPLY + 1), &[]).is_err());
    let file = crate::sync::mime::ReplyFile {
        name: "a.txt".into(),
        mime_type: "text/plain".into(),
        data: vec![1],
    };
    let many = vec![file; crate::sync::mime::MAX_REPLY_FILES + 1];
    assert!(
        reply_eo("id", "password", "text", &many).is_err(),
        "too many files"
    );
}
