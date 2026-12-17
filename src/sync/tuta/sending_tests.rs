use super::*;

fn contact(addresses: &[&str], password: &str) -> ContactPassword {
    (
        addresses.iter().map(|a| canonical_email(a)).collect(),
        Zeroizing::new(password.to_owned()),
    )
}

fn passwords(found: &[ExternalRecipient]) -> Vec<(String, String)> {
    found
        .iter()
        .map(|r| (r.address.clone(), r.password.as_str().to_owned()))
        .collect()
}

#[test]
fn the_messages_own_password_goes_to_every_outside_recipient() {
    let outside = ["ana@example.com".to_owned(), "bo@example.org".to_owned()];
    let contacts = [contact(&["ana@example.com"], "from-the-contact")];
    let found = external_recipients(&outside, Some("typed for this one"), &contacts).unwrap();
    assert_eq!(
        passwords(&found),
        [
            ("ana@example.com".into(), "typed for this one".into()),
            ("bo@example.org".into(), "typed for this one".into()),
        ]
    );
}

#[test]
fn without_one_each_recipient_needs_a_contacts_password() {
    let outside = ["Ana@Example.com".to_owned(), "bo@example.org".to_owned()];
    let contacts = [
        contact(&["someone@else.example", "ana@example.com"], "ana's"),
        contact(&["bo@example.org"], "bo's"),
    ];
    let found = external_recipients(&outside, None, &contacts).unwrap();
    assert_eq!(
        passwords(&found),
        [
            ("Ana@Example.com".into(), "ana's".into()),
            ("bo@example.org".into(), "bo's".into()),
        ]
    );
    // One without a password: the message can't go protected.
    let partly = [contact(&["ana@example.com"], "ana's")];
    assert!(external_recipients(&outside, None, &partly).is_none());
    assert!(external_recipients(&outside, Some(""), &partly).is_none());
    assert!(external_recipients(&outside, None, &[]).is_none());
    // Nobody outside: nothing to protect with a password.
    assert_eq!(
        external_recipients(&[], None, &[]).map(|f| f.len()),
        Some(0)
    );
}

#[test]
fn passwords_have_a_length_to_keep_to() {
    assert!(password_problem("short").is_some());
    assert!(password_problem("eight ch").is_none());
    assert!(password_problem(&"x".repeat(MAX_PASSWORD)).is_none());
    assert!(password_problem(&"x".repeat(MAX_PASSWORD + 1)).is_some());
}

#[test]
fn the_password_stays_out_of_logs() {
    let how = SendHow {
        password: Some(Zeroizing::new("secret password".into())),
        ..Default::default()
    };
    let shown = format!("{how:?}");
    assert!(!shown.contains("secret"), "{shown}");
    assert!(shown.contains("password: true"), "{shown}");
}

/// A link's fragment as Tuta writes it: the user's id (12), the salt in
/// URL-safe base64 (22) and the key derivation (1, Argon2id).
const FRAGMENT: &str = "mail/Lk3mF7------AAECAwQFBgcICQoLDA0ODw1";

#[test]
fn links_to_protected_mail_are_found_on_tutas_hosts_only() {
    let link = format!("https://app.tuta.com/mail#{FRAGMENT}");
    let html = format!("<p>Open it: <a href=\"{link}\">here</a></p>");
    assert_eq!(external_link(&html).as_deref(), Some(link.as_str()));
    let text = format!("Read it at https://mail.tutanota.com/#{FRAGMENT} today");
    assert_eq!(
        external_link(&text).as_deref(),
        Some(format!("https://mail.tutanota.com/#{FRAGMENT}").as_str())
    );
    // Elsewhere, without a mailbox, or not over HTTPS: not one.
    assert_eq!(
        external_link(&format!("https://evil.example/mail#{FRAGMENT}")),
        None
    );
    assert_eq!(external_link("https://app.tuta.com/mail#mail/short"), None);
    assert_eq!(external_link("https://app.tuta.com/"), None);
    assert_eq!(
        external_link(&format!("http://app.tuta.com/mail#{FRAGMENT}")),
        None
    );
    assert_eq!(external_link("nothing here"), None);
}

#[test]
fn links_far_into_a_long_message_or_too_long_are_not_looked_at() {
    let link = format!("https://app.tuta.com/mail#{FRAGMENT}");
    let far = format!("{}{link}", " ".repeat(MAX_SCANNED));
    assert_eq!(external_link(&far), None);
    let long = format!("https://app.tuta.com/{}#{FRAGMENT}", "a".repeat(MAX_LINK));
    assert_eq!(external_link(&long), None);
}

#[test]
fn a_link_names_its_mailbox() {
    let named = external_fragment(
        &format!("https://app.tuta.com/mail#{FRAGMENT}"),
        "app.tuta.com",
    )
    .unwrap();
    assert_eq!(named.user_id, "Lk3mF7------");
    assert_eq!(named.salt.len(), 16);
    // A test deployment's own host counts.
    assert!(
        external_fragment(
            &format!("https://tuta.test.example/mail#{FRAGMENT}"),
            "tuta.test.example"
        )
        .is_some()
    );
}

#[test]
fn opening_needs_a_password_and_a_link() {
    let link = format!("https://app.tuta.com/mail#{FRAGMENT}");
    assert!(open_external(&link, "", 0).is_err());
    assert!(open_external("https://evil.example/", "password", 0).is_err());
}

#[test]
fn replies_are_plain_text_kept_to_their_bounds() {
    assert_eq!(
        reply_text("  Thanks!\r\nSee you\rsoon\u{7}  ", false).unwrap(),
        "Thanks!\nSee you\nsoon"
    );
    assert_eq!(reply_text("a\tb", false).unwrap(), "a\tb");
    assert!(reply_text(" \r\n\t ", false).is_err());
    // Files alone are a reply.
    assert_eq!(reply_text(" ", true).unwrap(), "");
    assert!(reply_text(&"x".repeat(MAX_REPLY_CHARS), false).is_ok());
    assert!(reply_text(&"x".repeat(MAX_REPLY_CHARS + 1), true).is_err());
}

#[test]
fn replies_answer_the_subject_once() {
    assert_eq!(reply_subject("Contract"), "Re: Contract");
    assert_eq!(reply_subject(" RE: Contract "), "RE: Contract");
    assert_eq!(reply_subject("Re: Re: x"), "Re: Re: x");
    assert_eq!(reply_subject(""), "Re: ");
    // Not a prefix: "Rent" isn't answered already.
    assert_eq!(reply_subject("Rent"), "Re: Rent");
    // Cut inside a character isn't a panic.
    assert_eq!(reply_subject("Ré"), "Re: Ré");
}

#[test]
fn replies_go_as_escaped_html_with_their_lines() {
    assert_eq!(
        text_as_html("<b>&\"'\nnext"),
        "<div>&lt;b&gt;&amp;&quot;&#39;<br>next</div>"
    );
}

#[test]
fn replying_needs_a_reply_a_password_and_a_link() {
    let link = format!("https://app.tuta.com/mail#{FRAGMENT}");
    // Each refused before anything goes to Tuta.
    assert!(reply_external(&link, "password", 0, "  ", &[]).is_err());
    assert!(reply_external(&link, "", 0, "Thanks", &[]).is_err());
    assert!(reply_external("https://evil.example/", "password", 0, "Thanks", &[]).is_err());
    let file = |n: usize| crate::sync::mime::ReplyFile {
        name: format!("{n}.txt"),
        mime_type: "text/plain".into(),
        data: vec![0; 1],
    };
    let many: Vec<_> = (0..=crate::sync::mime::MAX_REPLY_FILES).map(file).collect();
    assert!(reply_external(&link, "password", 0, "Thanks", &many).is_err());
}

#[test]
fn replies_carry_their_files_within_bounds() {
    use crate::sync::mime::{MAX_REPLY_FILE_BYTES, MAX_REPLY_FILES, ReplyFile, reply_files_fit};
    let file = |size: usize| ReplyFile {
        name: "a.bin".into(),
        mime_type: "application/octet-stream".into(),
        data: vec![0; size],
    };
    assert!(reply_files_fit(&[]).is_ok());
    assert!(reply_files_fit(&vec![file(1); MAX_REPLY_FILES]).is_ok());
    assert!(reply_files_fit(&vec![file(1); MAX_REPLY_FILES + 1]).is_err());
    assert!(reply_files_fit(&[file(MAX_REPLY_FILE_BYTES)]).is_ok());
    assert!(reply_files_fit(&[file(MAX_REPLY_FILE_BYTES), file(1)]).is_err());
    // Only names and sizes in logs.
    let shown = format!(
        "{:?}",
        ReplyFile {
            data: b"secret".to_vec(),
            ..file(0)
        }
    );
    assert!(!shown.contains("115, 101"), "{shown}");
}

#[test]
fn the_message_answered_is_quoted_cleaned() {
    let quoted = quote_html("<p>Hello <script>alert(1)</script><b>there</b></p>");
    assert!(
        quoted.starts_with("<blockquote class=\"tutanota_quote\">"),
        "{quoted}"
    );
    assert!(quoted.contains("<b>there</b>"), "{quoted}");
    assert!(!quoted.contains("script"), "{quoted}");
    // Plain text is escaped, its lines kept.
    assert_eq!(
        quote_html("a < b\nc"),
        "<blockquote class=\"tutanota_quote\"><div>a &lt; b<br>c</div></blockquote>"
    );
    assert_eq!(quote_html("  "), "");
}
