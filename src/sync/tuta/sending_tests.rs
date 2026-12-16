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
