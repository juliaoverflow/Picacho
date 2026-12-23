//! Files taken out of messages made at random, one after another and from
//! listings long out of date: whatever wasn't chosen is still there, byte
//! for byte, and a removal refused changes nothing.
use super::super::detach_tests::Pop;
use super::*;
use crate::sync::mime::mac::tests::{apple_header, hqx_file};
use crate::sync::mime::tnef::tests::{Tnef, text_property};
use base64::Engine as _;

/// xorshift64*: the same messages each time.
struct Random(u64);
impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % n
    }
    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }
}

fn base64(bytes: &[u8]) -> String {
    let text = base64::engine::general_purpose::STANDARD.encode(bytes);
    let lines: Vec<&str> = text
        .as_bytes()
        .chunks(76)
        .map(|l| std::str::from_utf8(l).unwrap())
        .collect();
    lines.join("\r\n")
}

fn uuencoded(name: &str, bytes: &[u8]) -> String {
    let digit = |n: u8| if n == 0 { '`' } else { (n + 32) as char };
    let mut out = format!("begin 644 {name}\r\n");
    for line in bytes.chunks(45) {
        out.push(digit(line.len() as u8));
        for three in line.chunks(3) {
            let at = |i: usize| three.get(i).copied().unwrap_or(0);
            let (a, b, c) = (at(0), at(1), at(2));
            for n in [
                a >> 2,
                (a & 3) << 4 | b >> 4,
                (b & 15) << 2 | c >> 6,
                c & 63,
            ] {
                out.push(digit(n));
            }
        }
        out.push_str("\r\n");
    }
    out + "`\r\nend\r\n"
}

/// A message being made: what it says, and what its files hold.
struct Made {
    random: Random,
    words: Vec<String>,
    files: Vec<Vec<u8>>,
}
impl Made {
    fn word(&mut self) -> String {
        let word = format!("word{}x", self.words.len());
        self.words.push(word.clone());
        word
    }
    /// Some the same as another, some of one line ending or the other.
    fn bytes(&mut self) -> Vec<u8> {
        let bytes = match self.random.below(6) {
            0 if !self.files.is_empty() => {
                let i = self.random.below(self.files.len());
                self.files[i].clone()
            }
            1 => b"one\ntwo\n\nthree".to_vec(),
            2 => b"one\r\ntwo\r\n\r\nthree".to_vec(),
            _ => {
                let len = 1 + self.random.below(200);
                (0..len).map(|_| self.random.below(256) as u8).collect()
            }
        };
        self.files.push(bytes.clone());
        bytes
    }
    fn name(&mut self) -> &'static str {
        self.random
            .one(&["a.txt", "a.txt", "b.pdf", "c d.bin", "résumé.doc"])
    }
    /// A text with files uuencoded in it.
    fn text(&mut self) -> String {
        let mut out = format!("{}\r\n", self.word());
        for _ in 0..1 + self.random.below(3) {
            let (name, bytes) = (self.random.one(&["a.txt", "b.pdf"]), self.bytes());
            let word = self.word();
            let blank = self.random.one(&["", "\r\n"]);
            out += &format!("{blank}{}{blank}{word}\r\n", uuencoded(name, &bytes));
        }
        out
    }
    fn part(&mut self) -> Vec<u8> {
        let part = match self.random.below(12) {
            0 | 1 => format!("Content-Type: text/plain\r\n\r\n{}", self.word()),
            2 => {
                let (name, bytes) = (self.name(), base64(&self.bytes()));
                format!(
                    "Content-Type: application/octet-stream; name=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{bytes}"
                )
            }
            3 => {
                let bytes = base64(&self.bytes());
                format!(
                    "Content-Type: application/pdf\r\nContent-Disposition: attachment\r\nContent-Transfer-Encoding: base64\r\n\r\n{bytes}"
                )
            }
            4 => {
                let (name, bytes) = (self.name(), self.bytes());
                let mut out = format!(
                    "Content-Type: application/octet-stream; name=\"{name}\"\r\nContent-Transfer-Encoding: binary\r\n\r\n"
                )
                .into_bytes();
                out.extend(bytes);
                return out;
            }
            5 => format!("Content-Type: text/plain\r\n\r\n{}", self.text()),
            6 => {
                let bytes = self.bytes();
                format!(
                    "Content-Type: application/octet-stream; name=b.pdf\r\nContent-Transfer-Encoding: x-uuencode\r\n\r\n{}",
                    uuencoded("b.pdf", &bytes)
                )
            }
            7 => format!(
                "Content-Type: text/plain\r\nContent-Transfer-Encoding: x-uuencode\r\n\r\n{}",
                uuencoded("message.txt", self.text().as_bytes())
            ),
            8 | 9 => {
                let mut stream = Tnef::new(1252);
                if self.random.below(3) > 0 {
                    stream = stream.message(&[text_property(0x1000, &self.word())]);
                }
                for _ in 0..1 + self.random.below(4) {
                    let name = self.random.one(&["a.txt", "a.txt", "b.pdf", ""]);
                    stream = stream.plain_file(name.as_bytes(), &self.bytes());
                }
                let mut stream = stream.build();
                if self.random.below(3) == 0 {
                    // Something after the files that can't be read.
                    stream.extend([2, 1, 2, 3, 4, 5]);
                }
                format!(
                    "Content-Type: application/ms-tnef; name=winmail.dat\r\nContent-Transfer-Encoding: base64\r\n\r\n{}",
                    base64(&stream)
                )
            }
            10 => {
                let (name, bytes) = (self.random.one(&["a.txt", "b.pdf"]), self.bytes());
                if self.random.below(2) == 0 {
                    let hqx = hqx_file(name.as_bytes(), b"TEXT", &bytes);
                    format!(
                        "Content-Type: application/mac-binhex40; name=\"{name}.hqx\"\r\n\r\n{}",
                        String::from_utf8(hqx).unwrap()
                    )
                } else {
                    let header = apple_header(&[(3, name.as_bytes()), (2, b"resources")]);
                    format!(
                        "Content-Type: multipart/appledouble; boundary=mac\r\n\r\n--mac\r\nContent-Type: application/applefile\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--mac\r\nContent-Type: application/octet-stream; name=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--mac--",
                        base64(&header),
                        base64(&bytes)
                    )
                }
            }
            _ => {
                let bytes = self.bytes();
                let block = uuencoded("b.pdf", &bytes);
                let word = self.word();
                format!(
                    "Content-Type: multipart/alternative; boundary=alt\r\n\r\n--alt\r\nContent-Type: text/plain\r\n\r\n{word}\r\n{block}\r\n--alt\r\nContent-Type: text/html\r\n\r\n<p>{word}</p><pre>{}</pre>\r\n--alt--",
                    block
                        .replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;")
                )
            }
        };
        part.into_bytes()
    }
    fn message(&mut self) -> Vec<u8> {
        let mut out = b"From: ana@example.org\r\nSubject: Files\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n".to_vec();
        for _ in 0..2 + self.random.below(6) {
            out.extend(b"--b\r\n");
            out.extend(self.part());
            out.extend(b"\r\n");
        }
        out.extend(b"--b--\r\n");
        out
    }
}

/// A message listed by its parts at first (names and sizes as the server
/// gave them), then downloaded: a file is found by a name only it has.
#[test]
fn a_listing_by_parts_is_found_by_names_of_one() -> Result<()> {
    let pop = Pop::new();
    let part = |name: &str, text: &str| {
        format!("--b\r\nContent-Type: text/csv; name={name}\r\n\r\n{text}\r\n")
    };
    let raw = format!(
        "Subject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n{}{}{}--b--\r\n",
        part("one.csv", "1"),
        part("two.csv", "22"),
        part("two.csv", "33")
    );
    let now = pop.put("pop:pop:1", raw.as_bytes());
    let listed: Vec<Attachment> = now
        .attachments()
        .iter()
        .enumerate()
        .map(|(i, x)| Attachment {
            part: 10_000 + i,
            size: x.size + 2,
            section: format!("{}", i + 1),
            ..x.clone()
        })
        .collect();
    let find = |listed: &[Attachment], picked: &[Attachment]| {
        find("k", &now, raw.as_bytes(), listed, picked)
    };
    let found = find(&listed, &listed[..1])?;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].attachment.part, now.attachments()[0].part);
    assert!(find(&listed, &listed[1..2]).is_err());
    assert_eq!(find(&listed, &listed)?.len(), 3);
    assert_eq!(find(&[], &[])?.len(), 3);
    // Not of this message's listing, or of none it had.
    assert!(find(now.attachments(), &listed[..1]).is_err());
    let other = Attachment {
        name: "other.csv".into(),
        ..now.attachments()[0].clone()
    };
    assert!(find(std::slice::from_ref(&other), std::slice::from_ref(&other)).is_err());
    Ok(())
}

/// Files detached into a folder get names of their own there.
#[test]
fn detached_files_get_names_of_their_own_in_the_folder() -> Result<()> {
    let pop = Pop::new();
    std::fs::write(pop.dir.join("a.pdf"), b"there already")?;
    let to = DetachTo::Folder(pop.dir.clone());
    let names = paths(&to, ["a.pdf", "../a.pdf", "a.pdf"].into_iter())?;
    assert!(names.iter().all(|p| p.parent() == Some(pop.dir.as_path())));
    let unique: std::collections::HashSet<_> = names.iter().collect();
    assert_eq!(unique.len(), 3);
    assert!(!names.contains(&pop.dir.join("a.pdf")));
    Ok(())
}

/// A saved file is read back before what it was saved from goes.
#[test]
fn a_saved_copy_is_checked() -> Result<()> {
    let pop = Pop::new();
    let path = pop.dir.join("saved");
    std::fs::write(&path, b"first")?;
    let holds = crate::sync::mime::removal::hash(b"first");
    on_disk(&path, &holds)?;
    std::fs::write(&path, b"firs")?;
    assert!(on_disk(&path, &holds).is_err());
    Ok(())
}

/// A listing, with what each file held.
type Listing = (Mail, Vec<(Attachment, Vec<u8>)>);

fn listing(pop: &Pop, m: Mail) -> Listing {
    let files = pop.files(&m).into_iter().map(|(_, bytes)| bytes);
    let files = m.attachments().iter().cloned().zip(files).collect();
    (m, files)
}

/// winmail.dat is listed for what else is in it, which changes as its
/// files go.
fn whole(files: &[(Attachment, Vec<u8>)]) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = files
        .iter()
        .filter(|(x, _)| x.name != "winmail.dat")
        .map(|(_, bytes)| bytes.clone())
        .collect();
    out.sort();
    out
}

/// Whether `word` is in the message as it's written, shown, or in a
/// winmail.dat that's listed.
fn says(raw: &[u8], (m, files): &Listing, word: &str) -> bool {
    let wide: Vec<u8> = word.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let has = |bytes: &[u8], word: &[u8]| memchr::memmem::find(bytes, word).is_some();
    has(raw, word.as_bytes())
        || m.body.as_deref().is_some_and(|b| b.contains(word))
        || m.html.as_deref().is_some_and(|h| h.contains(word))
        || files
            .iter()
            .any(|(x, bytes)| x.name == "winmail.dat" && has(bytes, &wide))
}

#[test]
fn whatever_isnt_chosen_is_kept() -> Result<()> {
    let pop = Pop::new();
    let out = pop.dir.join("out");
    let (mut done, mut refused, mut late) = (0, 0, 0);
    let messages = std::env::var("PICACHO_REMOVALS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(120);
    for seed in 1..=messages {
        let mut made = Made {
            random: Random(seed * 0x9E37_79B9),
            words: Vec::new(),
            files: Vec::new(),
        };
        let raw = made.message();
        let id = format!("pop:pop:{seed}");
        pop.put(&id, &raw);
        let first = listing(&pop, pop.listed(&id));
        let mut wanted = made.files.clone();
        wanted.sort();
        let said =
            |what: &str| format!("message {seed}, {what}:\n{}", String::from_utf8_lossy(&raw));
        assert_eq!(whole(&first.1), wanted, "{}", said("as it came"));
        for word in &made.words {
            assert!(says(&raw, &first, word), "{}", said(word));
        }
        let mut listings = vec![first];
        for step in 0..8 {
            let now = listings.last().unwrap();
            if now.1.is_empty() {
                break;
            }
            let from = if made.random.below(2) == 0 {
                listings.len() - 1
            } else {
                made.random.below(listings.len())
            };
            let (m, files) = &listings[from];
            let mut chosen: Vec<usize> = (0..1 + made.random.below(2))
                .map(|_| made.random.below(files.len()))
                .collect();
            chosen.sort_unstable();
            chosen.dedup();
            let picked: Vec<Attachment> = chosen.iter().map(|&i| files[i].0.clone()).collect();
            let what = format!("step {step}, {picked:?} of listing {from}");
            let before = pop.raw(&id);
            let detach = made.random.below(2) == 0;
            let result = if detach {
                let to = DetachTo::Folder(out.clone());
                pop.b.detach_attachments(&pop.a, m, &picked, &to)
            } else {
                pop.b.delete_attachments(&pop.a, m, &picked)
            };
            let after = pop.raw(&id);
            let next = listing(&pop, pop.listed(&id));
            match result {
                Ok(result) => {
                    done += 1;
                    late += usize::from(from + 1 < listings.len());
                    let mut left = whole(&now.1);
                    for &i in &chosen {
                        let (x, bytes) = &files[i];
                        if x.name != "winmail.dat" {
                            let at = left.iter().position(|b| b == bytes);
                            left.remove(at.unwrap_or_else(|| panic!("{}", said(&what))));
                        }
                    }
                    assert_eq!(whole(&next.1), left, "{}", said(&what));
                    if detach {
                        for (path, &i) in result.saved.iter().zip(&chosen) {
                            let bytes = std::fs::read(path)?;
                            std::fs::remove_file(path)?;
                            assert!(
                                bytes == files[i].1 || files[i].0.name == "winmail.dat",
                                "{}",
                                said(&what)
                            );
                        }
                    }
                }
                Err(e) => {
                    refused += 1;
                    assert_eq!(before, after, "{}", said(&what));
                    let e = format!("{e:#}");
                    let current = from + 1 == listings.len();
                    // Refused only where it can't be told, or is gone:
                    // winmail.dat with files in it, one of several the
                    // same, one without a name of its own.
                    let clear = |&i: &usize| {
                        let (x, bytes) = &files[i];
                        let count = |of: &[(Attachment, Vec<u8>)]| {
                            of.iter()
                                .filter(|(y, b)| y.name == x.name && b == bytes)
                                .count()
                        };
                        x.name != "winmail.dat"
                            && (current
                                || !x.name.starts_with("attachment")
                                    && count(files) == count(&now.1))
                    };
                    assert!(!chosen.iter().all(clear), "{e}: {}", said(&what));
                    for file in std::fs::read_dir(&out)? {
                        std::fs::remove_file(file?.path())?;
                    }
                }
            }
            for word in &made.words {
                assert!(says(&after, &next, word), "{word} {}", said(&what));
            }
            if after != before {
                listings.push(next);
            }
        }
    }
    println!("{done} removed, {late} from an older listing; {refused} refused");
    assert!(done > 2 * messages as usize && late > messages as usize / 10);
    Ok(())
}
