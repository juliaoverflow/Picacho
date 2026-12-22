use super::*;

/// The entity gives back every file as it was, whatever it ends or starts
/// with, and only names a number for what's there.
#[test]
fn files_come_back_byte_for_byte() {
    let contents: [&[u8]; 8] = [
        b"",
        b"\r\n",
        b"\n",
        b"a\r",
        b"\r\n\r\nb\r\n\r\n",
        b"--x\r\nContent-Type: text/plain\r\n\r\ny\r\n--x--\r\n",
        b"=3D",
        &[0, 255, 13, 10],
    ];
    let packed = Packed {
        files: contents
            .iter()
            .map(|c| PackedFile {
                name: "n.bin".into(),
                mime: String::new(),
                content_id: String::new(),
                data: Cow::Borrowed(*c),
            })
            .collect(),
        ..Packed::default()
    };
    let opened = write(&packed);
    let entity = mailparse::parse_mail(&opened.entity).unwrap();
    assert_eq!(entity.subparts.len(), contents.len());
    for (part, expected) in entity.subparts.iter().zip(contents) {
        assert_eq!(part.get_body_raw().unwrap(), expected);
    }
}
