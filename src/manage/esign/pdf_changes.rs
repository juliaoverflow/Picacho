//! What was added to a PDF after a signature, and whether its signer had
//! ruled that out (ISO 32000-1 §12.8.2.2 DocMDP, §12.8.2.4 FieldMDP).
//!
//! A PDF is added to at its end, with cross-reference sections of its own.
//! The file as signed and the file as it is are both read by their sections
//! and compared. Two things leave the document as it was, and each object
//! new or different must be part of one of them:
//!
//! - another signature, which matches, in a new field that shows nothing;
//! - validation data (PAdES' DSS) and timestamps of the document.
//!
//! None may be an object the document as signed refers to, there or not:
//! that would show where it does. Everything else, and whatever can't be
//! read by the letter, is a change. Naming some of those (a form filled in,
//! comments) says more about a change, never less.
use super::pdf::{Entries, Kind, PdfSignature, Reader, Value, What, entry};
use super::pdf_file::{Object, Pdf, Place, named};
use crate::manage::smime::budget::Budget;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// The most objects compared.
const MAX_CHANGED: usize = 100_000;

/// What came after a signature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Later {
    /// Another signature, in a field that shows nothing.
    pub signatures: bool,
    /// A timestamp of the document, or validation data (PAdES).
    pub validation: bool,
    /// Anything else: the document may show something other than was signed.
    pub changed: bool,
    /// Some of it is form fields' values.
    pub filled: bool,
    /// Some of it is comments.
    pub comments: bool,
    /// The signer had said not to allow it.
    pub forbidden: bool,
}

impl Later {
    /// Whether the document is known to be as it was signed.
    pub fn harmless(self) -> bool {
        (self.signatures || self.validation) && !self.changed && !self.forbidden
    }
}

/// What came after `signature`, whose bytes end at `end`. `sound` says
/// which of the file's `signatures` match what they are of: one that
/// doesn't may be anything.
pub(super) fn later(
    file: &[u8],
    signature: &PdfSignature,
    end: usize,
    signatures: &[PdfSignature],
    sound: &[bool],
    budget: &Budget,
) -> Later {
    let changed = Later {
        changed: true,
        ..Later::default()
    };
    let (Some(old), Some(new)) = (Pdf::open(&file[..end], budget), Pdf::open(file, budget)) else {
        return changed;
    };
    let mut changes = Changes {
        old,
        new,
        budget,
        touched: BTreeSet::new(),
        used: HashSet::new(),
        explained: HashSet::new(),
        later: Later::default(),
        signatures,
        sound,
    };
    let known = changes.look(end).is_some()
        && changes
            .touched
            .iter()
            .all(|n| changes.explained.contains(n));
    let mut later = changes.later;
    let filled = if known {
        Vec::new()
    } else {
        // What was made out before something wasn't isn't said.
        later = changed;
        later.comments = changes.comments().unwrap_or_default();
        changes.filled().unwrap_or_default()
    };
    later.filled = !filled.is_empty();
    later.forbidden = Rules::of(&changes.old, signature, budget).forbid(later, &filled, budget);
    later
}

/// Markup annotations (§12.5.6.2): comments, which say something of the
/// page beside it.
const COMMENTS: [&[u8]; 15] = [
    b"Text",
    b"FreeText",
    b"Line",
    b"Square",
    b"Circle",
    b"Polygon",
    b"PolyLine",
    b"Highlight",
    b"Underline",
    b"Squiggly",
    b"StrikeOut",
    b"Stamp",
    b"Caret",
    b"Ink",
    b"FileAttachment",
];

/// Trailer keys that say where things are, not what they are (§7.5.5,
/// §7.5.8.2). `ID` changes each time a file is saved.
const PLACES: [&str; 11] = [
    "Size",
    "Prev",
    "ID",
    "Type",
    "Index",
    "W",
    "Length",
    "Filter",
    "DecodeParms",
    "XRefStm",
    "DL",
];

struct Changes<'a> {
    old: Pdf<'a>,
    new: Pdf<'a>,
    budget: &'a Budget,
    /// Objects new or different since.
    touched: BTreeSet<u32>,
    /// What the document as signed refers to, its validation data aside.
    used: HashSet<u32>,
    /// Those of `touched` that change nothing.
    explained: HashSet<u32>,
    later: Later,
    signatures: &'a [PdfSignature],
    sound: &'a [bool],
}

impl<'a> Changes<'a> {
    /// Looks through what was added, up to the first thing that isn't one
    /// of the two that may be.
    fn look(&mut self, end: usize) -> Option<()> {
        let signed = self.old.sections.first()?.at;
        let since = self.new.sections.iter().position(|s| s.at == signed)?;
        let newer = &self.new.sections[..since];
        // A section with a stream beside its table (§7.5.8.4) isn't the same
        // to every reader.
        if newer
            .iter()
            .any(|s| s.at < end || entry(&s.trailer, "XRefStm").is_some())
        {
            return None;
        }
        self.account(end, since)?;
        self.compare(since)?;
        self.used = self.used()?;
        if !alike(self.old.trailer(), self.new.trailer(), &PLACES) {
            return None;
        }
        self.carriers(since)?;
        let root = reference(entry(self.new.trailer(), "Root")?)?;
        let (old, new) = (self.old.catalog()?, self.new.catalog()?);
        if !alike(&old, &new, &["DSS", "AcroForm", "Extensions"]) {
            return None;
        }
        self.explained.insert(root);
        self.extensions(&old, &new)?;
        self.validation(&old, &new)?;
        self.form(&old, &new, end)
    }

    /// That every byte after `end` is of an object or a section that the
    /// newer sections name, where they say it is: a reader that looks for
    /// objects itself finds no others.
    fn account(&self, end: usize, since: usize) -> Option<()> {
        let newer = &self.new.sections[..since];
        let mut listed = HashSet::new();
        for (number, place) in newer.iter().flat_map(|s| &s.places) {
            self.budget.step()?;
            if let Place::At(at, _) = place {
                listed.insert((*number, self.start(*at)));
            }
        }
        let sections: HashMap<usize, usize> =
            newer.iter().map(|s| (self.start(s.at), s.end)).collect();
        let file = self.new.file;
        let mut at = end;
        loop {
            let mut reader = Reader::strict(file, at, self.budget);
            reader.skip_white();
            reader.pay()?;
            at = reader.at;
            let rest = &file[at..];
            if rest.is_empty() {
                break;
            }
            if let Some(end) = sections.get(&at) {
                // One that is a stream may be listed as an object too.
                if !rest.starts_with(b"xref") {
                    let ((number, _), _) = self.new.object_at(at)?;
                    listed.remove(&(number, at));
                }
                at = *end;
            } else if rest.starts_with(b"%") {
                let line = rest.iter().position(|b| matches!(b, b'\r' | b'\n'));
                let line = line.unwrap_or(rest.len());
                self.budget.read(line)?;
                // Nothing a reader that looks for objects itself could take
                // for one, or for a trailer.
                if memchr::memmem::find(&rest[..line], b"obj").is_some()
                    || rest[..line].contains(&b'<')
                {
                    return None;
                }
                at += line;
            } else if rest.starts_with(b"startxref") {
                reader.word();
                reader.skip_white();
                let place = reader.word();
                if place.is_empty() || !place.iter().all(u8::is_ascii_digit) {
                    return None;
                }
                at = reader.at;
            } else {
                let ((number, _), object) = self.new.object_at(at)?;
                if !listed.remove(&(number, at)) {
                    return None;
                }
                at = object.end;
            }
        }
        listed.is_empty().then_some(())
    }

    fn start(&self, at: usize) -> usize {
        let mut reader = Reader::strict(self.new.file, at, self.budget);
        reader.skip_white();
        // Seen in the loops that ask.
        let _ = reader.pay();
        reader.at
    }

    /// Which objects are new or different. `None` for one taken away, or
    /// that can't be read.
    fn compare(&mut self, since: usize) -> Option<()> {
        let mut numbers = BTreeSet::new();
        for (number, _) in self.new.sections[..since].iter().flat_map(|s| &s.places) {
            self.budget.step()?;
            // The head of the list of free ones, which is no object.
            if *number != 0 {
                numbers.insert(*number);
            } else if self.new.place(0) != Place::Free {
                return None;
            }
        }
        if numbers.len() > MAX_CHANGED {
            return None;
        }
        for number in numbers {
            let new = self.new.object(number)?;
            let generation = |place| match place {
                Place::At(_, generation) => generation,
                _ => 0,
            };
            if self.old.place(number) != Place::Free {
                let old = self.old.object(number)?;
                // References are to one generation of an object.
                if generation(self.old.place(number)) == generation(self.new.place(number))
                    && self.same(&old, &new)?
                {
                    continue;
                }
            }
            self.touched.insert(number);
        }
        Some(())
    }

    fn same(&self, old: &Object, new: &Object) -> Option<bool> {
        let bytes = |pdf: &Pdf<'a>, o: &Object| o.data.clone().map(|range| &pdf.file[range]);
        let (was, is) = (bytes(&self.old, old), bytes(&self.new, new));
        self.budget.read(was.map_or(0, <[u8]>::len))?;
        Some(old.value == new.value && was == is)
    }

    /// Everything the document as signed refers to, objects that aren't
    /// there among them; its validation data only where it is something
    /// else too.
    fn used(&self) -> Option<HashSet<u32>> {
        let root = reference(entry(self.old.trailer(), "Root")?)?;
        let mut out = HashSet::new();
        let mut waiting = Vec::new();
        for (key, value) in self.old.trailer() {
            if !PLACES.iter().any(|p| p.as_bytes() == key.as_slice()) {
                references(value, &mut |n| waiting.push(n));
            }
        }
        while let Some(number) = waiting.pop() {
            self.budget.step()?;
            if !out.insert(number) || self.old.place(number) == Place::Free {
                continue;
            }
            let mut value = self.old.object(number)?.value;
            if number == root
                && let What::Dictionary(entries, _) = &mut value.kind
            {
                entries.retain(|(key, _)| key != b"DSS");
            }
            references(&value, &mut |n| {
                if !out.contains(&n) {
                    waiting.push(n);
                }
            });
        }
        Some(out)
    }

    /// Takes object `number` as part of what changes nothing, where it was
    /// touched and nothing in the document as signed leads to it.
    fn claim(&mut self, number: u32) -> Option<()> {
        if self.touched.contains(&number) {
            if self.used.contains(&number) {
                return None;
            }
            self.explained.insert(number);
        }
        Some(())
    }

    /// What `value` is, the object it refers to claimed.
    fn claimed(&mut self, value: &Value) -> Option<Value> {
        match reference(value) {
            Some(number) => {
                self.claim(number)?;
                Some(self.new.object(number)?.value)
            }
            None => Some(value.clone()),
        }
    }

    /// The streams that hold the newer sections and the objects they list:
    /// what is in them is looked at itself.
    fn carriers(&mut self, since: usize) -> Option<()> {
        let newer = &self.new.sections[..since];
        let mut carriers = HashSet::new();
        let mut listed = HashSet::new();
        for (number, place) in newer.iter().flat_map(|s| &s.places) {
            self.budget.step()?;
            if let Place::In(stream, _) = place {
                carriers.insert(*stream);
                listed.insert((*stream, *number));
            }
        }
        let ats: HashSet<usize> = newer.iter().map(|s| self.start(s.at)).collect();
        for number in self.touched.clone() {
            if carriers.contains(&number) {
                // One no section lists is there for a reader that looks
                // for objects itself.
                let held = self.new.numbers_in(number)?;
                if held.iter().any(|n| !listed.contains(&(number, *n))) {
                    return None;
                }
                self.claim(number)?;
            } else if let Place::At(at, _) = self.new.place(number)
                && ats.contains(&self.start(at))
            {
                self.claim(number)?;
            }
        }
        Some(())
    }

    /// The versions of PDF's extensions a file says it uses (ISO 32000-1
    /// §7.12), as PAdES has it do: names and numbers.
    fn extensions(&mut self, old: &Entries, new: &Entries) -> Option<()> {
        let (old, new) = (entry(old, "Extensions"), entry(new, "Extensions"));
        if old == new && new.is_none_or(|v| reference(v).is_none()) {
            return Some(());
        }
        let What::Dictionary(each, _) = self.claimed(new?)?.kind else {
            return None;
        };
        for (_, value) in &each {
            let What::Dictionary(version, _) = self.claimed(value)?.kind else {
                return None;
            };
            let plain = |v: &Value| matches!(v.kind, What::Name(_) | What::Number(_));
            if !version.iter().all(|(_, v)| plain(v)) {
                return None;
            }
        }
        Some(())
    }

    /// EN 319 142-1 §5.4.2: the DSS and its streams.
    fn validation(&mut self, old: &Entries, new: &Entries) -> Option<()> {
        let before = self.explained.len();
        let (old, new) = (entry(old, "DSS"), entry(new, "DSS"));
        let Some(value) = new else {
            return old.is_none().then_some(());
        };
        let What::Dictionary(store, _) = self.claimed(value)?.kind else {
            return None;
        };
        self.streams(&store, ["Certs", "CRLs", "OCSPs"])?;
        if let Some(each) = entry(&store, "VRI") {
            let What::Dictionary(each, _) = self.claimed(each)?.kind else {
                return None;
            };
            for (_, value) in &each {
                self.budget.step()?;
                let What::Dictionary(related, _) = self.claimed(value)?.kind else {
                    return None;
                };
                self.streams(&related, ["Cert", "CRL", "OCSP"])?;
                if let Some(stamp) = entry(&related, "TS") {
                    self.stream(stamp)?;
                }
            }
        }
        self.later.validation |= old != new || self.explained.len() > before;
        Some(())
    }

    fn streams(&mut self, entries: &Entries, names: [&str; 3]) -> Option<()> {
        for name in names {
            let Some(list) = entry(entries, name) else {
                continue;
            };
            let What::Array(list) = self.claimed(list)?.kind else {
                return None;
            };
            for value in &list {
                self.stream(value)?;
            }
        }
        Some(())
    }

    fn stream(&mut self, value: &Value) -> Option<()> {
        self.budget.step()?;
        let number = reference(value)?;
        if self.touched.contains(&number) {
            let object = self.new.object(number)?;
            object.data?;
            self.claim(number)?;
            // Its length may be an object of its own.
            if let What::Dictionary(entries, _) = &object.value.kind
                && let Some(length) = entry(entries, "Length").and_then(reference)
            {
                self.claim(length)?;
            }
        }
        Some(())
    }

    /// Something that was there, and may have more in it: the same object,
    /// or written where it was. Gives what it was and what it is.
    fn grown(&mut self, old: &Value, new: &Value) -> Option<(Value, Value)> {
        match (reference(old), reference(new)) {
            (Some(was), Some(is)) if was == is => {
                self.explained.insert(is);
                Some((self.old.object(was)?.value, self.new.object(is)?.value))
            }
            (None, None) => Some((old.clone(), new.clone())),
            _ => None,
        }
    }

    /// The objects a list has more at its end than it had.
    fn more(&mut self, old: &Value, new: &Value) -> Option<Vec<u32>> {
        let (old, new) = self.grown(old, new)?;
        let (What::Array(were), What::Array(are)) = (&old.kind, &new.kind) else {
            return None;
        };
        let (first, more) = are.split_at_checked(were.len())?;
        (first == were.as_slice()).then_some(())?;
        more.iter().map(reference).collect()
    }

    /// The form (§12.7.2): fields added at its end for signatures that
    /// match and that show nothing.
    fn form(&mut self, old: &Entries, new: &Entries, end: usize) -> Option<()> {
        let (Some(old), Some(new)) = (entry(old, "AcroForm"), entry(new, "AcroForm")) else {
            let neither = entry(old, "AcroForm").is_none() && entry(new, "AcroForm").is_none();
            return neither.then_some(());
        };
        let (old, new) = self.grown(old, new)?;
        let (What::Dictionary(old, _), What::Dictionary(new, _)) = (&old.kind, &new.kind) else {
            return None;
        };
        if !alike(old, new, &["Fields", "SigFlags"])
            || entry(new, "SigFlags").is_some_and(|v| !matches!(v.kind, What::Number(_)))
        {
            return None;
        }
        let fields = match (entry(old, "Fields"), entry(new, "Fields")) {
            (Some(old), Some(new)) => self.more(old, new)?,
            (None, None) => Vec::new(),
            _ => return None,
        };
        let mut pages = BTreeSet::new();
        for number in &fields {
            pages.extend(self.signature_field(*number, end)?);
        }
        for page in pages {
            self.page(page, &fields)?;
        }
        Some(())
    }

    /// That object `number` is a new field with a signature that matches
    /// and shows nothing: it has no size and no look, and does nothing.
    /// Gives the page it says it is on.
    fn signature_field(&mut self, number: u32, end: usize) -> Option<Option<u32>> {
        self.budget.step()?;
        if !self.touched.contains(&number) || self.old.place(number) != Place::Free {
            return None;
        }
        self.claim(number)?;
        let What::Dictionary(field, _) = self.new.object(number)?.value.kind else {
            return None;
        };
        for (key, value) in &field {
            let fits = match key.as_slice() {
                b"Type" => matches!(&value.kind, What::Name(n) if n == b"Annot"),
                b"Subtype" => matches!(&value.kind, What::Name(n) if n == b"Widget"),
                b"FT" => matches!(&value.kind, What::Name(n) if n == b"Sig"),
                b"T" => matches!(value.kind, What::Text(_)),
                b"F" | b"Ff" => matches!(value.kind, What::Number(_)),
                b"Rect" => empty(value),
                b"P" => reference(value).is_some(),
                b"V" => true,
                _ => false,
            };
            if !fits {
                return None;
            }
        }
        entry(&field, "FT")?;
        self.signature(entry(&field, "V")?, end)?;
        // An entry given twice is none (`entry`), and could be either.
        alike(&field, &field, &[]).then_some(())?;
        Some(entry(&field, "P").and_then(reference))
    }

    /// That `value` is a signature or a timestamp after `end` that was
    /// looked at and matches.
    fn signature(&mut self, value: &Value, end: usize) -> Option<()> {
        let What::Dictionary(dictionary, _) = self.claimed(value)?.kind else {
            return None;
        };
        let place = entry(&dictionary, "Contents")?.end;
        let at = self
            .signatures
            .iter()
            .position(|s| s.place == place && place > end && s.range.is_some())?;
        if !self.sound.get(at).copied().unwrap_or_default() {
            return None;
        }
        match self.signatures[at].kind {
            Kind::Timestamp => self.later.validation = true,
            _ => self.later.signatures = true,
        }
        Some(())
    }

    /// A page that has some of `fields` more among its annotations, and is
    /// as it was otherwise.
    fn page(&mut self, number: u32, fields: &[u32]) -> Option<()> {
        let page = |pdf: &Pdf<'_>| match pdf.object(number)?.value.kind {
            What::Dictionary(entries, _) => Some(entries),
            _ => None,
        };
        let (old, new) = (page(&self.old)?, page(&self.new)?);
        if !named(&old, "Type", b"Page") || !alike(&old, &new, &["Annots"]) {
            return None;
        }
        let more = match (entry(&old, "Annots"), entry(&new, "Annots")) {
            (Some(old), Some(new)) => self.more(old, new)?,
            (None, Some(new)) => match self.claimed(new)?.kind {
                What::Array(all) => all.iter().map(reference).collect::<Option<_>>()?,
                _ => return None,
            },
            (None, None) => Vec::new(),
            (Some(_), None) => return None,
        };
        if more.iter().any(|n| !fields.contains(n)) {
            return None;
        }
        self.explained.insert(number);
        Some(())
    }

    /// The names of the form's fields that were there and have another
    /// value, some of them where there are many.
    fn filled(&self) -> Option<Vec<String>> {
        const MOST: usize = 100;
        let form = self
            .old
            .dictionary(entry(&self.old.catalog()?, "AcroForm")?)?;
        let mut seen = HashSet::new();
        let mut waiting: Vec<(u32, Rc<str>, bool)> = Vec::new();
        for field in listed(&self.old, entry(&form, "Fields")) {
            waiting.push((field, "".into(), false));
        }
        let mut out = Vec::new();
        while let Some((number, above, signature)) = waiting.pop() {
            self.budget.step()?;
            if !seen.insert(number) || out.len() >= MOST {
                continue;
            }
            let dictionary = |pdf: &Pdf<'_>| match pdf.object(number)?.value.kind {
                What::Dictionary(entries, _) => Some(entries),
                _ => None,
            };
            let Some(old) = dictionary(&self.old) else {
                continue;
            };
            let name: Rc<str> = match entry(&old, "T").map(|v| &v.kind) {
                Some(What::Text(own)) if above.is_empty() => text(own).into(),
                Some(What::Text(own)) => format!("{above}.{}", text(own)).into(),
                _ => above,
            };
            // A name grows with each field above it.
            self.budget.hold(name.len())?;
            let signature = match entry(&old, "FT") {
                Some(_) => named(&old, "FT", b"Sig"),
                None => signature,
            };
            if self.touched.contains(&number)
                && !signature
                && dictionary(&self.new).is_some_and(|new| entry(&new, "V") != entry(&old, "V"))
            {
                out.push(name.to_string());
            }
            for kid in listed(&self.old, entry(&old, "Kids")) {
                if !seen.contains(&kid) {
                    waiting.push((kid, name.clone(), signature));
                }
            }
        }
        Some(out)
    }

    /// Whether a page has a comment that is new or different.
    fn comments(&self) -> Option<bool> {
        let mut waiting: Vec<u32> = reference(entry(&self.new.catalog()?, "Pages")?)
            .into_iter()
            .collect();
        let mut seen = HashSet::new();
        while let Some(number) = waiting.pop() {
            self.budget.step()?;
            if !seen.insert(number) {
                continue;
            }
            let Some(What::Dictionary(node, _)) = self.new.object(number).map(|o| o.value.kind)
            else {
                continue;
            };
            let kids = listed(&self.new, entry(&node, "Kids"));
            waiting.extend(kids.into_iter().filter(|n| !seen.contains(n)));
            for number in listed(&self.new, entry(&node, "Annots")) {
                self.budget.step()?;
                if self.touched.contains(&number)
                    && let Some(annotation) = self.new.object(number)
                    && let What::Dictionary(annotation, _) = annotation.value.kind
                    && matches!(entry(&annotation, "Subtype").map(|v| &v.kind),
                        Some(What::Name(name)) if COMMENTS.contains(&name.as_slice()))
                {
                    return Some(true);
                }
            }
        }
        Some(false)
    }
}

/// Gives `each` every object `value` refers to; the reader keeps how deep
/// it nests in bounds.
fn references(value: &Value, each: &mut dyn FnMut(u32)) {
    match &value.kind {
        What::Reference(number, _) => each(*number),
        What::Array(values) => values.iter().for_each(|v| references(v, each)),
        What::Dictionary(entries, _) => entries.iter().for_each(|(_, v)| references(v, each)),
        _ => {}
    }
}

/// The objects a list is of.
fn listed(pdf: &Pdf<'_>, list: Option<&Value>) -> Vec<u32> {
    let list = list.and_then(|v| pdf.array(v)).unwrap_or_default();
    list.iter().filter_map(reference).collect()
}

fn reference(value: &Value) -> Option<u32> {
    match value.kind {
        What::Reference(number, _) => Some(number),
        _ => None,
    }
}

/// Whether two dictionaries say the same but for the keys `but`, each key
/// once.
fn alike(old: &Entries, new: &Entries, but: &[&str]) -> bool {
    let once = |entries: &'_ Entries| {
        let keys: HashSet<&[u8]> = entries.iter().map(|(k, _)| k.as_slice()).collect();
        keys.len() == entries.len()
    };
    let rest = |entries: &Entries| -> HashMap<Vec<u8>, Value> {
        let kept = |k: &[u8]| !but.iter().any(|b| b.as_bytes() == k);
        let kept = entries.iter().filter(|(k, _)| kept(k));
        kept.cloned().collect()
    };
    once(old) && once(new) && rest(old) == rest(new)
}

/// Whether a rectangle (§7.9.5) has neither width nor height.
fn empty(rectangle: &Value) -> bool {
    let What::Array(sides) = &rectangle.kind else {
        return false;
    };
    let side = |i: usize| sides[i].decimal().filter(|n| n.is_finite());
    sides.len() == 4
        && side(0).is_some()
        && side(1).is_some()
        && side(0) == side(2)
        && side(1) == side(3)
}

/// A text string (§7.9.2.2), enough of it to compare names.
fn text(bytes: &[u8]) -> String {
    match bytes {
        [0xfe, 0xff, rest @ ..] => {
            let units: Vec<u16> = rest
                .chunks(2)
                .map(|c| u16::from_be_bytes([c[0], c.get(1).copied().unwrap_or(0)]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        _ => bytes.iter().map(|b| char::from(*b)).collect(),
    }
}

/// Which fields a signer locked (§12.8.2.4, Table 256).
enum Locked {
    All,
    Only(Vec<String>),
    AllBut(Vec<String>),
}

impl Locked {
    fn read(pdf: &Pdf<'_>, entries: &Entries) -> Self {
        let names = || {
            entry(entries, "Fields")
                .and_then(|v| pdf.array(v))
                .unwrap_or_default()
                .iter()
                .filter_map(|v| match pdf.resolve(v)?.kind {
                    What::Text(name) => Some(text(&name)),
                    _ => None,
                })
                .collect()
        };
        match entry(entries, "Action").map(|v| &v.kind) {
            Some(What::Name(name)) if name == b"Include" => Self::Only(names()),
            Some(What::Name(name)) if name == b"Exclude" => Self::AllBut(names()),
            _ => Self::All,
        }
    }
    fn has(&self, name: &str, budget: &Budget) -> bool {
        let among = |names: &[String]| {
            budget.each(names).any(|n| {
                name.strip_prefix(n.as_str())
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
            })
        };
        match self {
            Self::All => true,
            Self::Only(names) => among(names),
            Self::AllBut(names) => !among(names),
        }
    }
}

/// What the signer allowed to be added.
#[derive(Default)]
struct Rules {
    /// DocMDP's P: 1 nothing, 2 filling in and signing, 3 comments too.
    level: Option<usize>,
    locked: Vec<Locked>,
}

impl Rules {
    fn of(pdf: &Pdf<'_>, signature: &PdfSignature, budget: &Budget) -> Self {
        let mut out = Self::default();
        let mut level = |found: usize| {
            out.level = Some(out.level.map_or(found, |l| l.min(found)));
        };
        let number = |entries: &Entries, otherwise: Option<usize>| match entry(entries, "P") {
            None => otherwise,
            Some(value) => match pdf.resolve(value).map(|v| v.kind) {
                Some(What::Number(n @ 1..=3)) => Some(n),
                // Not one of the three: the strictest.
                _ => Some(1),
            },
        };
        let references = signature.references.as_ref().and_then(|v| pdf.array(v));
        for reference in budget.each(references.unwrap_or_default()) {
            let Some(reference) = pdf.dictionary(&reference) else {
                level(1);
                continue;
            };
            let parameters = entry(&reference, "TransformParams")
                .and_then(|v| pdf.dictionary(v))
                .unwrap_or_default();
            if named(&reference, "TransformMethod", b"DocMDP") {
                level(number(&parameters, Some(2)).unwrap_or(2));
            } else if named(&reference, "TransformMethod", b"FieldMDP") {
                out.locked.push(Locked::read(pdf, &parameters));
            }
        }
        // The field's own lock, which its signature should repeat.
        if let Some(lock) = field_of(pdf, signature, budget)
            .and_then(|field| pdf.dictionary(entry(&field, "Lock")?))
        {
            if let Some(found) = number(&lock, None) {
                level(found);
            }
            out.locked.push(Locked::read(pdf, &lock));
        }
        out
    }

    /// Whether what came later is ruled out for certain.
    fn forbid(&self, later: Later, filled: &[String], budget: &Budget) -> bool {
        let level = match self.level {
            Some(1) => later.signatures || later.filled || later.comments,
            Some(2) => later.comments,
            _ => false,
        };
        level
            || filled
                .iter()
                .any(|name| self.locked.iter().any(|l| l.has(name, budget)))
    }
}

/// The field whose value `signature` is.
fn field_of(pdf: &Pdf<'_>, signature: &PdfSignature, budget: &Budget) -> Option<Entries> {
    let form = pdf.dictionary(entry(&pdf.catalog()?, "AcroForm")?)?;
    let mut waiting = listed(pdf, entry(&form, "Fields"));
    let mut seen = HashSet::new();
    while let Some(number) = waiting.pop() {
        budget.step()?;
        if !seen.insert(number) {
            continue;
        }
        let Some(What::Dictionary(field, _)) = pdf.object(number).map(|o| o.value.kind) else {
            continue;
        };
        let value = entry(&field, "V").and_then(|v| pdf.dictionary(v));
        if value
            .and_then(|v| Some(entry(&v, "Contents")?.end))
            .is_some_and(|end| end == signature.place)
        {
            return Some(field);
        }
        let kids = listed(pdf, entry(&field, "Kids"));
        waiting.extend(kids.into_iter().filter(|n| !seen.contains(n)));
    }
    None
}
