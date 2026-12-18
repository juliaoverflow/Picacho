// vCard 4.0 cards as 3.0, for apps asking for that version.
use super::*;

#[test]
fn a_vcard4_card_reads_as_vcard3() {
    let v4 = "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:ana\r\nFN:Ana Ek\r\nKIND:group\r\nMEMBER:urn:uuid:bo\r\nitem1.EMAIL;PREF=1;TYPE=work:ana@example.org\r\nTEL;VALUE=uri;TYPE=cell:tel:+46-70-123\r\nBDAY:--0704\r\nANNIVERSARY:20100612\r\nGENDER:F\r\nPHOTO:data:image/jpeg;base64,AAAA\r\nLOGO:https://example.org/logo.png\r\nGEO:geo:59.3,18.0\r\nCLIENTPIDMAP:1;urn:uuid:x\r\nEMAIL;PID=1.1;ALTID=1:other@example.org\r\nEND:VCARD\r\n";
    let v3 = to_vcard3(v4);
    let lines = unfold(&v3);
    let has = |l: &str| lines.iter().any(|x| x == l);
    assert!(has("VERSION:3.0"), "{v3}");
    assert!(has("X-ADDRESSBOOKSERVER-KIND:group"));
    assert!(has("X-ADDRESSBOOKSERVER-MEMBER:urn:uuid:bo"));
    assert!(has("item1.EMAIL;TYPE=pref,work:ana@example.org"));
    assert!(has("TEL;TYPE=cell:+46-70-123"));
    assert!(has("BDAY;X-APPLE-OMIT-YEAR=1604:1604-07-04"));
    assert!(has("X-ANNIVERSARY:20100612"));
    assert!(has("X-GENDER:F"));
    assert!(has("PHOTO;ENCODING=b;TYPE=JPEG:AAAA"));
    assert!(has("LOGO;VALUE=uri:https://example.org/logo.png"));
    assert!(has("GEO:59.3;18.0"));
    assert!(has("X-CLIENTPIDMAP:1;urn:uuid:x"));
    assert!(has("EMAIL:other@example.org"));
    // 3.0 needs an N.
    assert!(has("N:;;;;"));
    let n = lines.iter().position(|l| l == "N:;;;;").unwrap();
    assert_eq!(lines[n + 1], "END:VCARD");
    // Read back as Picacho reads either.
    let card = &parse_vcards(&v3)[0];
    assert_eq!(card.uid, "ana");
    assert!(card.emails.iter().any(|e| e == "ana@example.org"));
    // Back to 4.0, what to_vcard4 knows comes back.
    let again = to_vcard4(&v3);
    assert!(again.contains("KIND:group") && again.contains("ANNIVERSARY:20100612"));
    assert!(again.contains("PHOTO:data:image/jpeg;base64,AAAA"));

    // 3.0 already: as it is.
    let card3 = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo\r\nN:;Bo;;;\r\nEND:VCARD\r\n";
    assert_eq!(to_vcard3(card3), card3);
}
