use super::*;

/// What was uploaded: bytes and type.
type Uploads = Vec<(Vec<u8>, String)>;

fn email(raw: &[u8]) -> (Map<String, Value>, Uploads) {
    let mut uploads = Vec::new();
    let email = plan(raw)
        .expect("made from parts")
        .into_email(&mut |bytes, kind| {
            uploads.push((bytes.to_vec(), kind.to_owned()));
            Ok(format!("blob{}", uploads.len()))
        })
        .unwrap();
    (email, uploads)
}

#[test]
fn a_plain_message_is_its_headers_and_one_text() {
    let raw = b"From: Ana <ana@example.org>\r\nTo: bo@example.se,\r\n cy@example.net\r\nSubject: Lunch\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nCaf=C3=A9 at noon?\r\n";
    let (e, uploads) = email(raw);
    assert!(uploads.is_empty());
    assert_eq!(e["header:From:asRaw"], " Ana <ana@example.org>");
    // Folding stays, with its CRLF.
    assert_eq!(e["header:To:asRaw"], " bo@example.se,\r\n cy@example.net");
    assert_eq!(e["header:Subject:asRaw"], " Lunch");
    // What the server writes itself, or a part's properties say, isn't a
    // header of the message.
    assert!(
        e.keys()
            .all(|k| !k.to_ascii_lowercase().contains("content-"))
    );
    assert!(!e.contains_key("header:MIME-Version:asRaw"));
    assert_eq!(
        e["bodyStructure"],
        json!({ "type": "text/plain", "partId": "1" })
    );
    assert_eq!(e["bodyValues"]["1"]["value"], "Café at noon?\r\n");
}

#[test]
fn attachments_go_up_as_blobs_and_texts_as_values() {
    let raw = concat!(
        "From: ana@example.org\r\n",
        "Received: by a\r\n",
        "received: by b\r\n",
        "Subject: Report\r\n",
        "Content-Type: multipart/mixed; boundary=\"x\"\r\n",
        "\r\n",
        "--x\r\n",
        "Content-Type: multipart/alternative; boundary=\"y\"\r\n",
        "\r\n",
        "--y\r\n",
        "Content-Type: text/plain; charset=iso-8859-1\r\n",
        "Content-Transfer-Encoding: 8bit\r\n",
        "\r\n",
        "Plain\r\n",
        "--y\r\n",
        "Content-Type: text/html; charset=utf-8\r\n",
        "\r\n",
        "<p>Html</p>\r\n",
        "--y--\r\n",
        "--x\r\n",
        "Content-Type: application/pdf; name=\"r.pdf\"\r\n",
        "Content-Disposition: attachment; filename=\"r.pdf\"\r\n",
        "Content-ID: <r1@example.org>\r\n",
        "Content-Description: The report\r\n",
        "Content-Transfer-Encoding: base64\r\n",
        "\r\n",
        "JVBERi0=\r\n",
        "--x\r\n",
        "Content-Type: text/x-patch; charset=us-ascii\r\n",
        "Content-Disposition: attachment; filename=\"fix.patch\"\r\n",
        "\r\n",
        "--- a\r\n",
        "--x--\r\n",
    );
    let (e, uploads) = email(raw.as_bytes());
    // The same field twice is one property, every occurrence in order.
    assert_eq!(e["header:Received:asRaw:all"], json!([" by a", " by b"]));
    assert!(!e.contains_key("header:received:asRaw"));
    let root = &e["bodyStructure"];
    assert_eq!(root["type"], "multipart/mixed");
    let alt = &root["subParts"][0];
    assert_eq!(
        alt["subParts"][0],
        json!({ "type": "text/plain", "partId": "1" })
    );
    assert_eq!(
        alt["subParts"][1],
        json!({ "type": "text/html", "partId": "2" })
    );
    assert_eq!(
        e["bodyValues"]["1"]["value"].as_str().unwrap().trim_end(),
        "Plain"
    );
    let pdf = &root["subParts"][1];
    assert_eq!(pdf["blobId"], "blob1");
    assert_eq!(pdf["name"], "r.pdf");
    assert_eq!(pdf["disposition"], "attachment");
    assert_eq!(pdf["cid"], "r1@example.org");
    assert_eq!(pdf["header:Content-Description:asRaw"], " The report");
    assert!(pdf.get("header:Content-Transfer-Encoding:asRaw").is_none());
    assert!(pdf.get("charset").is_none());
    // A text attachment keeps its bytes and its charset.
    let patch = &root["subParts"][2];
    assert_eq!(patch["blobId"], "blob2");
    assert_eq!(patch["charset"], "us-ascii");
    let uploads: Vec<(String, String)> = uploads
        .into_iter()
        .map(|(bytes, kind)| {
            (
                String::from_utf8(bytes).unwrap().trim_end().to_owned(),
                kind,
            )
        })
        .collect();
    assert_eq!(
        uploads,
        [
            ("%PDF-".to_owned(), "application/pdf".to_owned()),
            ("--- a".to_owned(), "text/x-patch".to_owned())
        ]
    );
}

#[test]
fn what_parts_cant_say_goes_up_whole() {
    let message = |content_type: &str| {
        format!(
            "From: a@example.org\r\nContent-Type: {content_type}\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nx\r\n--b--\r\n"
        )
    };
    for kept in [
        "multipart/signed; boundary=b; protocol=\"application/pgp-signature\"; micalg=pgp-sha256",
        "multipart/encrypted; boundary=b; protocol=\"application/pgp-encrypted\"",
        "multipart/related; boundary=b; type=\"text/html\"",
        "multipart/report; boundary=b; report-type=delivery-status",
    ] {
        assert_eq!(plan(message(kept).as_bytes()), None, "{kept}");
    }
    // An invitation's method, protected headers, S/MIME.
    for kept in [
        "text/calendar; method=REQUEST; charset=utf-8",
        "text/plain; charset=utf-8; protected-headers=v1",
        "application/pkcs7-mime; smime-type=enveloped-data; name=smime.p7m",
    ] {
        let raw = format!("From: a@example.org\r\nContent-Type: {kept}\r\n\r\nx\r\n");
        assert_eq!(plan(raw.as_bytes()), None, "{kept}");
    }
    // Headers that aren't UTF-8.
    assert_eq!(plan(b"Subject: Caf\xe9\r\n\r\nx\r\n"), None);
    // More parts than made one by one.
    let mut many = String::from("Content-Type: multipart/mixed; boundary=b\r\n\r\n");
    for _ in 0..MAX_PARTS {
        many.push_str("--b\r\nContent-Type: text/plain\r\n\r\nx\r\n");
    }
    many.push_str("--b--\r\n");
    assert_eq!(plan(many.as_bytes()), None);
}

#[test]
fn flowed_text_is_sent_as_its_paragraphs() {
    let text = "A long line \r\nthat goes on.\r\n> quoted and \r\n> more\r\n>> deeper\r\n From stuffed\r\n-- \r\nSig\r\n";
    assert_eq!(
        unflow(text, false),
        "A long line that goes on.\n> quoted and more\n>> deeper\nFrom stuffed\n-- \nSig\n"
    );
    // DelSp=yes: the space before a soft break goes with it.
    assert_eq!(
        unflow("Hyphen-\r\nated \r\nword\r\n", true),
        "Hyphen-\natedword\n"
    );
    assert_eq!(unflow("Half \r\nwords\r\n", true), "Halfwords\n");
    // A soft line ending the text still ends its paragraph.
    assert_eq!(unflow("Last \r\n", false), "Last \n");
    let raw = b"From: a@example.org\r\nContent-Type: text/plain; charset=utf-8; format=flowed; delsp=no\r\n\r\nOne \r\ntwo\r\n";
    let (e, _) = email(raw);
    assert_eq!(e["bodyValues"]["1"]["value"], "One two\n");
}

#[test]
fn a_refusal_of_the_description_goes_up_whole() {
    assert!(retry_whole(&json!({ "type": "invalidProperties" })));
    assert!(retry_whole(&json!({ "type": "blobNotFound" })));
    assert!(!retry_whole(&json!({ "type": "overQuota" })));
    assert!(!retry_whole(&json!({ "type": "tooLarge" })));
}
