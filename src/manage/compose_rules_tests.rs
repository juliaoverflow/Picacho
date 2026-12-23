//! Recipient rules enforced as mail is sent (`rules_enforcement`): a
//! message a rule requires encrypting goes encrypted or not at all, over a
//! loopback SMTP fixture that shows exactly what left.
use super::smtp_tests::{SmtpFixture, keyring_for, no_script, opens, smtp_account};
use super::*;
use crate::manage::compose_rules::{ComposeRule, EncryptionChoice, FormatChoice, Method};

/// Settings → Composing with these recipient rules.
fn with_rules(b: &Backend, rules: Vec<ComposeRule>) -> Result<()> {
    let options = crate::manage::composing::ComposeOptions {
        recipient_rules: rules,
        ..Default::default()
    };
    b.store.set_preference(
        crate::manage::composing::PREFERENCE,
        &serde_json::to_string(&options)?,
    )
}

fn requiring(patterns: &[&str], method: Method) -> ComposeRule {
    ComposeRule {
        name: "Legal".into(),
        patterns: patterns.iter().map(|p| p.to_string()).collect(),
        encryption: EncryptionChoice::Require,
        method,
        ..ComposeRule::new()
    }
}

fn draft(a: &Account, id: &str, to: &str) -> Draft {
    Draft {
        id: id.into(),
        account: a.id.clone(),
        to: to.into(),
        subject: "Contract".into(),
        body: "The confidential terms.".into(),
        ..Draft::default()
    }
}

/// No key for a contact a rule requires encrypting to: nothing is sent,
/// not even to the others, and the error names the rule and the contact.
#[test]
fn required_encryption_without_a_key_sends_nothing() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let (ring, _) = keyring_for(&[])?;
    b.set_keyring(ring)?;
    with_rules(&b, vec![requiring(&["legal@partner.example"], Method::Any)])?;
    let d = draft(
        &a,
        "no-key",
        "Legal <Legal@Partner.example>, friend@example.com",
    );
    b.store.save_draft(&d)?;
    let error = format!("{:#}", b.send(&a, &d).unwrap_err());
    assert!(error.contains("Legal"), "{error}");
    assert!(error.contains("legal@partner.example"), "{error}");
    assert!(error.contains("Nothing was sent unencrypted"), "{error}");
    let seen = fixture.finish();
    assert!(seen.transactions.is_empty(), "{seen:?}");
    assert!(
        !seen
            .commands
            .iter()
            .any(|c| c.starts_with("DATA") || c.starts_with("BDAT")),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// With every key here, encryption is turned on whatever the draft said:
/// what leaves opens only with the recipients' keys, and the text isn't
/// in it.
#[test]
fn required_encryption_is_turned_on_for_drafts_without_it() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let (ring, keys) = keyring_for(&["Legal <legal@partner.example>", "Fi <fi@example.com>"])?;
    b.set_keyring(ring)?;
    with_rules(&b, vec![requiring(&["partner.example"], Method::OpenPgp)])?;
    let d = draft(&a, "upgraded", "legal@partner.example, fi@example.com");
    assert!(!d.encrypt);
    b.store.save_draft(&d)?;
    b.send(&a, &d)?;
    let seen = fixture.finish();
    assert_eq!(seen.transactions.len(), 1, "{seen:?}");
    let t = &seen.transactions[0];
    assert!(
        t.headers().contains("multipart/encrypted"),
        "{}",
        t.headers()
    );
    assert!(!t.text().contains("confidential terms"));
    assert!(opens(&t.message, &keys[0]) && opens(&t.message, &keys[1]));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A key that expired since the message was written (a scheduled one):
/// refused, saying so, rather than sent in the clear.
#[test]
fn an_expired_key_blocks_the_send_and_says_so() -> Result<()> {
    use pgp::composed::SignedPublicKey;
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let (mut ring, _) = keyring_for(&[])?;
    let lapsed = crate::manage::openpgp::keys::lapsed_test_key("Legal <legal@partner.example>");
    ring.import(
        &SignedPublicKey::from(lapsed).to_armored_string(Default::default())?,
        "",
    )?;
    assert!(matches!(
        ring.encryption_state("legal@partner.example"),
        crate::manage::compose_rules::KeyState::Expired { at: Some(_) }
    ));
    b.set_keyring(ring)?;
    with_rules(&b, vec![requiring(&["legal@partner.example"], Method::Any)])?;
    let mut d = draft(&a, "expired", "legal@partner.example");
    d.encrypt = true;
    d.send_at = Some(chrono::Utc::now().timestamp() - 60);
    b.store.save_draft(&d)?;
    let error = format!("{:#}", b.send_scheduled(&a, &d.id).unwrap_err());
    assert!(error.contains("expired"), "{error}");
    assert!(fixture.finish().transactions.is_empty());
    // It stays in Drafts, to be fixed and sent.
    assert!(b.store.draft(&d.id)?.is_some());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// S/MIME required, and no certificate for the recipient: refused even
/// though an OpenPGP key would do, naming the certificate.
#[test]
fn the_kind_required_is_the_kind_sent() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let (ring, _) = keyring_for(&["Legal <legal@partner.example>"])?;
    b.set_keyring(ring)?;
    with_rules(
        &b,
        vec![requiring(&["legal@partner.example"], Method::Smime)],
    )?;
    let d = draft(&a, "smime", "legal@partner.example");
    b.store.save_draft(&d)?;
    let error = format!("{:#}", b.send(&a, &d).unwrap_err());
    assert!(error.contains("S/MIME certificate"), "{error}");
    assert!(fixture.finish().transactions.is_empty());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Rules that only choose a format or signature, or don't apply, leave
/// sending as it was.
#[test]
fn rules_that_dont_require_encryption_change_nothing_sent() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    with_rules(
        &b,
        vec![
            ComposeRule {
                format: FormatChoice::Plain,
                patterns: vec!["lists.kernel.org".into()],
                ..ComposeRule::new()
            },
            requiring(&["elsewhere.example"], Method::Any),
        ],
    )?;
    let d = draft(&a, "plain", "linux-kernel@lists.kernel.org");
    b.store.save_draft(&d)?;
    b.send(&a, &d)?;
    let seen = fixture.finish();
    assert_eq!(seen.transactions.len(), 1);
    assert!(seen.transactions[0].text().contains("confidential terms"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Mail sent as it is (an invitation, its answer, a read receipt) to
/// someone a rule requires encrypting to goes encrypted to them, opening
/// only with their key; without one, it doesn't go; to others, and when
/// encrypted already, it goes as it is.
#[test]
fn mail_sent_as_it_is_is_encrypted_for_required_recipients() -> Result<()> {
    let (b, a, path) = super::protocol_tests::backend(b"")?;
    with_rules(&b, vec![requiring(&["legal@partner.example"], Method::Any)])?;
    let to = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let invitation = b"From: QA <qa@example.com>\r\nTo: legal@partner.example\r\nSubject: Invitation: Board meeting\r\nMIME-Version: 1.0\r\nContent-Type: text/calendar; method=REQUEST; charset=utf-8\r\n\r\nBEGIN:VCALENDAR\r\nSUMMARY:Board meeting\r\nEND:VCALENDAR\r\n";
    // No key for Legal: refused, nothing to send.
    let error = b
        .protect_raw_for_rules(&a, "", &to(&["LEGAL@partner.example"]), invitation)
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("legal@partner.example"),
        "{error:#}"
    );
    assert!(
        b.check_rules_sendable(&a, "", &to(&["x@y.example", "legal@partner.example"]))
            .is_err()
    );
    let (ring, keys) = keyring_for(&["Legal <legal@partner.example>"])?;
    b.set_keyring(ring)?;
    let sealed = b.protect_raw_for_rules(&a, "", &to(&["legal@partner.example"]), invitation)?;
    let text = String::from_utf8_lossy(&sealed);
    assert!(text.contains("multipart/encrypted"), "{text}");
    assert!(
        !text.contains("Board meeting\r\nEND"),
        "the calendar is inside"
    );
    assert!(opens(&sealed, &keys[0]));
    // Others: as it is. Encrypted already: as it is.
    let plain = b.protect_raw_for_rules(&a, "", &to(&["x@y.example"]), invitation)?;
    assert_eq!(plain.as_ref(), invitation.as_slice());
    let again = b.protect_raw_for_rules(&a, "", &to(&["legal@partner.example"]), &sealed)?;
    assert_eq!(again.as_ref(), sealed.as_ref());
    assert!(
        b.check_rules_sendable(&a, "", &to(&["x@y.example", "legal@partner.example"]))
            .is_ok()
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A message redirected to someone a rule requires encrypting to goes
/// attached to an encrypted message rather than resent in the clear.
#[test]
fn redirects_to_required_recipients_go_encrypted() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let (ring, keys) = keyring_for(&["Legal <legal@partner.example>"])?;
    b.set_keyring(ring)?;
    with_rules(&b, vec![requiring(&["partner.example"], Method::OpenPgp)])?;
    let original = b"From: Ana <ana@example.org>\r\nTo: qa@example.com\r\nSubject: Terms\r\nMessage-ID: <terms@example.org>\r\n\r\nThe confidential terms.\r\n";
    assert!(b.redirect_source(&a, original, "Terms", &["legal@partner.example".into()])?);
    let seen = fixture.finish();
    assert_eq!(seen.transactions.len(), 1, "{seen:?}");
    let t = &seen.transactions[0];
    assert!(
        t.headers().contains("multipart/encrypted"),
        "{}",
        t.headers()
    );
    assert!(!t.text().contains("confidential terms"));
    assert!(opens(&t.message, &keys[0]));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A draft a rule requires encrypting isn't put in the server's Drafts
/// folder readable, even before encryption was turned on in it: sealed to
/// your own key, or (without one) kept on this device.
#[test]
fn drafts_a_rule_protects_never_reach_the_server_readable() -> Result<()> {
    let (b, a, path) = super::protocol_tests::backend(b"")?;
    with_rules(&b, vec![requiring(&["partner.example"], Method::Any)])?;
    let d = draft(
        &a,
        "kept",
        "Friend <friend@example.com>, legal@partner.example",
    );
    // No key of yours: not uploaded at all.
    assert!(b.draft_upload(&a, &d)?.is_none());
    let (ring, _) = keyring_for(&[])?;
    b.set_keyring(ring)?;
    let sealed = b.draft_upload(&a, &d)?.context("sealed")?;
    let text = String::from_utf8_lossy(&sealed);
    assert!(text.contains("multipart/encrypted"), "{text}");
    assert!(!text.contains("confidential terms"));
    // To anyone else, as before.
    let other = draft(&a, "plain", "friend@example.com");
    let plain = b.draft_upload(&a, &other)?.context("uploaded")?;
    assert!(String::from_utf8_lossy(&plain).contains("confidential terms"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
