use super::*;

#[test]
fn recovery_codes_show_in_groups() {
    let code: String = "0123456789abcdef".repeat(4);
    let shown = shown_recovery_code(&code);
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "0123 4567 89ab cdef 0123 4567 89ab cdef");
    assert_eq!(lines[0], lines[1]);
    // Read back as typed: the digits alone.
    assert_eq!(shown.replace([' ', '\n'], ""), code);
    // Made within the buffer it started with.
    assert!(shown.capacity() <= code.len() * 5 / 4 + 1);
    assert_eq!(shown_recovery_code("").as_str(), "");
}

#[test]
fn senders_proved_by_tutacrypt_are_told_apart() {
    use safe_email_bridge::mail::EncryptionAuthStatus as S;
    let auth = |s: S, confidential| encryption_auth(Some(s as u64), confidential);
    assert_eq!(
        auth(S::HybridAuthenticationSucceeded, true),
        Some(EncryptionAuth::Verified)
    );
    // From outside Tuta: Tuta's own system sender encrypted it.
    assert_eq!(auth(S::HybridAuthenticationSucceeded, false), None);
    assert_eq!(
        auth(S::HybridAuthenticationFailed, true),
        Some(EncryptionAuth::Failed)
    );
    assert_eq!(
        auth(S::HybridAuthenticationFailed, false),
        Some(EncryptionAuth::Failed)
    );
    assert_eq!(
        auth(S::RsaDespitePq, true),
        Some(EncryptionAuth::Downgraded)
    );
    assert_eq!(auth(S::RsaNoAuthentication, true), None);
    assert_eq!(auth(S::AesNoAuthentication, true), None);
    assert_eq!(auth(S::Sender, true), None, "sent by the account itself");
    assert_eq!(encryption_auth(None, true), None);
    assert_eq!(encryption_auth(Some(99), true), None, "a later status");
}

#[test]
fn a_mails_sender_check_is_kept_with_it() {
    let mut m = Mail {
        id: "a:tuta:L/E".into(),
        ..Default::default()
    };
    assert_eq!(m.encryption_auth(), None);
    m.set_encryption_auth(Some(EncryptionAuth::Failed));
    let json = m.metadata_json().unwrap();
    assert!(json.contains(r#""encryption_auth":"failed""#), "{json}");
    let back: Mail = serde_json::from_str(&json).unwrap();
    assert_eq!(back.encryption_auth(), Some(EncryptionAuth::Failed));
    // A later version's verdict doesn't lose the row.
    let later = json.replace(r#""failed""#, r#""quantum""#);
    let read: Mail = serde_json::from_str(&later).unwrap();
    assert_eq!(read.encryption_auth(), None);
    assert_eq!(read.id, m.id);
    m.set_encryption_auth(None);
    assert!(!m.metadata_json().unwrap().contains("encryption_auth"));
}
