use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider};
use crate::sync::mime::{is_nested, parse_message, part_bytes};

/// Builds TNEF streams as MS-OXTNEF lays them out.
#[derive(Clone)]
pub(crate) struct Tnef(Vec<u8>);
impl Tnef {
    pub(crate) fn new(code_page: u32) -> Self {
        let mut t = Self(SIGNATURE.to_vec());
        t.0.extend([1, 0]);
        let mut cp = code_page.to_le_bytes().to_vec();
        cp.extend([0; 4]);
        t.attribute(1, 0x0008_9006, &0x0001_0000u32.to_le_bytes())
            .attribute(1, 0x0006_9007, &cp)
    }
    pub(crate) fn attribute(mut self, level: u8, id: u32, data: &[u8]) -> Self {
        self.0.push(level);
        self.0.extend(id.to_le_bytes());
        self.0.extend((data.len() as u32).to_le_bytes());
        self.0.extend(data);
        let sum = data.iter().fold(0u16, |s, &b| s.wrapping_add(b.into()));
        self.0.extend(sum.to_le_bytes());
        self
    }
    pub(crate) fn message(self, props: &[Vec<u8>]) -> Self {
        self.attribute(1, 0x0006_9003, &list(props))
    }
    /// An attachment in attributes alone, as the first versions wrote it.
    pub(crate) fn plain_file(self, title: &[u8], data: &[u8]) -> Self {
        let title = [title, b"\0"].concat();
        self.rendering()
            .attribute(2, 0x0001_8010, &title)
            .attribute(2, 0x0006_800F, data)
    }
    /// One with its properties in attAttachment.
    pub(crate) fn file(self, title: &[u8], data: &[u8], props: &[Vec<u8>]) -> Self {
        self.plain_file(title, data)
            .attribute(2, 0x0006_9005, &list(props))
    }
    pub(crate) fn object(self, props: &[Vec<u8>]) -> Self {
        self.rendering().attribute(2, 0x0006_9005, &list(props))
    }
    fn rendering(self) -> Self {
        self.attribute(2, 0x0006_9002, &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
    }
    pub(crate) fn build(self) -> Vec<u8> {
        self.0
    }
}

pub(crate) fn text_property(id: u16, value: &str) -> Vec<u8> {
    unicode(id, value)
}
pub(crate) fn rtf(text: &str) -> Vec<u8> {
    variable(0x0102, 0x1009, &compressed(text))
}
/// A named property: `property`, by the number `lid` in `set`.
pub(crate) fn named(set: [u8; 16], lid: u32, mut property: Vec<u8>) -> Vec<u8> {
    property[2..4].copy_from_slice(&0x8000u16.to_le_bytes());
    let mut name = set.to_vec();
    name.extend([0; 4]);
    name.extend(lid.to_le_bytes());
    property.splice(4..4, name);
    property
}

fn list(props: &[Vec<u8>]) -> Vec<u8> {
    let mut out = (props.len() as u32).to_le_bytes().to_vec();
    out.extend(props.concat());
    out
}
pub(crate) fn tag(kind: u16, id: u16) -> Vec<u8> {
    [kind.to_le_bytes(), id.to_le_bytes()].concat()
}
pub(crate) fn variable(kind: u16, id: u16, value: &[u8]) -> Vec<u8> {
    let mut out = tag(kind, id);
    out.extend(1u32.to_le_bytes());
    out.extend((value.len() as u32).to_le_bytes());
    out.extend(value);
    out.resize(out.len().next_multiple_of(4), 0);
    out
}
fn unicode(id: u16, value: &str) -> Vec<u8> {
    let bytes: Vec<u8> = value
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    variable(0x001F, id, &bytes)
}
pub(crate) fn string8(id: u16, value: &[u8]) -> Vec<u8> {
    variable(0x001E, id, &[value, b"\0"].concat())
}
pub(crate) fn long(id: u16, value: u32) -> Vec<u8> {
    [tag(0x0003, id), value.to_le_bytes().to_vec()].concat()
}
/// Properties Outlook writes around those read: named (by number and by
/// string), of several values, and shorter than four bytes.
fn others() -> Vec<Vec<u8>> {
    let guid = [7u8; 16];
    let mut by_number = tag(0x0003, 0x8001);
    by_number.extend(guid);
    by_number.extend([0, 0, 0, 0, 0x54, 0x85, 0, 0, 9, 0, 0, 0]);
    let mut by_string = tag(0x001E, 0x8002);
    by_string.extend(guid);
    by_string.extend([1, 0, 0, 0, 6, 0, 0, 0]);
    by_string.extend([b'K', 0, b'w', 0, 0, 0, 0xEE, 0xEE]);
    by_string.extend([1, 0, 0, 0, 2, 0, 0, 0, b'v', 0, 0, 0]);
    let mut several = tag(0x101E, 0x3A58);
    several.extend([2, 0, 0, 0, 2, 0, 0, 0, b'a', 0, 0, 0, 3, 0, 0, 0]);
    several.extend([b'b', b'c', 0, 0]);
    let mut shorts = tag(0x1002, 0x6601);
    shorts.extend([3, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]);
    let mut boolean = tag(0x000B, 0x0002);
    boolean.extend([1, 0, 0, 0]);
    let mut time = tag(0x0040, 0x3007);
    time.extend([0; 8]);
    vec![by_number, by_string, several, shorts, boolean, time]
}
pub(crate) fn embedded(stream: &[u8]) -> Vec<u8> {
    variable(0x000D, 0x3701, &[&IID_MESSAGE, stream].concat())
}
/// Compressed RTF of literals alone (MS-OXRTFCP), a control byte before
/// every eight.
fn compressed(rtf: &str) -> Vec<u8> {
    let body: Vec<u8> = rtf
        .as_bytes()
        .chunks(8)
        .flat_map(|run| std::iter::once(0).chain(run.iter().copied()))
        .collect();
    let mut out = ((body.len() + 12) as u32).to_le_bytes().to_vec();
    out.extend((rtf.len() as u32).to_le_bytes());
    out.extend(b"LZFu");
    out.extend(msg::rtf_crc(&body).to_le_bytes());
    out.extend(body);
    out
}

/// A message carrying `stream` as Exchange sends it, after `text`.
pub(crate) fn carrying(stream: &[u8], text: Option<&str>, ctype: &str) -> Vec<u8> {
    use base64::Engine as _;
    let encoded = base64::engine::general_purpose::STANDARD.encode(stream);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(76)
        .map(|l| std::str::from_utf8(l).unwrap())
        .collect();
    let text = text
        .map(|t| format!("--b\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{t}\r\n"))
        .unwrap_or_default();
    format!(
        "From: Ana <ana@example.org>\r\nSubject: Files\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n{text}--b\r\nContent-Type: {ctype}\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; filename=\"winmail.dat\"\r\n\r\n{}\r\n--b--\r\n",
        lines.join("\r\n")
    )
    .into_bytes()
}

const TNEF: &str = "application/ms-tnef; name=\"winmail.dat\"";

fn read_mail(raw: &[u8]) -> Mail {
    let a = Account::new(Provider::Imap);
    parse_message(raw, &a, "id", Folder::Inbox, "INBOX", 1).unwrap()
}
fn names(m: &Mail) -> Vec<&str> {
    m.attachments().iter().map(|a| a.name.as_str()).collect()
}
fn bytes_of(raw: &[u8], m: &Mail, name: &str) -> Vec<u8> {
    let part = m
        .attachments()
        .iter()
        .find(|a| a.name == name)
        .unwrap()
        .part;
    part_bytes(&mailparse::parse_mail(raw).unwrap(), part).unwrap()
}

#[test]
fn files_are_listed_in_place_of_winmail_dat() {
    let pdf: Vec<u8> = (0..=255u8).cycle().take(5000).collect();
    let mut props = others();
    props.extend([
        unicode(0x3707, "Übersicht der Verkäufe im letzten Quartal.pdf"),
        string8(0x370E, b"application/pdf"),
        long(0x3705, 1),
    ]);
    let logo = [
        unicode(0x3712, "logo@picacho"),
        string8(0x370E, b"image/png"),
    ];
    let stream = Tnef::new(1252)
        .message(&others())
        .file(b"UBERSI~1.PDF", &pdf, &props)
        .plain_file(b"notes.txt", b"ends with a line\r\n")
        .file(b"logo.png", b"\x89PNG\r\n\x1a\n", &logo)
        .plain_file(b"empty.bin", b"")
        .build();
    for ctype in [
        TNEF,
        "application/vnd.ms-tnef",
        "application/octet-stream; name=winmail.dat",
    ] {
        let raw = carrying(&stream, Some("See attached."), ctype);
        let m = read_mail(&raw);
        assert_eq!(m.body.as_deref().map(str::trim), Some("See attached."));
        assert!(m.has_attachments);
        assert_eq!(
            names(&m),
            [
                "Übersicht der Verkäufe im letzten Quartal.pdf",
                "notes.txt",
                "logo.png",
                "empty.bin"
            ]
        );
        assert!(m.attachments().iter().all(|a| is_nested(a.part)));
        let first = &m.attachments()[0];
        assert_eq!((first.mime.as_str(), first.size), ("application/pdf", 5000));
        assert_eq!(m.attachments()[1].mime, "text/plain");
        assert_eq!(bytes_of(&raw, &m, &first.name), pdf);
        assert_eq!(bytes_of(&raw, &m, "notes.txt"), b"ends with a line\r\n");
        assert_eq!(bytes_of(&raw, &m, "logo.png"), b"\x89PNG\r\n\x1a\n");
        assert_eq!(bytes_of(&raw, &m, "empty.bin"), b"");
        assert!(m.inline.get("cid:logo@picacho").is_some());
    }
}

/// §2.3.3.2: the MIME charset, then attOemCodepage, then
/// PidTagInternetCodepage; Unicode needs none.
#[test]
fn names_are_read_in_the_streams_code_page() {
    let name = b"\xce\xf2\xf7\xb8\xf2.doc";
    let read = |stream: Vec<u8>, ctype: &str| {
        let m = read_mail(&carrying(&stream, None, ctype));
        m.attachments()[0].name.clone()
    };
    let stream = Tnef::new(1251).plain_file(name, b"x").build();
    assert_eq!(read(stream, TNEF), "Отчёт.doc");
    let stream = Tnef::new(0)
        .message(&[long(0x3FDE, 28595)])
        .plain_file(b"\xbe\xe2\xe7\xf1\xe2.doc", b"x")
        .build();
    assert_eq!(read(stream, TNEF), "Отчёт.doc");
    let stream = Tnef::new(1252).plain_file(name, b"x").build();
    assert_eq!(
        read(stream, "application/ms-tnef; charset=windows-1251"),
        "Отчёт.doc"
    );
    let stream = Tnef::new(932)
        .file(b"\x95\xf1\x8d\x90.txt", b"x", &[])
        .build();
    assert_eq!(read(stream, TNEF), "報告.txt");
}

/// An attached message is a complete TNEF stream (§2.1.3.4): it's listed
/// as an email, with its own files.
#[test]
fn attached_messages_are_emails() {
    let mut from = vec![4, 0, 0, 0];
    from.extend(6u16.to_le_bytes());
    from.extend(20u16.to_le_bytes());
    from.extend(b"\xce\xeb\xe5\xe3 \0SMTP:oleg@example.ru\0\0\0\0\0\0\0\0");
    let innermost = Tnef::new(1252)
        .attribute(1, 0x0001_8004, b"Deepest\0")
        .plain_file(b"deep.txt", b"deep")
        .build();
    let inner = Tnef::new(1251)
        .attribute(1, 0x0000_8000, &from)
        .attribute(1, 0x0001_8004, b"\xcf\xeb\xe0\xed\0")
        .attribute(
            1,
            0x0003_8005,
            &[0xd4, 7, 2, 0, 0x11, 0, 0x0b, 0, 0x19, 0, 0x23, 0, 2, 0],
        )
        .message(&[string8(0x1000, b"\xd2\xe5\xea\xf1\xf2")])
        .plain_file(b"plan.txt", b"the plan")
        .object(&[unicode(0x3001, "Deepest"), embedded(&innermost)])
        .build();
    let stream = Tnef::new(1252)
        .object(&[long(0x3705, 5), unicode(0x3001, "План"), embedded(&inner)])
        .build();
    let raw = carrying(&stream, Some("Forwarded."), TNEF);
    let m = read_mail(&raw);
    assert_eq!(names(&m), ["План.eml"]);
    assert_eq!(m.attachments()[0].mime, "message/rfc822");
    let eml = bytes_of(&raw, &m, "План.eml");
    let attached = read_mail(&eml);
    assert_eq!(attached.subject, "План");
    assert_eq!(attached.from, "oleg@example.ru");
    assert_eq!(attached.date, 1_077_017_135);
    assert_eq!(attached.body.as_deref().map(str::trim), Some("Текст"));
    assert_eq!(names(&attached), ["plan.txt", "Deepest.eml"]);
    let deepest = read_mail(&bytes_of(&eml, &attached, "Deepest.eml"));
    assert_eq!(names(&deepest), ["deep.txt"]);
}

/// The body in a TNEF stream is shown where the message has no other.
#[test]
fn the_only_body_is_shown() {
    let html = "<p>\u{41f}\u{440}\u{438}\u{432}\u{435}\u{442} <b>all</b></p>";
    let (bytes, _, _) = encoding_rs::WINDOWS_1251.encode(html);
    let stream = Tnef::new(1252)
        .message(&[variable(0x0102, 0x1013, &bytes), long(0x3FDE, 1251)])
        .build();
    let m = read_mail(&carrying(&stream, None, TNEF));
    assert_eq!(m.html.as_deref(), Some(html));
    assert_eq!(m.body.as_deref(), Some("Привет all"));
    assert!(!m.has_attachments, "{:?}", names(&m));

    let from_html = r"{\rtf1\ansi\ansicpg1252\fromhtml1 {\*\htmltag <p>}caf\'e9{\*\htmltag </p>}}";
    let stream = Tnef::new(1252)
        .message(&[variable(0x0102, 0x1009, &compressed(from_html))])
        .plain_file(b"menu.txt", b"soup")
        .build();
    let raw = carrying(&stream, None, TNEF);
    let m = read_mail(&raw);
    assert_eq!(m.html.as_deref(), Some("<p>café</p>"));
    assert_eq!(bytes_of(&raw, &m, "menu.txt"), b"soup");

    let rtf = r"{\rtf1\ansi\ansicpg1252 {\b Rich} text\par Bye}";
    let stream = Tnef::new(1252)
        .message(&[variable(0x0102, 0x1009, &compressed(rtf))])
        .build();
    let m = read_mail(&carrying(&stream, None, TNEF));
    assert_eq!(m.body.as_deref(), Some("Rich text\nBye"));

    // With a body of the message's own, before it or after, that one is
    // shown; a stream with nothing else to give stays as it is.
    let m = read_mail(&carrying(&stream, Some("Own text"), TNEF));
    assert_eq!(m.body.as_deref().map(str::trim), Some("Own text"));
    assert_eq!(names(&m), ["winmail.dat"]);
}

/// A chosen encoding is for the message's own parts: a TNEF text is
/// decoded already.
#[test]
fn a_chosen_encoding_leaves_its_text_alone() {
    let stream = Tnef::new(1252)
        .message(&[unicode(0x1000, "Año nuevo")])
        .build();
    let raw = carrying(&stream, None, TNEF);
    let read = crate::sync::mime::ReadAs {
        charset: Some(encoding_rs::KOI8_R),
        language: None,
        typed: false,
    };
    let a = Account::new(Provider::Imap);
    let m = crate::sync::mime::parse_message_as(&raw, &a, "id", Folder::Inbox, "INBOX", 1, read)
        .unwrap();
    assert_eq!(m.body.as_deref(), Some("Año nuevo"));
}

/// What can't be read leaves winmail.dat listed; so does a stream of which
/// only some can, beside the files that are.
#[test]
fn unreadable_streams_stay_attached() {
    let good = Tnef::new(1252).plain_file(b"a.txt", b"first").build();
    let whole = Tnef(good.clone()).plain_file(b"b.txt", b"second").build();
    for broken in [b"not TNEF at all".as_slice(), &SIGNATURE, b"", &whole[..40]] {
        let raw = carrying(broken, Some("Hi"), TNEF);
        let m = read_mail(&raw);
        assert_eq!(names(&m), ["winmail.dat"]);
        assert_eq!(bytes_of(&raw, &m, "winmail.dat"), broken);
    }
    let cut = &whole[..whole.len() - 5];
    let raw = carrying(cut, Some("Hi"), TNEF);
    let m = read_mail(&raw);
    // The second's data is cut short: not shown as if it were whole.
    assert_eq!(names(&m), ["a.txt", "winmail.dat"]);
    assert_eq!(bytes_of(&raw, &m, "winmail.dat"), cut);
    // A line end a gateway added is no damage.
    let raw = carrying(&[&whole[..], b"\r\n"].concat(), Some("Hi"), TNEF);
    assert_eq!(names(&read_mail(&raw)), ["a.txt", "b.txt"]);
}

/// Names and types from the stream can't add headers, folders, or types
/// that would hide the file.
#[test]
fn names_and_types_are_made_safe() {
    let props = |name: &str, mime: &[u8]| [unicode(0x3707, name), string8(0x370E, mime)];
    let stream = Tnef::new(1252)
        .file(
            b"x",
            b"1",
            &props("..\\..\\Startup\\run.bat", b"text/x-moz-deleted"),
        )
        .file(
            b"x",
            b"2",
            &props(
                "a\r\nX-Evil: 1\r\n\r\nb.txt",
                b"multipart/mixed; boundary=x",
            ),
        )
        .file(
            b"x",
            b"3",
            &props("doc\u{202e}fdp.exe", b"text/plain\r\nX: y"),
        )
        .file(b"", b"4", &[string8(0x3703, b".pdf")])
        .build();
    let raw = carrying(&stream, Some("Hi"), TNEF);
    let m = read_mail(&raw);
    let listed = names(&m);
    assert_eq!(
        listed,
        [
            "run.bat",
            "aX-Evil: 1b.txt",
            "docfdp.exe",
            "attachment-4.pdf"
        ]
    );
    assert!(crate::manage::backend::opened::runs_code(listed[0]));
    assert!(crate::manage::backend::opened::runs_code(listed[2]));
    assert!(
        m.attachments()[..3]
            .iter()
            .all(|a| a.mime == "application/octet-stream"),
        "{:?}",
        m.attachments()
    );
    for (i, a) in m.attachments().iter().enumerate() {
        assert_eq!(bytes_of(&raw, &m, &a.name), (i + 1).to_string().as_bytes());
    }
}

/// Every cut, and bytes changed anywhere, are read without a panic or an
/// allocation a length only claims.
#[test]
fn hostile_streams_are_bounded() {
    let mut inner = Tnef::new(1252).plain_file(b"x", b"y").build();
    for _ in 0..MAX_DEPTH * 3 {
        inner = Tnef::new(1252).object(&[embedded(&inner)]).build();
    }
    let m = read_mail(&carrying(&inner, None, TNEF));
    assert!(names(&m).contains(&"winmail.dat"));

    let mut props = others();
    props.push(variable(0x0102, 0x1009, &compressed(r"{\rtf1 text}")));
    let good = Tnef::new(1252)
        .message(&props)
        .file(b"a.txt", b"data", &others())
        .build();
    let ctype = mailparse::parse_content_type("application/ms-tnef");
    for cut in 0..good.len() {
        let _ = unpack(&good[..cut], &ctype, true);
    }
    for at in 6..good.len() {
        for value in [0, 0x1f, 0x7f, 0xff] {
            let mut changed = good.clone();
            changed[at] = value;
            let _ = unpack(&changed, &ctype, true);
        }
    }
    // Values counted but not there, of a size and of none.
    for kind in [0x1000u16, 0x1001, 0x1002, 0x1048, 0x101F] {
        let endless = [tag(kind, 1), u32::MAX.to_le_bytes().to_vec()].concat();
        let _ = unpack(&Tnef::new(0).message(&[endless]).build(), &ctype, true);
    }
    let mut many = Tnef::new(1252);
    for _ in 0..MAX_FILES + 5 {
        many = many.plain_file(b"n.txt", b"n");
    }
    let m = read_mail(&carrying(&many.build(), None, TNEF));
    assert_eq!(m.attachments().len(), MAX_FILES + 1);
    assert_eq!(names(&m).last(), Some(&"winmail.dat"));
}

/// The files' text is found by a search of attachments, as files attached
/// to the message are.
#[test]
fn files_are_read_for_the_index() {
    let stream = Tnef::new(1252)
        .plain_file(b"notes.txt", b"the word is xylophone")
        .build();
    let raw = carrying(&stream, Some("Hi"), TNEF);
    let found = crate::manage::attachment_text::extract(&raw, None).text;
    assert!(found.contains("notes.txt") && found.contains("xylophone"));
    assert!(!found.contains("winmail"), "{found}");
    // A stream in a stream in a stream… ends.
    let mut inner = stream;
    for _ in 0..500 {
        inner = Tnef::new(1252).plain_file(b"winmail.dat", &inner).build();
    }
    let _ = crate::manage::attachment_text::extract(&carrying(&inner, None, TNEF), None);
}

/// A wrong checksum hides nothing, but winmail.dat is listed too: unless
/// it's the message class's (§2.3.3.4), or the writer fills none in.
#[test]
fn a_wrong_checksum_lists_the_stream_too() {
    let stream = Tnef::new(1252)
        .attribute(1, 0x0007_8008, b"IPM.Microsoft Mail.Note\0")
        .plain_file(b"a.txt", b"first")
        .build();
    let listed = |stream: &[u8]| {
        let m = read_mail(&carrying(stream, Some("Hi"), TNEF));
        names(&m).join(" ")
    };
    assert_eq!(listed(&stream), "a.txt");
    let mut damaged = stream.clone();
    let data = memchr::memmem::find(&stream, b"first").unwrap();
    damaged[data] = b'F';
    assert_eq!(listed(&damaged), "a.txt winmail.dat");
    let mut class = stream.clone();
    let name = memchr::memmem::find(&stream, b"IPM.").unwrap();
    class[name + 24] ^= 0xFF;
    assert_eq!(listed(&class), "a.txt");
    // None filled in.
    let mut none = stream[..6].to_vec();
    let mut c = Cursor(&stream[6..]);
    while !c.0.is_empty() {
        let head = c.take(9).unwrap();
        let len = u32::from_le_bytes(head[5..9].try_into().unwrap()) as usize;
        none.extend(head);
        none.extend(c.take(len).unwrap());
        none.extend([0, 0]);
        c.take(2).unwrap();
    }
    assert_eq!(listed(&none), "a.txt");
}

/// MS-OXRTFCP §2.2.3.2: text whose CRC is wrong is damaged. It's shown
/// where there's no other, and the stream with it.
#[test]
fn damaged_rtf_is_second_to_any_other_text() {
    let mut damaged = compressed(r"{\rtf1\ansi Rich text}");
    assert!(msg::rtf_is_whole(&damaged));
    damaged[12] ^= 1;
    assert!(!msg::rtf_is_whole(&damaged));
    let rtf = variable(0x0102, 0x1009, &damaged);
    let stream = Tnef::new(1252).message(std::slice::from_ref(&rtf)).build();
    let m = read_mail(&carrying(&stream, None, TNEF));
    assert_eq!(m.body.as_deref(), Some("Rich text"));
    assert_eq!(names(&m), ["winmail.dat"]);
    let stream = Tnef::new(1252)
        .message(&[rtf, unicode(0x1000, "Plain text")])
        .build();
    let m = read_mail(&carrying(&stream, None, TNEF));
    assert_eq!(m.body.as_deref().map(str::trim), Some("Plain text"));
    assert!(m.html.is_none());
}

/// MS-OXRTFCP §3.3.1's example: the CRC of "{\\rtf1 " and so on compressed.
#[test]
fn the_rtf_crc_is_the_specs() {
    let input = [
        0x03, 0x00, 0x0a, 0x00, 0x72, 0x63, 0x70, 0x67, 0x31, 0x32, 0x35, 0x42, 0x32, 0x0a, 0xf3,
        0x20, 0x68, 0x65, 0x6c, 0x09, 0x00, 0x20, 0x62, 0x77, 0x05, 0xb0, 0x6c, 0x64, 0x7d, 0x0a,
        0x80, 0x0f, 0xa0,
    ];
    assert_eq!(msg::rtf_crc(&input), 0xa7c7_c5f1);
}

/// §2.1.3.3.15 and MS-OXCMSG §2.2.2.20: a file from a Mac, by either sign.
#[test]
fn macbinary_attachments_give_their_data_fork() {
    let mac = crate::sync::mime::macbinary::encode(b"Report", b"PDF ", b"%PDF-1.4", b"icons");
    let mut rendering = [0; 14];
    (rendering[0], rendering[10]) = (1, 1);
    let stream = Tnef::new(1252)
        .attribute(2, 0x0006_9002, &rendering)
        .attribute(2, 0x0006_800F, &mac)
        .file(b"sales.pdf", &mac, &[variable(0x0102, 0x3702, &MAC_BINARY)])
        .file(
            b"not.pdf",
            b"%PDF-1.7",
            &[variable(0x0102, 0x3702, &MAC_BINARY)],
        )
        .plain_file(b"plain.bin", &mac)
        .build();
    let raw = carrying(&stream, Some("Hi"), TNEF);
    let m = read_mail(&raw);
    assert_eq!(names(&m), ["Report", "sales.pdf", "not.pdf", "plain.bin"]);
    assert_eq!(bytes_of(&raw, &m, "Report"), b"%PDF-1.4");
    assert_eq!(m.attachments()[0].mime, "application/pdf");
    assert_eq!(bytes_of(&raw, &m, "sales.pdf"), b"%PDF-1.4");
    assert_eq!(bytes_of(&raw, &m, "not.pdf"), b"%PDF-1.7");
    assert_eq!(bytes_of(&raw, &m, "plain.bin"), mac);
}

/// A file kept on the web is a link in the message; one on a server or a
/// disk is no link, and nothing asks for it.
#[test]
fn files_kept_elsewhere_are_links_only_on_the_web() {
    let by_reference = |method: u32, path: &str| {
        Tnef::new(1252)
            .object(&[
                long(0x3705, method),
                unicode(0x3707, "Q3 <plan>.docx"),
                unicode(0x370D, path),
            ])
            .build()
    };
    let web = by_reference(7, "https://example.org/d/1?a=1&b=\"2");
    let m = read_mail(&carrying(&web, Some("See this."), TNEF));
    assert!(m.attachments().is_empty());
    let body = m.body.as_deref().unwrap();
    assert!(body.starts_with("See this."), "{body}");
    assert!(
        body.ends_with("Q3 <plan>.docx: https://example.org/d/1?a=1&b=%222"),
        "{body}"
    );
    let html = carrying(&web, Some("x"), TNEF);
    let html = String::from_utf8(html)
        .unwrap()
        .replace("text/plain", "text/html");
    let m = read_mail(html.as_bytes());
    assert!(
        m.html.as_deref().unwrap().ends_with(
            "<p><a href=\"https://example.org/d/1?a=1&amp;b=%222\">Q3 &lt;plan&gt;.docx</a> (example.org)</p>"
        ),
        "{:?}",
        m.html
    );
    for (method, path) in [
        (2, r"\\\\server\\share\\q3.docx"),
        (4, r"C:\\q3.docx"),
        (7, "file://server/share/q3.docx"),
        (7, "javascript:alert(1)"),
        (7, "https://bank.example@evil.example/"),
        (1, "https://example.org/d/1"),
    ] {
        let m = read_mail(&carrying(&by_reference(method, path), Some("Hi"), TNEF));
        assert_eq!(names(&m), ["winmail.dat"], "{path}");
        assert_eq!(m.body.as_deref().map(str::trim), Some("Hi"));
    }
}

/// A damaged level byte ends what can be read, and says so (§2.1.3.2: 1 or
/// 2); line breaks and zeros after the end are what gateways leave.
#[test]
fn damage_between_attributes_lists_the_stream_too() {
    let first = Tnef::new(1252).plain_file(b"a.txt", b"first").build();
    let whole = Tnef(first.clone()).plain_file(b"b.txt", b"second").build();
    let mut damaged = whole.clone();
    damaged[first.len()] = 3;
    let listed = |stream: &[u8]| names(&read_mail(&carrying(stream, Some("Hi"), TNEF))).join(" ");
    assert_eq!(listed(&damaged), "a.txt winmail.dat");
    for tail in [&b"\r\n"[..], &[0; 40], b"\r\n\r\n\0", b"--x"] {
        assert_eq!(
            listed(&[&whole[..], tail].concat()),
            "a.txt b.txt",
            "{tail:?}"
        );
    }
}
