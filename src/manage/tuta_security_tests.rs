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
    let auth = |s: S, confidential| encryption_auth(Some(s as u64), confidential, false);
    assert_eq!(
        auth(S::HybridAuthenticationSucceeded, true),
        Some(EncryptionAuth::Verified)
    );
    // From outside Tuta: Tuta's own system sender encrypted it.
    assert_eq!(
        auth(S::HybridAuthenticationSucceeded, false),
        Some(EncryptionAuth::NotProven)
    );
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
    assert_eq!(
        auth(S::RsaNoAuthentication, true),
        Some(EncryptionAuth::NotProven)
    );
    assert_eq!(
        auth(S::AesNoAuthentication, true),
        Some(EncryptionAuth::NotProven)
    );
    assert_eq!(
        auth(S::Sender, true),
        Some(EncryptionAuth::NotProven),
        "sent by the account itself"
    );
    // Not decided yet: asked about again later.
    assert_eq!(encryption_auth(None, true, true), None);
    assert_eq!(
        encryption_auth(Some(99), true, false),
        Some(EncryptionAuth::NotProven),
        "a later status"
    );
    // A sender whose key you verified, proved by TutaCrypt.
    let ok = Some(S::HybridAuthenticationSucceeded as u64);
    assert_eq!(
        encryption_auth(ok, true, true),
        Some(EncryptionAuth::VerifiedByYou)
    );
    // Verified or not, a failure stays one.
    let failed = Some(S::HybridAuthenticationFailed as u64);
    assert_eq!(
        encryption_auth(failed, true, true),
        Some(EncryptionAuth::Failed)
    );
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

/// A QR code in a picture is read: the key code among others, from a
/// picture larger than what's searched.
#[test]
fn key_codes_are_read_from_pictures() {
    let payload = r#"{"mailAddress":"bo@tuta.com","fingerprint":"0123"}"#;
    let picture = |texts: &[&str], scale: u32| {
        let codes: Vec<qrcode::QrCode> = texts
            .iter()
            .map(|t| qrcode::QrCode::new(t.as_bytes()).unwrap())
            .collect();
        let quiet = 4;
        let side = codes
            .iter()
            .map(|c| c.width() as u32 + 2 * quiet)
            .max()
            .unwrap();
        let width = side * codes.len() as u32;
        let mut img = image::GrayImage::from_pixel(width * scale, side * scale, image::Luma([255]));
        for (n, code) in codes.iter().enumerate() {
            let w = code.width();
            for (i, c) in code.to_colors().into_iter().enumerate() {
                if c != qrcode::Color::Dark {
                    continue;
                }
                let (x, y) = (
                    (i % w) as u32 + quiet + n as u32 * side,
                    (i / w) as u32 + quiet,
                );
                for dy in 0..scale {
                    for dx in 0..scale {
                        img.put_pixel(x * scale + dx, y * scale + dy, image::Luma([0]));
                    }
                }
            }
        }
        let mut png = Vec::new();
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        png
    };
    assert_eq!(
        qr_text_in_picture(&picture(&[payload], 6)).unwrap(),
        payload
    );
    // Scaled down before it's searched.
    assert_eq!(
        qr_text_in_picture(&picture(&[payload], 50)).unwrap(),
        payload
    );
    assert_eq!(
        qr_text_in_picture(&picture(&["https://example.org", payload], 6)).unwrap(),
        payload,
        "the key code, not the other"
    );
    assert_eq!(
        qr_text_in_picture(&picture(&["just text"], 6)).unwrap(),
        "just text",
        "checked as a key code next, and refused there"
    );
    let blank = {
        let mut png = Vec::new();
        image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(64, 64, image::Luma([255])))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        png
    };
    assert!(qr_text_in_picture(&blank).is_err());
    assert!(qr_text_in_picture(b"not a picture").is_err());
    let too_large = vec![0u8; MAX_PICTURE as usize + 1];
    assert!(qr_text_in_picture(&too_large).is_err());
}

/// What only Tuta's listing says stays with a mail once its text is read.
#[test]
fn sender_checks_stay_once_text_is_read() {
    let mut listed = Mail {
        id: "a:tuta:L/E".into(),
        ..Default::default()
    };
    listed.set_encryption_auth(Some(EncryptionAuth::Failed));
    listed.set_thread_id("tuta:C1");
    let next = Mail {
        id: listed.id.clone(),
        body: Some("Hi".to_owned()).into(),
        ..Default::default()
    };
    let row = crate::manage::backend::text_only_row(&listed, next).unwrap();
    assert_eq!(row.encryption_auth(), Some(EncryptionAuth::Failed));
    assert_eq!(row.thread_id(), "tuta:C1");
}
