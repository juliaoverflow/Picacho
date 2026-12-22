use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider};
use crate::sync::mime::{ReadAs, is_nested, parse_message_as, part_bytes};

/// `data` as `uuencode` writes it, zeros as `zero`.
fn encoded(name: &str, data: &[u8], zero: char) -> String {
    let c = |v: u32| match (v & 0x3F) as u8 {
        0 => zero,
        v => char::from(v + b' '),
    };
    let mut out = format!("begin 644 {name}\n");
    for line in data.chunks(LINE) {
        out.push(c(line.len() as u32));
        for group in line.chunks(3) {
            let byte = |i: usize| u32::from(group.get(i).copied().unwrap_or(0));
            let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
            out.extend([18, 12, 6, 0].map(|shift| c(bits >> shift)));
        }
        out.push('\n');
    }
    format!("{out}{zero}\nend\n")
}

fn message(content_type: &str, body: &str) -> Vec<u8> {
    let headers = format!("From: Ana <ana@example.org>\r\nSubject: File\r\n{content_type}\r\n");
    [
        headers.into_bytes(),
        body.replace('\n', "\r\n").into_bytes(),
    ]
    .concat()
}

fn read(raw: &[u8], charset: Option<&'static encoding_rs::Encoding>) -> Mail {
    let a = Account::new(Provider::Imap);
    let read = ReadAs {
        charset,
        language: None,
    };
    parse_message_as(raw, &a, "id", Folder::Inbox, "INBOX", 1, read).unwrap()
}

fn data(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 7 % 256) as u8).collect()
}

#[test]
fn a_known_block_is_decoded() {
    let text = "begin 644 cat.txt\n#0V%T\n`\nend\n";
    let (files, rest) = take_out(text.as_bytes()).unwrap();
    assert_eq!(
        (files[0].name.as_str(), &files[0].data[..]),
        ("cat.txt", &b"Cat"[..])
    );
    assert!(rest.is_empty());
    // Python's binascii.b2a_uu of the bytes 0 to 59.
    let python = concat!(
        "M  $\" P0%!@<(\"0H+# T.#Q 1$A,4%187&!D:&QP='A\\@(2(C)\"4F)R@I*BLL\n",
        "/+2XO,#$R,S0U-C<X.3H[\n",
    );
    let sixty: Vec<u8> = (0..60).collect();
    let ours = encoded("n", &sixty, ' ');
    assert_eq!(ours, format!("begin 644 n\n{python} \nend\n"));
    let (files, _) = take_out(ours.as_bytes()).unwrap();
    assert_eq!(&files[0].data[..], sixty);
}

#[test]
fn files_in_the_text_are_attachments() {
    for len in [1, 2, 3, 44, 45, 46, 90, 1000] {
        for zero in ['`', ' '] {
            let picture = data(len);
            let body = format!(
                "Hello,\n\nthe picture:\n\n{}\nand notes:\n\n{}\nBye\n",
                encoded("photo.gif", &picture, zero),
                encoded("My notes.txt", b"Some notes", zero)
            );
            // As sent, and with the spaces at the ends of lines lost.
            let stripped: String = body
                .lines()
                .map(|l| format!("{}\n", l.trim_end()))
                .collect();
            for body in [body, stripped] {
                let raw = message("", &body);
                let m = read(&raw, None);
                assert_eq!(
                    m.body.as_deref(),
                    Some("Hello,\r\n\r\nthe picture:\r\n\r\nand notes:\r\n\r\nBye\r\n")
                );
                assert!(m.has_attachments);
                let listed: Vec<_> = m
                    .attachments()
                    .iter()
                    .map(|a| (a.name.as_str(), a.mime.as_str(), a.size))
                    .collect();
                assert_eq!(
                    listed,
                    [
                        ("photo.gif", "image/gif", len),
                        ("My notes.txt", "text/plain", 10)
                    ]
                );
                assert!(m.attachments().iter().all(|a| is_nested(a.part)));
                let parsed = mailparse::parse_mail(&raw).unwrap();
                let file = |i: usize| part_bytes(&parsed, m.attachments()[i].part).unwrap();
                assert_eq!(
                    (file(0), file(1)),
                    (picture.clone(), b"Some notes".to_vec())
                );
            }
        }
    }
}

#[test]
fn base64_blocks_are_read() {
    let long = data(100);
    let lines: String = long
        .chunks(LINE)
        .map(|l| base64::engine::general_purpose::STANDARD.encode(l) + "\n")
        .collect();
    let raw = message("", &format!("Hi\nbegin-base64 0644 a/b.bin\n{lines}====\n"));
    let m = read(&raw, None);
    assert_eq!(m.body.as_deref(), Some("Hi\r\n"));
    assert_eq!(m.attachments()[0].name, "b.bin");
    let parsed = mailparse::parse_mail(&raw).unwrap();
    assert_eq!(part_bytes(&parsed, m.attachments()[0].part).unwrap(), long);
}

/// Anything short of a whole, exact block stays in the text.
#[test]
fn prose_quotes_and_partial_blocks_stay() {
    let block = encoded("a.bin", &data(100), '`');
    let quoted: String = block.lines().map(|l| format!("> {l}\n")).collect();
    let indented: String = block.lines().map(|l| format!("  {l}\n")).collect();
    let lines: Vec<&str> = block.lines().collect();
    let cut = |from: usize, to: usize| lines[from..to].join("\n") + "\n";
    let without = |i: usize| {
        let mut l = lines.clone();
        l.remove(i);
        l.join("\n") + "\n"
    };
    let texts = [
        "begin 644 the work now\nand we end\nend\n".to_owned(),
        "begin 2024 with a plan\n\nend\n".into(),
        "begin 644 plan\n\nend\n".into(),
        "begin 644 plan\n`\nend\n".into(),
        "begin 644 NOTES\nHELLO THERE\n\nend\n".into(),
        "begin 644 NOTES\nMEET ME THERE\n\nend\n".into(),
        "begin at the end\nend\n".into(),
        "begin 999 a.bin\n#0V%T\n`\nend\n".into(),
        "begin 644 \n#0V%T\n`\nend\n".into(),
        "begin 644 a.txt\n#0V%T\nend\n".into(),
        "begin 644 a.txt\n#0V%T~~~\n`\nend\n".into(),
        "begin 644 a.txt\n#0V%T\n`\nending\n".into(),
        "begin-base64 644 a.txt\nnot base64!\n====\n".into(),
        "begin-base64 644 a.txt\nQ2F0\n".into(),
        "begin-base64 644 a.txt\n====\n".into(),
        "We begin 644 a.txt\n#0V%T\n`\nend\n".into(),
        quoted,
        indented,
        cut(0, lines.len() - 1),
        cut(1, lines.len()),
        cut(0, 2),
        // The last line first, and nothing where the line of none was.
        without(lines.len() - 2),
        [lines[0], lines[3], lines[1], "`", "end\n"].join("\n"),
    ];
    for text in texts {
        assert!(take_out(text.as_bytes()).is_none(), "{text}");
        let m = read(&message("", &text), None);
        assert_eq!(m.body.as_deref(), Some(&*text.replace('\n', "\r\n")));
        assert!(!m.has_attachments);
    }
    // A real block after a beginning that isn't one is found.
    let text = format!("begin 644 the work\n{block}");
    let (files, rest) = take_out(text.as_bytes()).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(rest, b"begin 644 the work\n");
}

/// The text left keeps its own charset, or the one chosen for it, its
/// format, and its transfer encoding; a text file attached is left alone.
#[test]
fn the_text_around_is_read_as_it_was() {
    let block = encoded("a.txt", b"Cat", '`');
    let mut raw = message(
        "Content-Type: text/plain;\r\n\tcharset=iso-8859-1\r\nContent-Transfer-Encoding: 8bit\r\n",
        &format!("caf@\n\n{block}"),
    );
    let at = raw.iter().rposition(|&b| b == b'@').unwrap();
    raw[at] = 0xE9;
    assert_eq!(read(&raw, None).body.as_deref(), Some("café\r\n\r\n"));
    let cyrillic = read(&raw, Some(encoding_rs::WINDOWS_1251));
    assert_eq!(cyrillic.body.as_deref(), Some("cafй\r\n\r\n"));

    let flowed = message(
        "Content-Type: text/plain; format=flowed\r\nContent-Transfer-Encoding: quoted-printable\r\n",
        &format!("one =\n\ntwo\n{}", block.replace('=', "=3D")),
    );
    let m = read(&flowed, None);
    assert_eq!(m.body.as_deref(), Some("one two\n"));
    assert_eq!(m.attachments().len(), 1);

    let attached = message(
        "Content-Type: text/plain; name=old.uue\r\nContent-Disposition: attachment\r\n",
        &block,
    );
    assert_eq!(read(&attached, None).attachments()[0].name, "old.uue");
}

/// In a message of several parts: text before and after, beside a file of
/// its own; found by a search of attachments, also in an attached email.
#[test]
fn text_parts_are_read_in_turn() {
    let block = encoded("..\\..\\run.bat", b"an ocelot", '`');
    let inner = format!(
        "From: a@example.org\nSubject: Inner\nContent-Type: multipart/mixed; boundary=b\n\n--b\n\nFirst\n\n{block}--b\nContent-Type: text/plain; name=own.txt\n\nown\n--b\nContent-Type: text/plain\n\n{block}Second\n--b--\n"
    );
    let m = read(inner.replace('\n', "\r\n").as_bytes(), None);
    assert_eq!(m.body.as_deref(), Some("First\r\n\r\n\n\nSecond"));
    let names: Vec<_> = m.attachments().iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["run.bat", "own.txt", "run.bat"]);

    let outer = format!(
        "Content-Type: multipart/mixed; boundary=o\n\n--o\nContent-Type: message/rfc822; name=a.eml\nContent-Disposition: attachment\n\n{inner}\n--o--\n"
    );
    let found = crate::manage::attachment_text::extract(outer.as_bytes(), None).text;
    assert!(found.contains("Second") && found.contains("run.bat"));
    assert!(!found.contains("begin 644"), "{found}");
}

/// Zeros written as spaces and lost at the ends of lines come back.
#[test]
fn lost_spaces_are_zeros() {
    let mut zeros = vec![0; 45 * 3 + 10];
    zeros[50] = 9;
    let stripped: String = encoded("z.bin", &zeros, ' ')
        .lines()
        .map(|l| format!("{}\n", l.trim_end()))
        .collect();
    let (files, _) = take_out(stripped.as_bytes()).unwrap();
    assert_eq!(&files[0].data[..], zeros);
}

/// Many beginnings, each looking like a block for a while, cost one pass.
#[test]
fn hostile_text_is_bounded() {
    let line = "M".to_owned() + &"`".repeat(60) + "\n";
    let endless = format!("begin 644 a\n{}", line.repeat(20)).repeat(5_000);
    assert!(take_out(endless.as_bytes()).is_none());
    let many = encoded("a", b"x", '`').repeat(MAX_FILES + 10);
    let (files, rest) = take_out(many.as_bytes()).unwrap();
    assert_eq!(files.len(), MAX_FILES);
    assert!(rest.starts_with(b"begin 644 a\n"));
}
