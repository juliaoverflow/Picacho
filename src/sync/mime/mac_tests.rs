use super::super::{applefile, binhex, macbinary, parse_message, part_bytes, strip};
use crate::manage::model::{Account, Attachment, Folder, Mail, Provider};
use base64::Engine as _;

fn read(raw: &[u8]) -> Mail {
    let account = Account::new(Provider::Imap);
    parse_message(raw, &account, "x:INBOX:1:1", Folder::Inbox, "INBOX", 1).unwrap()
}

fn base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn names(m: &Mail) -> Vec<&str> {
    m.attachments().iter().map(|a| a.name.as_str()).collect()
}

fn bytes_of(raw: &[u8], a: &Attachment) -> Vec<u8> {
    part_bytes(&mailparse::parse_mail(raw).unwrap(), a.part).unwrap()
}

/// A message with some text, then `parts` (each its headers and body).
fn message(parts: &[String]) -> Vec<u8> {
    let mut out = String::from(
        "From: ana@example.org\r\nSubject: Files\r\nMIME-Version: 1.0\r\n\
         Content-Type: multipart/mixed; boundary=mix\r\n\r\n\
         --mix\r\nContent-Type: text/plain\r\n\r\nSee attached.\r\n",
    );
    for part in parts {
        out.push_str(&format!("--mix\r\n{part}\r\n"));
    }
    out.push_str("--mix--\r\n");
    out.into_bytes()
}

/// An AppleDouble header, and a BinHex file, for others' tests.
pub(crate) fn apple_header(entries: &[(u32, &[u8])]) -> Vec<u8> {
    applefile::encode(true, entries)
}
pub(crate) fn hqx_file(name: &[u8], kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    binhex::encode(name, kind, data, b"")
}

fn double(outer: &str, header: &str, header_bytes: &[u8], data: &str) -> String {
    format!(
        "Content-Type: multipart/appledouble; boundary=mac{outer}\r\n\r\n\
         --mac\r\nContent-Type: application/applefile{header}\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{}\r\n\
         --mac\r\n{data}\r\n--mac--",
        base64(header_bytes)
    )
}

fn resource_fork() -> Vec<u8> {
    applefile::encode(true, &[(9, &[0; 32]), (2, b"icons and such")])
}

const PDF: &str = "Content-Type: application/pdf; name=\"report.pdf\"\r\n\
    Content-Disposition: inline; filename=\"report.pdf\"\r\n\
    Content-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQ=";

#[test]
fn an_appledouble_is_its_data_fork_alone() {
    let raw = message(&[
        double("", "; name=\"report.pdf\"", &resource_fork(), PDF),
        "Content-Type: text/csv; name=a.csv\r\n\r\na,b".into(),
    ]);
    let m = read(&raw);
    assert_eq!(names(&m), ["report.pdf", "a.csv"]);
    let pdf = &m.attachments()[0];
    assert_eq!(pdf.mime, "application/pdf");
    // Leaves keep their numbers: the header is leaf 1.
    assert_eq!((pdf.part, m.attachments()[1].part), (2, 3));
    assert_eq!(pdf.size, 8);
    assert_eq!(bytes_of(&raw, pdf), b"%PDF-1.4");
    assert_eq!(bytes_of(&raw, &m.attachments()[1]), b"a,b");
    assert_eq!(m.body.as_deref(), Some("See attached."));
}

/// RFC 1740 §4a's example names only the header; Real Name is in it.
#[test]
fn a_nameless_data_fork_is_named_by_its_file() {
    const GIF: &str = "Content-Type: image/gif\r\n\r\nGIF89a";
    let header = |name: &[u8]| applefile::encode(true, &[(2, b"r"), (3, name)]);
    let raw = message(&[double("", "; name=\"My-new-car\"", &resource_fork(), GIF)]);
    let m = read(&raw);
    assert_eq!(names(&m), ["My-new-car"]);
    assert_eq!(m.attachments()[0].mime, "image/gif");
    assert_eq!(bytes_of(&raw, &m.attachments()[0]), b"GIF89a");

    let raw = message(&[double("", "", &header(b"Voiture\xc9 1/2.gif"), GIF)]);
    assert_eq!(names(&read(&raw)), ["Voiture… 1_2.gif"]);
    let raw = message(&[double("; name=outer.gif", "", &header(b"inner"), GIF)]);
    assert_eq!(names(&read(&raw)), ["outer.gif"]);
    // A name can't add header fields of its own, and reads back as it was.
    let odd = "a\"b\\c; x=y'é%41.gif";
    let raw = message(&[double("", "", &header(odd.as_bytes()), GIF)]);
    assert_eq!(names(&read(&raw)), [odd]);
    let raw = message(&[double("", "", &header(b"a\r\nX-Evil: 1\r\n\r\nb"), GIF)]);
    assert_eq!(names(&read(&raw)), ["aX-Evil: 1b"]);
    assert_eq!(bytes_of(&raw, &read(&raw).attachments()[0]), b"GIF89a");

    // Nameless text is a file where the header names it, else the message's.
    let text = "Content-Type: text/plain\r\n\r\nNotes";
    let m = read(&message(&[double("", "", &header(b"notes"), text)]));
    assert_eq!(names(&m), ["notes"]);
    let m = read(&message(&[double("", "", &resource_fork(), text)]));
    assert!(m.attachments().is_empty());
    assert_eq!(m.body.as_deref(), Some("See attached.\n\nNotes"));
}

#[test]
fn what_isnt_a_whole_appledouble_is_listed_as_it_came() {
    let named = "; name=\"report.pdf\"";
    let empty = "Content-Type: application/pdf; name=\"report.pdf\"\r\n\r\n";
    for part in [
        // Not AppleDouble inside, and no data fork.
        double("", named, b"not a header", PDF),
        double("", named, &resource_fork(), empty),
        // An AppleSingle in the header's place.
        double("", named, &applefile::encode(false, &[(1, b"d")]), empty),
    ] {
        let raw = message(&[part]);
        assert_eq!(read(&raw).attachments().len(), 2);
    }
    // A header sent without its data fork.
    let raw = message(&[format!(
        "Content-Type: application/applefile; name=\"._a.pdf\"\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{}",
        base64(&resource_fork())
    )]);
    let m = read(&raw);
    assert_eq!(names(&m), ["._a.pdf"]);
    assert_eq!(bytes_of(&raw, &m.attachments()[0]), resource_fork());
}

#[test]
fn an_applesingle_is_its_data_fork() {
    let single = applefile::encode(
        false,
        &[
            (3, b"Report"),
            (9, b"PDF CARO"),
            (2, b"res"),
            (1, b"%PDF-1.4"),
        ],
    );
    let raw = message(&[format!(
        "Content-Type: application/applefile; name=\"Report\"\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{}",
        base64(&single)
    )]);
    let m = read(&raw);
    assert_eq!(names(&m), ["Report"]);
    // No extension: its type is the Finder's.
    assert_eq!(m.attachments()[0].mime, "application/pdf");
    assert_eq!(m.attachments()[0].size, 8);
    assert_eq!(bytes_of(&raw, &m.attachments()[0]), b"%PDF-1.4");
}

fn hqx(kind: &str, name: &str, file: &[u8]) -> String {
    format!(
        "Content-Type: {kind}; name=\"{name}\"\r\n\r\n{}",
        std::str::from_utf8(file).unwrap()
    )
}

#[test]
fn binhex_is_the_file_it_holds() {
    let file = binhex::encode(b"Budget.xls", b"XLS8", b"\xd0\xcf\x11\xe0 cells", b"res");
    for (kind, name) in [
        ("application/mac-binhex40", "Budget"),
        ("APPLICATION/Mac-BinHex40", "Budget.hqx"),
        ("application/octet-stream", "Budget.HQX"),
        ("text/plain", "Budget.hqx"),
    ] {
        let raw = message(&[hqx(kind, name, &file)]);
        let m = read(&raw);
        assert_eq!(names(&m), ["Budget.xls"], "{kind}");
        let a = &m.attachments()[0];
        assert_eq!(a.mime, "application/vnd.ms-excel");
        assert_eq!(a.size, 10);
        assert_eq!(bytes_of(&raw, a), b"\xd0\xcf\x11\xe0 cells");
    }
    // Without a name on the part, which wasn't listed at all.
    let raw = message(&[format!(
        "Content-Type: application/mac-binhex40\r\n\r\n{}",
        std::str::from_utf8(&file).unwrap()
    )]);
    assert_eq!(names(&read(&raw)), ["Budget.xls"]);
}

/// The warnings about programs go by the name listed, so by the name inside.
#[test]
fn a_program_in_binhex_is_listed_as_one() {
    let file = binhex::encode(b"invoice.exe", b"PDF ", b"MZ", b"");
    let raw = message(&[hqx("application/mac-binhex40", "invoice.pdf", &file)]);
    let m = read(&raw);
    assert_eq!(names(&m), ["invoice.exe"]);
    assert!(crate::manage::backend::opened::runs_code(names(&m)[0]));
    assert_ne!(m.attachments()[0].mime, "application/pdf");
}

#[test]
fn damaged_binhex_is_listed_as_it_came() {
    let mut file = binhex::encode(b"a.txt", b"TEXT", b"some text in a file", b"");
    let at = memchr::memchr(b':', &file).unwrap() + 40;
    file[at] = if file[at] == b'!' { b'"' } else { b'!' };
    for file in [
        file,
        binhex::encode(b"a", b"rsrc", b"", b"icons"),
        b"not BinHex".to_vec(),
    ] {
        let raw = message(&[hqx("application/mac-binhex40", "a.hqx", &file)]);
        let m = read(&raw);
        assert_eq!(names(&m), ["a.hqx"]);
        assert_eq!(m.attachments()[0].mime, "application/mac-binhex40");
        assert_eq!(
            bytes_of(&raw, &m.attachments()[0]).trim_ascii_end(),
            file.trim_ascii_end()
        );
    }
}

/// A picture the HTML shows, sent in BinHex, shows.
#[test]
fn a_wrapped_picture_shows_in_the_html() {
    let file = binhex::encode(b"cat.png", b"PNGf", b"\x89PNG-1", b"");
    let raw = message(&[format!(
        "Content-Type: application/mac-binhex40; name=cat\r\nContent-ID: <cat@x>\r\n\r\n{}",
        std::str::from_utf8(&file).unwrap()
    )]);
    assert_eq!(
        read(&raw).inline.get("cid:cat@x").unwrap()[..],
        b"\x89PNG-1"[..]
    );
}

/// Taking an AppleDouble out takes its resource fork too, and the parts
/// after it keep their numbers.
#[test]
fn removing_an_appledouble_removes_both_forks() {
    let raw = message(&[
        double("", "; name=\"report.pdf\"", &resource_fork(), PDF),
        "Content-Type: text/csv; name=a.csv\r\n\r\na,b".into(),
        hqx(
            "application/mac-binhex40",
            "b",
            &binhex::encode(b"b.txt", b"TEXT", b"text", b""),
        ),
    ]);
    let when = chrono::DateTime::parse_from_rfc3339("2026-12-22T10:00:00Z").unwrap();
    let removal = |part| strip::Removal {
        part,
        saved_as: None,
    };
    let out = strip::strip(&raw, &[removal(2), removal(4)], &when).unwrap();
    assert_eq!(out.names, ["report.pdf", "b.txt"]);
    let text = String::from_utf8(out.raw.clone()).unwrap();
    assert!(!text.contains(&base64(&resource_fork())));
    assert!(!text.contains("BinHex"));
    let m = read(&out.raw);
    assert_eq!(names(&m), ["a.csv"]);
    assert_eq!(bytes_of(&out.raw, &m.attachments()[0]), b"a,b");
}

/// A part listed by its own source is found again by what programs name
/// (`saved_part`), and its words are searched.
#[test]
fn what_a_mac_file_holds_is_found_and_searched() {
    let file = binhex::encode(b"notes.txt", b"TEXT", b"the walrus agenda", b"");
    let raw = message(&[
        hqx("application/mac-binhex40", "notes", &file),
        double("", "; name=\"report.pdf\"", &resource_fork(), PDF),
    ]);
    let m = read(&raw);
    let a = &m.attachments()[0];
    let saved = crate::manage::attachment_files::saved_part(&raw, a.part, &a.name, &a.mime);
    assert_eq!(saved.unwrap().unwrap(), b"the walrus agenda");
    let text = crate::manage::attachment_text::extract(&raw, None).text;
    assert!(
        text.contains("walrus") && text.contains("notes.txt"),
        "{text}"
    );
    assert_eq!(text.matches("report.pdf").count(), 1, "{text}");
}

#[test]
fn a_mac_file_in_an_odd_place_never_panics() {
    let nested = double(
        "",
        "",
        &resource_fork(),
        &double("", "", &resource_fork(), PDF),
    );
    let same = double(
        "",
        "",
        &resource_fork(),
        "Content-Type: application/applefile\r\n\r\nx",
    );
    for part in [
        nested,
        same,
        "Content-Type: multipart/appledouble; boundary=mac\r\n\r\n--mac--".to_owned(),
        "Content-Type: multipart/appledouble\r\n\r\nx".to_owned(),
    ] {
        read(&message(&[part]));
    }
}

#[test]
fn a_macbinary_attachment_is_the_file_in_it() {
    let bytes = macbinary::encode(b"R\x8esum\x8e", b"PDF ", b"%PDF-1.4", b"icons");
    let part = |mime: &str| {
        format!(
            "Content-Type: {mime}; name=\"resume.bin\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}",
            base64(&bytes)
        )
    };
    let raw = message(&[
        part("application/x-macbinary"),
        part("application/octet-stream"),
    ]);
    let m = read(&raw);
    // Only what says it's MacBinary is taken for it.
    assert_eq!(names(&m), ["Résumé", "resume.bin"]);
    assert_eq!(m.attachments()[0].mime, "application/pdf");
    assert_eq!(bytes_of(&raw, &m.attachments()[0]), b"%PDF-1.4");
    assert_eq!(bytes_of(&raw, &m.attachments()[1]), bytes);
}
