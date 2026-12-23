//! The validation data in a PDF (its Document Security Store, EN 319 142-1
//! §5.4.2), found as its cross-reference sections say (ISO 32000-1 §7.5)
//! and no other way. Nothing here says what the PDF shows.
//!
//! Where the sections aren't written as the format has them, other readers,
//! the one of Picacho's preview (hayro) among them, look for the objects
//! themselves and may find others. Such a file isn't read at all.
use super::pdf::{Entries, Reader, Value, What, entry, space};
use crate::manage::smime::budget::Budget;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

/// The most cross-reference sections a file may have (as hayro), and
/// entries in them together.
const MAX_SECTIONS: usize = 256;
const MAX_OBJECTS: usize = 1_000_000;
/// The most one stream may come to inflated.
const MAX_STREAM: usize = 64 << 20;
/// What keeping where one object is takes.
const PLACE: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Free,
    At(usize, u16),
    /// The nth object in an object stream.
    In(u32, usize),
}

struct Object {
    value: Value,
    /// The bytes of its stream, as they are in the file.
    data: Option<Range<usize>>,
    /// Where it ends, or the object stream it is in does.
    end: usize,
}

/// An object stream: what it holds, the number of each object in it and
/// where it begins, and where the stream ends in the file.
struct Held {
    data: Vec<u8>,
    index: Vec<(u32, usize)>,
    end: usize,
}

type Streams = HashMap<u32, Option<Rc<Held>>>;

pub(super) struct Pdf<'a> {
    file: &'a [u8],
    places: HashMap<u32, Place>,
    /// The newest section's.
    trailer: Entries,
    /// Those read, once each.
    streams: RefCell<Streams>,
    budget: &'a Budget,
}

impl<'a> Pdf<'a> {
    /// `None` where another reader might find other objects than its
    /// sections name.
    pub fn open(file: &'a [u8], budget: &'a Budget) -> Option<Self> {
        if !file.starts_with(b"%PDF-") {
            return None;
        }
        let mut out = Self {
            file,
            places: HashMap::new(),
            trailer: Entries::new(),
            streams: RefCell::default(),
            budget,
        };
        let mut next = Some(last_startxref(file, budget)?);
        let mut seen = HashSet::new();
        let mut left = MAX_OBJECTS;
        while let Some(at) = next {
            if !seen.insert(at) || seen.len() > MAX_SECTIONS {
                return None;
            }
            let trailer = out.section(at, &mut left)?;
            next = match entry(&trailer, "Prev").map(|v| &v.kind) {
                Some(What::Number(at)) => Some(*at),
                Some(_) => return None,
                None => None,
            };
            if seen.len() == 1 {
                out.trailer = trailer;
            }
        }
        Some(out)
    }

    /// What a newer section says of an object holds.
    fn put(&mut self, number: usize, place: Place) -> Option<()> {
        self.budget.step()?;
        self.budget.hold(PLACE)?;
        let number = u32::try_from(number).ok()?;
        self.places.entry(number).or_insert(place);
        Some(())
    }

    /// Reads the section at `at`, of `left` entries at most, and gives its
    /// trailer.
    fn section(&mut self, at: usize, left: &mut usize) -> Option<Entries> {
        let mut reader = Reader::strict(self.file, at, self.budget);
        reader.skip_white();
        if !reader.starts_with(b"xref") {
            return self.stream_section(at, left);
        }
        reader.word();
        loop {
            reader.skip_white();
            let word = reader.word();
            if word == b"trailer" {
                break;
            }
            let first = number(word)?;
            reader.skip_white();
            let count = number(reader.word())?;
            *left = left.checked_sub(count)?;
            reader.skip_white();
            for i in 0..count {
                let row = self.file.get(reader.at..reader.at + ROW)?;
                reader.at += ROW;
                self.put(first.checked_add(i)?, place(row)?)?;
            }
            reader.pay()?;
        }
        let What::Dictionary(trailer, _) = reader.value(0)?.kind else {
            return None;
        };
        // §7.5.8.4: what the table doesn't have is looked for in the stream,
        // before the sections before.
        match entry(&trailer, "XRefStm").map(|v| &v.kind) {
            None => {}
            Some(What::Number(beside)) => drop(self.stream_section(*beside, left)?),
            Some(_) => return None,
        }
        Some(trailer)
    }

    /// §7.5.8: a cross-reference stream.
    fn stream_section(&mut self, at: usize, left: &mut usize) -> Option<Entries> {
        let (_, object) = self.object_at(at)?;
        let data = self.data(&object)?;
        let What::Dictionary(entries, _) = object.value.kind else {
            return None;
        };
        if !named(&entries, "Type", b"XRef") {
            return None;
        }
        let numbers = |key: &str| match entry(&entries, key).map(|v| &v.kind) {
            Some(What::Array(values)) => values
                .iter()
                .map(|v| match v.kind {
                    What::Number(n) => Some(n),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>(),
            _ => None,
        };
        let widths = numbers("W")?;
        // The widths in use, and hayro reads.
        let &[kind @ 0..=1, second @ (1..=4 | 8), third @ (0..=4 | 8)] = widths.as_slice() else {
            return None;
        };
        let index = match entry(&entries, "Index") {
            Some(_) => numbers("Index")?,
            None => match entry(&entries, "Size")?.kind {
                What::Number(size) => vec![0, size],
                _ => return None,
            },
        };
        let mut rows = data.chunks_exact(kind + second + third);
        for pair in index.chunks(2) {
            let &[first, count] = pair else { return None };
            *left = left.checked_sub(count)?;
            for i in 0..count {
                let row = rows.next()?;
                let field = |from: usize, width: usize| {
                    row[from..from + width]
                        .iter()
                        .fold(0usize, |n, b| n << 8 | usize::from(*b))
                };
                let (a, b) = (field(kind, second), field(kind + second, third));
                let place = match if kind == 0 { 1 } else { field(0, kind) } {
                    0 => Place::Free,
                    1 => Place::At(a, u16::try_from(b).ok()?),
                    2 => Place::In(u32::try_from(a).ok()?, b),
                    _ => return None,
                };
                self.put(first.checked_add(i)?, place)?;
            }
        }
        Some(entries)
    }

    fn place(&self, number: u32) -> Place {
        self.places.get(&number).copied().unwrap_or(Place::Free)
    }

    /// The object at `at` in the file, and its number and generation.
    fn object_at(&self, at: usize) -> Option<((u32, u16), Object)> {
        let mut reader = Reader::strict(self.file, at, self.budget);
        reader.skip_space();
        let id = u32::try_from(number(reader.word())?).ok()?;
        let generation = u16::try_from(number(next(&mut reader))?).ok()?;
        if next(&mut reader) != b"obj" {
            return None;
        }
        let value = reader.value(0)?;
        reader.skip_space();
        let mut data = None;
        if reader.starts_with(b"stream") {
            let What::Dictionary(entries, _) = &value.kind else {
                return None;
            };
            // §7.3.8.1: a line's end, which isn't a carriage return alone.
            reader.at += match self.file.get(reader.at + b"stream".len()..)? {
                [b'\r', b'\n', ..] => 8,
                [b'\n', ..] => 7,
                _ => return None,
            };
            let length = match entry(entries, "Length")?.kind {
                What::Number(n) => n,
                What::Reference(n) => self.number_at(n)?,
                _ => return None,
            };
            let end = reader.at.checked_add(length)?;
            self.file.get(reader.at..end)?;
            data = Some(reader.at..end);
            reader.at = end;
            reader.skip_white();
            if next(&mut reader) != b"endstream" {
                return None;
            }
            reader.skip_space();
        }
        if reader.word() != b"endobj" {
            return None;
        }
        let end = reader.at;
        reader.pay()?;
        Some(((id, generation), Object { value, data, end }))
    }

    /// The number object `number` is: a stream's length, which has to be
    /// known without reading another stream, or that one's.
    fn number_at(&self, number: u32) -> Option<usize> {
        let Place::At(at, generation) = self.place(number) else {
            return None;
        };
        let mut reader = Reader::strict(self.file, at, self.budget);
        let id = [next(&mut reader), next(&mut reader)].map(self::number);
        if id != [Some(number as usize), Some(generation.into())] || next(&mut reader) != b"obj" {
            return None;
        }
        let length = self::number(next(&mut reader));
        length.filter(|_| next(&mut reader) == b"endobj")
    }

    /// Object `number`, wherever it is.
    fn object(&self, number: u32) -> Option<Object> {
        match self.place(number) {
            Place::Free => None,
            Place::At(at, generation) => {
                let (id, object) = self.object_at(at)?;
                (id == (number, generation)).then_some(object)
            }
            Place::In(stream, index) => {
                let held = self.streams.borrow().get(&stream).cloned();
                let held = held.unwrap_or_else(|| {
                    let read = self.object_stream(stream).map(Rc::new);
                    self.streams.borrow_mut().insert(stream, read.clone());
                    read
                })?;
                let &(id, at) = held.index.get(index)?;
                (id == number).then_some(())?;
                Some(Object {
                    value: Reader::strict(&held.data, at, self.budget).value(0)?,
                    data: None,
                    end: held.end,
                })
            }
        }
    }

    /// §7.5.7: object stream `number`.
    fn object_stream(&self, number: u32) -> Option<Held> {
        let Place::At(at, 0) = self.place(number) else {
            return None;
        };
        let (_, holder) = self.object_at(at)?;
        let What::Dictionary(entries, _) = &holder.value.kind else {
            return None;
        };
        let count = |key: &str| match entry(entries, key)?.kind {
            What::Number(n) => Some(n),
            _ => None,
        };
        let (n, first) = (count("N")?, count("First")?);
        let data = self.data(&holder)?;
        if !named(entries, "Type", b"ObjStm") || n > MAX_OBJECTS || first > data.len() {
            return None;
        }
        let mut reader = Reader::strict(&data[..first], 0, self.budget);
        let mut index = Vec::new();
        for _ in 0..n {
            reader.pay()?;
            self.budget.hold(PLACE)?;
            let (id, at) = (
                self::number(next(&mut reader))?,
                self::number(next(&mut reader))?,
            );
            index.push((u32::try_from(id).ok()?, first.checked_add(at)?));
        }
        Some(Held {
            data,
            index,
            end: holder.end,
        })
    }

    /// An object's stream, decoded: as it is, or by FlateDecode alone.
    fn data(&self, object: &Object) -> Option<Vec<u8>> {
        let What::Dictionary(entries, _) = &object.value.kind else {
            return None;
        };
        let raw = self.file.get(object.data.clone()?)?;
        let one = |key: &str| match entry(entries, key).map(|v| &v.kind) {
            None => Some(None),
            Some(What::Array(values)) => match values.as_slice() {
                [] => Some(None),
                [only] => Some(Some(only.clone())),
                _ => None,
            },
            Some(_) => Some(entry(entries, key).cloned()),
        };
        let filter = match one("Filter")?.map(|v| v.kind) {
            None => return self.budget.hold(raw.len()).map(|()| raw.to_vec()),
            Some(What::Name(name)) => name,
            Some(_) => return None,
        };
        if filter != b"FlateDecode" && filter != b"Fl" {
            return None;
        }
        use std::io::Read as _;
        let mut out = Vec::new();
        flate2::read::ZlibDecoder::new(raw)
            .take(self.budget.room().min(MAX_STREAM) as u64 + 1)
            .read_to_end(&mut out)
            .ok()?;
        if out.len() > MAX_STREAM {
            return None;
        }
        self.budget.hold(out.len())?;
        self.budget.read(out.len())?;
        let parameters = match one("DecodeParms")?.map(|v| v.kind) {
            Some(What::Dictionary(entries, _)) => entries,
            _ => return Some(out),
        };
        let parameter = |key: &str, default: usize| match entry(&parameters, key).map(|v| &v.kind) {
            None => Some(default),
            Some(What::Number(n)) => Some(*n),
            Some(_) => None,
        };
        match parameter("Predictor", 1)? {
            1 => Some(out),
            10..=15 if parameter("Colors", 1)? == 1 && parameter("BitsPerComponent", 8)? == 8 => {
                unfilter(&out, parameter("Columns", 1)?)
            }
            _ => None,
        }
    }

    /// What `value` is: itself, or the object it refers to.
    fn resolve(&self, value: &Value) -> Option<Value> {
        let mut value = value.clone();
        for _ in 0..8 {
            let What::Reference(number) = value.kind else {
                return Some(value);
            };
            value = self.object(number)?.value;
        }
        None
    }

    fn dictionary(&self, value: &Value) -> Option<Entries> {
        match self.resolve(value)?.kind {
            What::Dictionary(entries, _) => Some(entries),
            _ => None,
        }
    }

    fn array(&self, value: &Value) -> Option<Vec<Value>> {
        match self.resolve(value)?.kind {
            What::Array(values) => Some(values),
            _ => None,
        }
    }

    fn catalog(&self) -> Option<Entries> {
        self.dictionary(entry(&self.trailer, "Root")?)
    }
}

fn named(entries: &Entries, key: &str, name: &[u8]) -> bool {
    matches!(entry(entries, key).map(|v| &v.kind), Some(What::Name(n)) if n == name)
}

/// The length of a table's row (§7.5.4). Other readers skip a table with
/// rows of any other.
const ROW: usize = 20;

/// Where a table's row says an object is.
fn place(row: &[u8]) -> Option<Place> {
    let (offset, generation) = (number(&row[..10])?, number(&row[11..16])?);
    let spaced = row[10] == b' ' && row[16] == b' ' && row[18..].iter().all(|b| space(*b));
    match row[17] {
        _ if !spaced => None,
        b'n' => Some(Place::At(offset, u16::try_from(generation).ok()?)),
        b'f' => Some(Place::Free),
        _ => None,
    }
}

fn next<'a>(reader: &mut Reader<'a>) -> &'a [u8] {
    reader.skip_space();
    reader.word()
}

fn number(word: &[u8]) -> Option<usize> {
    word.iter()
        .all(u8::is_ascii_digit)
        .then(|| std::str::from_utf8(word).ok()?.parse().ok())?
}

/// §7.5.5: where the newest cross-reference section is, from the file's
/// last lines.
fn last_startxref(file: &[u8], budget: &Budget) -> Option<usize> {
    let from = file.len().saturating_sub(2048);
    let at = from + memchr::memmem::rfind(&file[from..], b"startxref")?;
    let mut reader = Reader::strict(file, at + b"startxref".len(), budget);
    let place = number(next(&mut reader)).filter(|n| *n > 0)?;
    // `%%EOF` is a comment to the reader.
    let rest = file.get(reader.at..)?;
    let trimmed: Vec<u8> = rest.iter().copied().filter(|b| !space(*b)).collect();
    (trimmed == b"%%EOF").then_some(place)
}

/// RFC 2083 §6: PNG's filters, a byte to a sample.
fn unfilter(data: &[u8], columns: usize) -> Option<Vec<u8>> {
    if columns == 0 || columns > 1 << 16 {
        return None;
    }
    let mut above = vec![0u8; columns];
    let mut out = Vec::with_capacity(data.len());
    for row in data.chunks(columns + 1) {
        let (&filter, bytes) = row.split_first()?;
        if bytes.len() != columns {
            return None;
        }
        let mut line = bytes.to_vec();
        for i in 0..columns {
            let left = if i > 0 { line[i - 1] } else { 0 };
            let corner = if i > 0 { above[i - 1] } else { 0 };
            let add = match filter {
                0 => 0,
                1 => left,
                2 => above[i],
                3 => ((u16::from(left) + u16::from(above[i])) / 2) as u8,
                4 => {
                    let (a, b, c) = (i16::from(left), i16::from(above[i]), i16::from(corner));
                    let p = a + b - c;
                    let (x, y, z) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
                    if x <= y && x <= z {
                        left
                    } else if y <= z {
                        above[i]
                    } else {
                        corner
                    }
                }
                _ => return None,
            };
            line[i] = line[i].wrapping_add(add);
        }
        out.extend_from_slice(&line);
        above = line;
    }
    Some(out)
}

/// The most items of validation data read from a file.
const MAX_ITEMS: usize = 512;

/// What a DSS has: lists, OCSP answers and certificates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Kept {
    Certificate,
    List,
    Answer,
}

impl Pdf<'_> {
    /// What the DSS has, and where the object with each ends.
    pub fn security_store(&self) -> Vec<(Kept, usize, Vec<u8>)> {
        let Some(store) = self
            .catalog()
            .and_then(|c| self.dictionary(entry(&c, "DSS")?))
        else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        let mut numbers: Vec<(Kept, u32)> = Vec::new();
        let mut take = |entries: &Entries, names: [&str; 3]| {
            for (key, kind) in names
                .into_iter()
                .zip([Kept::Certificate, Kept::List, Kept::Answer])
            {
                let values = entry(entries, key).and_then(|v| self.array(v));
                for value in self.budget.each(values.unwrap_or_default()) {
                    if let What::Reference(number) = value.kind
                        && numbers.len() < MAX_ITEMS
                        && seen.insert((kind, number))
                    {
                        numbers.push((kind, number));
                    }
                }
            }
        };
        take(&store, ["Certs", "CRLs", "OCSPs"]);
        // A signature's own (VRI), which should be among those.
        let each = entry(&store, "VRI").and_then(|v| self.dictionary(v));
        for (_, value) in each.iter().flatten().take(MAX_ITEMS) {
            if let Some(related) = self.dictionary(value) {
                take(&related, ["Cert", "CRL", "OCSP"]);
            }
        }
        numbers
            .into_iter()
            .filter_map(|(kind, number)| {
                let object = self.object(number)?;
                Some((kind, object.end, self.data(&object)?))
            })
            .collect()
    }
}
