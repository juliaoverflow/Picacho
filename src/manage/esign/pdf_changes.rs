//! What was added to a PDF after a signature, and whether its signer had
//! ruled that out (ISO 32000-1 §12.8.2.2 DocMDP, §12.8.2.4 FieldMDP).
//!
//! A PDF is added to at its end, each time with a cross-reference section
//! of its own. The file as it was and as it became are both read by their
//! sections, and every object that is new or different must be explained by one of a few things that may be added: another
//! signature, validation data, a form field's value, a comment. One left
//! over, a byte that belongs to no object, or a file that can't be read by
//! the letter, and it counts as changed. A reader that shows something else
//! than these rules see would have to ignore those sections.
use super::pdf::{Entries, Kind, PdfSignature, Reader, Value, What, entry, space};
use super::pdf_file::{Object, Pdf, Place, named};
use super::xml;
use std::collections::{BTreeSet, HashSet};

/// The most objects compared, pages looked through, and objects under them.
const MAX_CHANGED: usize = 100_000;
const MAX_PAGES: usize = 20_000;
const MAX_REACHED: usize = 200_000;
const MAX_DEPTH: usize = 32;

/// What came after a signature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Later {
    /// Another signature, or a field for one.
    pub signatures: bool,
    /// A timestamp of the document, or validation data (PAdES).
    pub validation: bool,
    /// Form fields' values.
    pub filled: bool,
    /// Comments added, changed or taken away.
    pub comments: bool,
    /// Its title, author and such, or when it was saved.
    pub properties: bool,
    /// Its pages, or what is on them.
    pub pages: bool,
    /// Anything else.
    pub other: bool,
    /// The signer had said not to allow some of it.
    pub forbidden: bool,
}

impl Later {
    /// Whether only what leaves the document as signed was added.
    pub fn harmless(self) -> bool {
        !(self.filled || self.comments || self.pages || self.other || self.forbidden)
    }
}

impl std::ops::BitOr for Later {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self {
            signatures: self.signatures | other.signatures,
            validation: self.validation | other.validation,
            filled: self.filled | other.filled,
            comments: self.comments | other.comments,
            properties: self.properties | other.properties,
            pages: self.pages | other.pages,
            other: self.other | other.other,
            forbidden: self.forbidden | other.forbidden,
        }
    }
}

/// The most times a file may have been added to, and the longest it is gone
/// through: a file can be made of many sections with many objects each.
const MAX_REVISIONS: usize = 100;
pub(super) const MAX_TIME: std::time::Duration = std::time::Duration::from_secs(5);

/// Each time a file was added to, from where it ended before.
pub(super) struct History {
    /// Where the file ended each time, the last being its end.
    ends: Vec<usize>,
    /// What the first added came to is after the first of `ends`, and so on.
    steps: Vec<Step>,
}

struct Step {
    later: Later,
    /// The fields that were there whose value was set.
    named: Vec<String>,
}

impl History {
    /// The history of `file` since `first`, where a signature's bytes end.
    /// `sound` says which of the file's `signatures` match what they are
    /// of: one that doesn't may be anything. `None` where it can't be told.
    pub fn of(
        file: &[u8],
        first: usize,
        signatures: &[PdfSignature],
        sound: &[bool],
    ) -> Option<Self> {
        let whole = Pdf::open(file)?;
        // Where each section's file ended (§7.5.6), the oldest first.
        let mut ends = vec![trimmed(file, first)];
        for section in whole.sections.iter().rev().filter(|s| s.at >= first) {
            let end = ending(file, section.end)?;
            if end <= *ends.last()? {
                return None;
            }
            ends.push(end);
        }
        if ends.len() > MAX_REVISIONS || trimmed(file, file.len()) != *ends.last()? {
            return None;
        }
        let started = std::time::Instant::now();
        let mut steps = Vec::new();
        for pair in ends.windows(2) {
            if started.elapsed() > MAX_TIME {
                return None;
            }
            if let [from, to] = pair {
                steps.push(Changes::step(file, *from, *to, signatures, sound));
            }
        }
        Some(Self { ends, steps })
    }

    /// What came after `signature`, whose bytes end at `end`.
    pub fn after(&self, file: &[u8], signature: &PdfSignature, end: usize) -> Option<Later> {
        let end = trimmed(file, end);
        let from = self.ends.iter().position(|e| *e == end)?;
        let steps = &self.steps[from..];
        let mut later = steps
            .iter()
            .fold(Later::default(), |all, step| all | step.later);
        let named: Vec<&String> = steps.iter().flat_map(|s| &s.named).collect();
        let rules = Rules::of(&Pdf::open(&file[..end])?, signature);
        later.forbidden = rules.forbid(later, &named);
        Some(later)
    }
}

/// `end` without the white space before it.
fn trimmed(file: &[u8], end: usize) -> usize {
    let text = &file[..end.min(file.len())];
    text.iter().rposition(|b| !space(*b)).map_or(0, |i| i + 1)
}

/// Where the file ended that has a section ending at `at`: past its
/// startxref and the mark after it.
fn ending(file: &[u8], at: usize) -> Option<usize> {
    let rest = file.get(at..)?;
    let mark = memchr::memmem::find(rest, b"%%EOF")?;
    let between = std::str::from_utf8(&rest[..mark]).ok()?;
    // What else may stand there is looked at by `Changes::account`.
    between.contains("startxref").then_some(at + mark + 5)
}

/// Markup annotations (§12.5.6.2): comments, which say something of the
/// page beside it.
const COMMENTS: [&[u8]; 16] = [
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
    b"Popup",
    b"FileAttachment",
];

/// What a new signature field, its widget or both may say.
const SIGNATURE_FIELD: [&str; 25] = [
    "Type", "Subtype", "FT", "T", "TU", "TM", "V", "F", "Ff", "Rect", "P", "Parent", "Kids", "AP",
    "AS", "M", "NM", "MK", "BS", "Border", "DA", "DR", "Lock", "SV", "H",
];

struct Changes<'a> {
    old: Pdf<'a>,
    new: Pdf<'a>,
    /// Objects new, different or gone since, and those among them new.
    touched: BTreeSet<u32>,
    added: HashSet<u32>,
    explained: HashSet<u32>,
    later: Later,
    /// The fields that were there whose value was set.
    named: Vec<String>,
    /// What pages show (`on_pages`).
    on_pages: Option<HashSet<u32>>,
    signatures: &'a [PdfSignature],
    sound: &'a [bool],
}

impl<'a> Changes<'a> {
    /// What was added to the file that ended at `from`, up to `to`.
    fn step(
        file: &'a [u8],
        from: usize,
        to: usize,
        signatures: &'a [PdfSignature],
        sound: &'a [bool],
    ) -> Step {
        let changed = Later {
            other: true,
            ..Later::default()
        };
        let now = &file[..to];
        let (Some(old), Some(new)) = (Pdf::open(&now[..from]), Pdf::open_unambiguous(now, from))
        else {
            return Step {
                later: changed,
                named: Vec::new(),
            };
        };
        let mut changes = Self {
            old,
            new,
            touched: BTreeSet::new(),
            added: HashSet::new(),
            explained: HashSet::new(),
            later: Later::default(),
            named: Vec::new(),
            on_pages: None,
            signatures,
            sound,
        };
        if changes.look(from).is_none() {
            changes.later = changes.later | changed;
        }
        Step {
            later: changes.later,
            named: changes.named,
        }
    }

    /// `None` where it can't be told.
    fn look(&mut self, end: usize) -> Option<()> {
        let signed = self.old.sections.first()?.at;
        let since = self.new.sections.iter().position(|s| s.at == signed)?;
        if self.new.sections[..since].iter().any(|s| s.at < end) {
            return None;
        }
        self.account(end, since)?;
        self.compare(since)?;
        self.trailer()?;
        self.catalog()?;
        self.pages()?;
        let mut rest: Vec<u32> = self
            .touched
            .difference(&self.explained_set())
            .copied()
            .collect();
        if !rest.is_empty() && rest.iter().all(|n| self.added.contains(n)) {
            // New ones nothing leads to show nowhere; they would have to be
            // led to by something changed.
            let mut used = HashSet::new();
            for key in ["Root", "Info"] {
                if let Some(value) = entry(self.new.trailer(), key) {
                    used.extend(reached(&self.new, value, &[])?);
                }
            }
            rest.retain(|n| used.contains(n));
        }
        if !rest.is_empty() {
            let shown = self.on_pages()?;
            if rest.iter().any(|n| shown.contains(n)) {
                self.later.pages = true;
            } else if !self.later.pages {
                self.later.other = true;
            }
        }
        Some(())
    }

    fn explained_set(&self) -> BTreeSet<u32> {
        self.explained.iter().copied().collect()
    }

    /// That every byte after `end` is of an object or a section that the
    /// newer sections name, where they say it is: a reader that looks for
    /// objects itself finds no others.
    fn account(&self, end: usize, since: usize) -> Option<()> {
        let sections = &self.new.sections[..since];
        let mut listed: HashSet<(u32, usize)> = sections
            .iter()
            .flat_map(|s| &s.places)
            .filter_map(|(number, place)| match place {
                Place::At(at, _) => Some((*number, self.start(*at))),
                _ => None,
            })
            .collect();
        let sections: Vec<(usize, usize)> =
            sections.iter().map(|s| (self.start(s.at), s.end)).collect();
        let file = self.new.file;
        let mut at = end;
        loop {
            let mut reader = Reader::strict(file, at);
            reader.skip_white();
            at = reader.at;
            let rest = &file[at..];
            if rest.is_empty() {
                break;
            }
            if let Some((_, end)) = sections.iter().find(|(start, _)| *start == at) {
                // One that is a stream may be listed as an object too.
                listed.retain(|(_, start)| *start != at);
                at = *end;
            } else if rest.starts_with(b"%") {
                let line = rest.iter().position(|b| matches!(b, b'\r' | b'\n'));
                let line = line.unwrap_or(rest.len());
                if memchr::memmem::find(&rest[..line], b"obj").is_some() {
                    return None;
                }
                at += line;
            } else if rest.starts_with(b"startxref") {
                reader.word();
                reader.skip_white();
                if !reader.word().iter().all(u8::is_ascii_digit) {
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
        let mut reader = Reader::strict(self.new.file, at);
        reader.skip_white();
        reader.at
    }

    fn same(&self, old: &Object, new: &Object) -> bool {
        let bytes =
            |pdf: &Pdf<'_>, o: &Object| o.data.clone().map(|range| pdf.file[range].to_vec());
        old.value == new.value && bytes(&self.old, old) == bytes(&self.new, new)
    }

    /// Which objects are new, different or gone.
    fn compare(&mut self, since: usize) -> Option<()> {
        let numbers: BTreeSet<u32> = self.new.sections[..since]
            .iter()
            .flat_map(|s| s.places.iter().map(|(n, _)| *n))
            .filter(|n| *n != 0)
            .collect();
        if numbers.len() > MAX_CHANGED {
            return None;
        }
        for number in numbers {
            let old = self.old.object(number);
            if self.old.place(number) != Place::Free && old.is_none() {
                return None;
            }
            if self.new.place(number) == Place::Free {
                if old.is_some() {
                    self.touched.insert(number);
                }
                continue;
            }
            let new = self.new.object(number)?;
            match old {
                Some(old) if self.same(&old, &new) => continue,
                Some(_) => {}
                None => {
                    self.added.insert(number);
                    // What holds other objects, each looked at itself.
                    if let What::Dictionary(entries, _) = &new.value.kind
                        && new.data.is_some()
                        && (named(entries, "Type", b"XRef") || named(entries, "Type", b"ObjStm"))
                    {
                        self.explained.insert(number);
                    }
                }
            }
            self.touched.insert(number);
        }
        Some(())
    }

    /// Whether two dictionaries say the same but for the keys `but`.
    fn alike(old: &Entries, new: &Entries, but: &[&str]) -> bool {
        let rest = |entries: &Entries| -> Vec<(Vec<u8>, Value)> {
            let mut rest: Vec<_> = entries
                .iter()
                .filter(|(k, _)| !but.iter().any(|b| b.as_bytes() == k.as_slice()))
                .cloned()
                .collect();
            rest.sort_by(|a, b| a.0.cmp(&b.0));
            rest
        };
        // One given twice means either.
        let once = |entries: &Entries| {
            let keys: HashSet<&Vec<u8>> = entries.iter().map(|(k, _)| k).collect();
            keys.len() == entries.len()
        };
        once(old) && once(new) && rest(old) == rest(new)
    }

    /// Explains the new objects `value` leads to, through new ones and
    /// those in `were`, which were already of the same kind.
    fn claim(&mut self, value: &Value, were: &HashSet<u32>) -> Option<()> {
        let mut waiting = vec![(value.clone(), 0)];
        while let Some((value, depth)) = waiting.pop() {
            if depth > MAX_DEPTH || waiting.len() > MAX_REACHED {
                return None;
            }
            match value.kind {
                What::Reference(number, _) => {
                    let ours = self.added.contains(&number)
                        || (were.contains(&number) && self.touched.contains(&number));
                    if ours && self.explained.insert(number) {
                        waiting.push((self.new.object(number)?.value, depth + 1));
                    }
                }
                What::Array(values) => {
                    waiting.extend(values.into_iter().map(|v| (v, depth + 1)));
                }
                What::Dictionary(entries, _) => {
                    waiting.extend(entries.into_iter().map(|(_, v)| (v, depth + 1)));
                }
                _ => {}
            }
        }
        Some(())
    }

    /// What the pages as signed show, comments and fields aside.
    fn on_pages(&mut self) -> Option<HashSet<u32>> {
        if self.on_pages.is_none() {
            let root = self.old.catalog()?;
            self.on_pages = Some(reached(
                &self.old,
                entry(&root, "Pages")?,
                &["Annots", "Parent"],
            )?);
        }
        self.on_pages.clone()
    }

    fn trailer(&mut self) -> Option<()> {
        let (old, new) = (self.old.trailer().clone(), self.new.trailer().clone());
        if entry(&old, "Encrypt") != entry(&new, "Encrypt") {
            return None;
        }
        // Keys the format doesn't have say nothing, but LibreOffice's: the
        // document it opens in the PDF's place, which its checksum is for.
        if entry(&new, "DocChecksum").is_some()
            && entry(&old, "AdditionalStreams") != entry(&new, "AdditionalStreams")
        {
            return None;
        }
        // Its title, author and dates.
        let information = |entries: &Entries| match entry(entries, "Info").map(|v| &v.kind) {
            Some(What::Reference(number, _)) => Some(*number),
            _ => None,
        };
        if let Some(number) = information(&new)
            && self.touched.contains(&number)
        {
            let value = self.new.object(number)?;
            let plain = matches!(&value.value.kind, What::Dictionary(entries, _)
                if entries.iter().all(|(_, v)| matches!(v.kind, What::Text(_) | What::Name(_))));
            let ours = self.added.contains(&number) || information(&old) == Some(number);
            if plain && ours && !self.on_pages()?.contains(&number) {
                self.explained.insert(number);
                let before = entry(&old, "Info").and_then(|v| self.old.dictionary(v));
                let now = self.new.dictionary(&value.value)?;
                // What program saved it and when is no news.
                self.later.properties |= !Self::alike(
                    &before.unwrap_or_default(),
                    &now,
                    &["ModDate", "Producer", "CreationDate"],
                );
            }
        }
        Some(())
    }

    fn catalog(&mut self) -> Option<()> {
        let root = |trailer: &Entries| match entry(trailer, "Root")?.kind {
            What::Reference(number, _) => Some(number),
            _ => None,
        };
        let (was, number) = (root(self.old.trailer())?, root(self.new.trailer())?);
        if number != was && !self.added.contains(&number) {
            return None;
        }
        let (old, new) = (self.old.catalog()?, self.new.catalog()?);
        let may = ["DSS", "AcroForm", "Extensions", "Version", "Metadata"];
        if !Self::alike(&old, &new, &may) {
            // The page tree is named apart from the rest.
            self.later.pages |= entry(&old, "Pages") != entry(&new, "Pages");
            return None;
        }
        self.explained.insert(number);
        let none = HashSet::new();
        for (key, plain) in [("Extensions", true), ("Version", true), ("DSS", false)] {
            let Some(value) = entry(&new, key) else {
                // One taken away isn't something added.
                if entry(&old, key).is_some() {
                    return None;
                }
                continue;
            };
            let before = self.explained.len();
            let were = match entry(&old, key) {
                Some(old) => reached(&self.old, old, &[])?,
                None => none.clone(),
            };
            let changed = entry(&old, key) != Some(value);
            // Validation data leads to streams of its own and no further;
            // objects that are part of a page aren't it.
            if !were.is_empty() && !were.is_disjoint(&self.on_pages()?) {
                return None;
            }
            self.claim(value, &were)?;
            if !plain && (changed || self.explained.len() > before) {
                self.later.validation = true;
            }
        }
        if let Some(
            value @ Value {
                kind: What::Reference(number, _),
                ..
            },
        ) = entry(&new, "Metadata")
            && self.touched.contains(number)
        {
            let object = self.new.object(*number)?;
            let metadata = matches!(&object.value.kind, What::Dictionary(entries, _)
                if named(entries, "Type", b"Metadata")
                    && entries.iter().all(|(_, v)| !matches!(v.kind, What::Dictionary(..))));
            let ours = self.added.contains(number) || entry(&old, "Metadata") == Some(value);
            if metadata && ours {
                self.explained.insert(*number);
                let was = entry(&old, "Metadata").and_then(|v| match v.kind {
                    What::Reference(number, _) => said(&self.old, &self.old.object(number)?),
                    _ => None,
                });
                let says = said(&self.new, &object);
                self.later.properties |= says.is_none() || was.unwrap_or_default() != says?;
            }
        }
        self.form(
            entry(&old, "AcroForm").cloned(),
            entry(&new, "AcroForm").cloned(),
        )
    }

    /// The interactive form (§12.7.2): fields for signatures may be added
    /// at its end, and fields that were there given values.
    fn form(&mut self, old: Option<Value>, new: Option<Value>) -> Option<()> {
        let Some(new_value) = new else {
            return old.is_none().then_some(());
        };
        let empty = Value {
            start: 0,
            end: 0,
            kind: What::Dictionary(Vec::new(), Vec::new()),
        };
        let old_value = old.unwrap_or(empty);
        let old = self.old.dictionary(&old_value)?;
        let new = self.new.dictionary(&new_value)?;
        if !Self::alike(&old, &new, &["Fields", "SigFlags", "DR", "DA"]) {
            return None;
        }
        self.explain_reference(&new_value, &old_value);
        if entry(&old, "DA").is_some_and(|was| entry(&new, "DA") != Some(was)) {
            return None;
        }
        self.resources(entry(&old, "DR"), entry(&new, "DR"))?;
        let list = |pdf: &Pdf<'_>, form: &Entries| match entry(form, "Fields") {
            Some(value) => pdf.array(value),
            None => Some(Vec::new()),
        };
        let (were, are) = (list(&self.old, &old)?, list(&self.new, &new)?);
        if let Some(value) = entry(&new, "Fields") {
            let before = entry(&old, "Fields").unwrap_or(&old_value).clone();
            self.explain_reference(&value.clone(), &before);
        }
        // All there were, in their order, and more anywhere among them.
        let mut left = were.iter().peekable();
        let more: Vec<Value> = are
            .into_iter()
            .filter(|field| left.next_if_eq(&field).is_none())
            .collect();
        if left.next().is_some() {
            return None;
        }
        for field in &were {
            self.field(field, None, &[], 0)?;
        }
        for field in &more {
            let What::Reference(number, _) = field.kind else {
                return None;
            };
            if !self.added.contains(&number) || !self.signature_field(number)? {
                return None;
            }
        }
        Some(())
    }

    /// The form's default resources: what fields without a look of their own
    /// are drawn with. Fonts there were must stay; of the rest none is.
    fn resources(&mut self, old: Option<&Value>, new: Option<&Value>) -> Option<()> {
        let Some(new) = new else {
            return old.is_none().then_some(());
        };
        let were = match old {
            Some(old) => {
                self.explain_reference(new, old);
                self.old.dictionary(old)?
            }
            None => Vec::new(),
        };
        let none = HashSet::new();
        if old.is_none() {
            return self.claim(new, &none);
        }
        for (key, value) in &self.new.dictionary(new)? {
            match were.iter().find(|(k, _)| k == key) {
                Some((_, was)) if key == b"Font" => self.extended(was, value, 0)?,
                _ => self.claim(value, &none)?,
            }
        }
        (entry(&were, "Font").is_none() || entry(&self.new.dictionary(new)?, "Font").is_some())
            .then_some(())
    }

    /// Explains the object `new` refers to, the same `old` did, or a new
    /// one.
    fn explain_reference(&mut self, new: &Value, old: &Value) {
        if let What::Reference(number, _) = new.kind
            && (new == old || self.added.contains(&number))
        {
            self.explained.insert(number);
        }
    }

    /// That `new` has all `old` has, unchanged, and perhaps more: fonts for
    /// the fields added.
    fn extended(&mut self, old: &Value, new: &Value, depth: usize) -> Option<()> {
        if old == new && !matches!(new.kind, What::Reference(..)) {
            return Some(());
        }
        let (were, are) = (self.old.resolve(old)?, self.new.resolve(new)?);
        let (What::Dictionary(were, _), What::Dictionary(are, _)) = (&were.kind, &are.kind) else {
            return (were == are).then_some(());
        };
        if depth > 3 {
            return (were == are).then_some(());
        }
        self.explain_reference(new, old);
        for (key, value) in were {
            let mut found = are.iter().filter(|(k, _)| k == key);
            let now = &found.next()?.1;
            if found.next().is_some() {
                return None;
            }
            if value != now {
                self.extended(value, now, depth + 1)?;
            }
        }
        for (key, value) in are {
            if !were.iter().any(|(k, _)| k == key) {
                self.claim(value, &HashSet::new())?;
            }
        }
        Some(())
    }

    /// A field that was there (§12.7.3), and those under it.
    fn field(
        &mut self,
        field: &Value,
        kind: Option<Vec<u8>>,
        above: &[String],
        depth: usize,
    ) -> Option<()> {
        let What::Reference(number, _) = field.kind else {
            // One written into its parent is compared with it.
            return Some(());
        };
        if depth > MAX_DEPTH {
            return None;
        }
        let old = self.old.dictionary(field)?;
        let kind = match entry(&old, "FT").map(|v| &v.kind) {
            Some(What::Name(name)) => Some(name.clone()),
            _ => kind,
        };
        let mut name = above.to_vec();
        if let Some(What::Text(own)) = entry(&old, "T").map(|v| &v.kind) {
            name.push(text(own));
        }
        for kid in entry(&old, "Kids")
            .and_then(|v| self.old.array(v))
            .unwrap_or_default()
        {
            self.field(&kid, kind.clone(), &name, depth + 1)?;
        }
        if !self.touched.contains(&number) || self.explained.contains(&number) {
            return Some(());
        }
        let new = self.new.dictionary(field)?;
        let looks = ["AP", "AS", "M"];
        match kind.as_deref() {
            Some(b"Sig") => {
                let unsigned = entry(&old, "V").is_none();
                if !unsigned || !Self::alike(&old, &new, &["V", "AP", "AS", "M", "F", "MK"]) {
                    return None;
                }
                let value = entry(&new, "V")?.clone();
                self.signed_by(&value)?;
            }
            Some(b"Tx" | b"Btn" | b"Ch") => {
                if !Self::alike(&old, &new, &["V", "AP", "AS", "M", "I", "RV"]) {
                    return None;
                }
                for key in ["V", "I", "RV"] {
                    if let Some(value) = entry(&new, key) {
                        self.claim(&value.clone(), &HashSet::new())?;
                    }
                }
                self.later.filled = true;
            }
            _ => return None,
        }
        self.named.push(name.join("."));
        for key in looks {
            if let Some(value) = entry(&new, key) {
                self.appearance(&value.clone(), entry(&old, key))?;
            }
        }
        self.explained.insert(number);
        Some(())
    }

    /// An appearance (§12.5.5): new objects, or those the same field or
    /// comment had, where no page shows them too.
    fn appearance(&mut self, new: &Value, old: Option<&Value>) -> Option<()> {
        let were: HashSet<u32> = match old {
            Some(old) => {
                let shown = self.on_pages()?;
                reached(&self.old, old, &["Resources", "Parent", "P"])?
                    .difference(&shown)
                    .copied()
                    .collect()
            }
            None => HashSet::new(),
        };
        self.claim(new, &were)
    }

    /// Whether the value of a signature field is a signature of the file
    /// that was looked at and matches.
    fn signed_by(&mut self, value: &Value) -> Option<()> {
        let dictionary = self.new.dictionary(value)?;
        let place = entry(&dictionary, "Contents")?.end;
        let at = self
            .signatures
            .iter()
            .position(|s| s.place == place && s.range.is_some())?;
        if !self.sound.get(at).copied().unwrap_or_default() {
            return None;
        }
        self.claim(value, &HashSet::new())?;
        match self.signatures[at].kind {
            Kind::Timestamp => self.later.validation = true,
            _ => self.later.signatures = true,
        }
        Some(())
    }

    /// Whether a new field is one for a signature, with its widgets.
    fn signature_field(&mut self, number: u32) -> Option<bool> {
        let What::Dictionary(entries, _) = self.new.object(number)?.value.kind else {
            return Some(false);
        };
        if !named(&entries, "FT", b"Sig") || !signature_keys(&entries) {
            return Some(false);
        }
        self.explained.insert(number);
        match entry(&entries, "V") {
            Some(value) => self.signed_by(&value.clone())?,
            None => self.later.signatures = true,
        }
        for kid in entry(&entries, "Kids")
            .and_then(|v| self.new.array(v))
            .unwrap_or_default()
        {
            let What::Reference(kid, _) = kid.kind else {
                return Some(false);
            };
            let What::Dictionary(widget, _) = self.new.object(kid)?.value.kind else {
                return Some(false);
            };
            if !self.added.contains(&kid)
                || !named(&widget, "Subtype", b"Widget")
                || !signature_keys(&widget)
                || entry(&widget, "V").is_some()
                || entry(&widget, "Kids").is_some()
            {
                return Some(false);
            }
            self.explained.insert(kid);
            self.looks(&widget)?;
        }
        self.looks(&entries)?;
        Some(true)
    }

    /// What a new field or comment shows.
    fn looks(&mut self, entries: &Entries) -> Option<()> {
        for (key, value) in entries {
            if !matches!(key.as_slice(), b"P" | b"Parent" | b"Kids" | b"V") {
                self.claim(value, &HashSet::new())?;
            }
        }
        Some(())
    }

    /// The pages as signed: only what is attached to one may differ.
    fn pages(&mut self) -> Option<()> {
        let root = self.old.catalog()?;
        let mut waiting = vec![entry(&root, "Pages")?.clone()];
        let mut seen = HashSet::new();
        while let Some(node) = waiting.pop() {
            let What::Reference(number, _) = node.kind else {
                return None;
            };
            // One page may be shown twice.
            if !seen.insert(number) {
                continue;
            }
            if seen.len() > MAX_PAGES {
                return None;
            }
            let old = self.old.dictionary(&node)?;
            if let Some(kids) = entry(&old, "Kids") {
                waiting.extend(self.old.array(kids)?);
                continue;
            }
            let new = self.new.dictionary(&node)?;
            if self.touched.contains(&number) {
                if !Self::alike(&old, &new, &["Annots"]) {
                    self.later.pages = true;
                    continue;
                }
                self.explained.insert(number);
            }
            let list = |pdf: &Pdf<'_>, page: &Entries| match entry(page, "Annots") {
                Some(value) => pdf.array(value),
                None => Some(Vec::new()),
            };
            let (were, are) = (list(&self.old, &old)?, list(&self.new, &new)?);
            if let Some(value) = entry(&new, "Annots") {
                let before = entry(&old, "Annots").cloned();
                let before = before.unwrap_or_else(|| value.clone());
                self.explain_reference(&value.clone(), &before);
            }
            self.annotations(&were, &are)?;
        }
        Some(())
    }

    /// A page's annotations (§12.5): comments may come, go and change;
    /// widgets are their fields' (`form`).
    fn annotations(&mut self, were: &[Value], are: &[Value]) -> Option<()> {
        let kept: Vec<&Value> = are.iter().filter(|a| were.contains(a)).collect();
        let gone: Vec<&Value> = were.iter().filter(|a| !are.contains(a)).collect();
        let stayed: Vec<&Value> = were.iter().filter(|a| are.contains(a)).collect();
        if kept != stayed {
            return None;
        }
        for annotation in gone {
            if !is_comment(&self.old.dictionary(annotation)?) {
                return None;
            }
            self.later.comments = true;
            if let What::Reference(number, _) = annotation.kind {
                self.explained.insert(number);
            }
        }
        for annotation in are {
            let old = were.contains(annotation);
            let number = match annotation.kind {
                What::Reference(number, _) => {
                    if !self.touched.contains(&number) || self.explained.contains(&number) {
                        continue;
                    }
                    Some(number)
                }
                _ if old => continue,
                _ => None,
            };
            let now = self.new.dictionary(annotation)?;
            // Not a comment: left to be told as something else.
            if !is_comment(&now) {
                number?;
                continue;
            }
            if old {
                let before = self.old.dictionary(annotation)?;
                if !is_comment(&before) {
                    continue;
                }
                if let Some(value) = entry(&now, "AP") {
                    self.appearance(&value.clone(), entry(&before, "AP"))?;
                }
            } else if number.is_some_and(|n| !self.added.contains(&n)) {
                continue;
            }
            self.explained.extend(number);
            self.looks(&now)?;
            self.later.comments = true;
        }
        Some(())
    }
}

/// What XMP metadata says of a document (ISO 16684-1), but for what program
/// saved it and when. `None` where it can't be read.
fn said(pdf: &Pdf<'_>, object: &Object) -> Option<BTreeSet<(String, String)>> {
    const SAVING: [&str; 10] = [
        "ModifyDate",
        "MetadataDate",
        "CreateDate",
        "Producer",
        "CreatorTool",
        "DocumentID",
        "InstanceID",
        "OriginalDocumentID",
        "History",
        "xmptk",
    ];
    let text = xml::text_of(&pdf.data(object)?, xml::ATTACHMENT)?;
    let doc = xml::parse(&text, xml::ATTACHMENT)?;
    let about = |n: &roxmltree::Node<'_, '_>| {
        !n.ancestors()
            .any(|a| a.is_element() && SAVING.contains(&a.tag_name().name()))
    };
    let mut out = BTreeSet::new();
    for node in doc.descendants().filter(about) {
        if node.is_text() {
            let value = node.text().unwrap_or_default().trim();
            let of = node.ancestors().filter(roxmltree::Node::is_element);
            let name = of
                .map(|a| a.tag_name().name())
                .collect::<Vec<_>>()
                .join("/");
            if !value.is_empty() {
                out.insert((name, value.to_owned()));
            }
        }
        for a in node.attributes().filter(|a| !SAVING.contains(&a.name())) {
            // What the statements are about: the document itself.
            if a.name() != "about" {
                out.insert((a.name().to_owned(), a.value().to_owned()));
            }
        }
    }
    Some(out)
}

/// Everything `value` leads to in `pdf`, `but` for some keys.
fn reached(pdf: &Pdf<'_>, value: &Value, but: &[&str]) -> Option<HashSet<u32>> {
    let mut out = HashSet::new();
    let mut waiting = vec![value.clone()];
    while let Some(value) = waiting.pop() {
        match value.kind {
            What::Reference(number, _) => {
                if out.insert(number) {
                    if out.len() > MAX_REACHED {
                        return None;
                    }
                    waiting.extend(pdf.object(number).map(|o| o.value));
                }
            }
            What::Array(values) => waiting.extend(values),
            What::Dictionary(entries, _) => waiting.extend(
                entries
                    .into_iter()
                    .filter(|(k, _)| !but.iter().any(|b| b.as_bytes() == k.as_slice()))
                    .map(|(_, v)| v),
            ),
            _ => {}
        }
    }
    Some(out)
}

fn signature_keys(entries: &Entries) -> bool {
    entries
        .iter()
        .all(|(k, _)| SIGNATURE_FIELD.iter().any(|a| a.as_bytes() == k.as_slice()))
}

/// A comment, which does nothing when it is clicked.
fn is_comment(entries: &Entries) -> bool {
    let comment = matches!(entry(entries, "Subtype").map(|v| &v.kind),
        Some(What::Name(name)) if COMMENTS.contains(&name.as_slice()));
    comment
        && !entries
            .iter()
            .any(|(k, _)| matches!(k.as_slice(), b"A" | b"AA" | b"FT"))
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
    fn has(&self, name: &str) -> bool {
        let among = |names: &[String]| {
            names.iter().any(|n| {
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
    fn of(pdf: &Pdf<'_>, signature: &PdfSignature) -> Self {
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
        for reference in signature
            .references
            .iter()
            .flat_map(|v| pdf.array(v).unwrap_or_default())
        {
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
        if let Some(lock) =
            field_of(pdf, signature).and_then(|field| pdf.dictionary(entry(&field, "Lock")?))
        {
            if let Some(found) = number(&lock, None) {
                level(found);
            }
            out.locked.push(Locked::read(pdf, &lock));
        }
        out
    }

    fn forbid(&self, later: Later, named: &[&String]) -> bool {
        let level = match self.level {
            Some(1) => later.signatures || later.filled || later.comments,
            Some(2) => later.comments,
            _ => false,
        };
        let locked = named
            .iter()
            .any(|name| self.locked.iter().any(|l| l.has(name)));
        level || locked || (self.level.is_some() && (later.pages || later.other))
    }
}

/// The field whose value `signature` is.
fn field_of(pdf: &Pdf<'_>, signature: &PdfSignature) -> Option<Entries> {
    let form = pdf.dictionary(entry(&pdf.catalog()?, "AcroForm")?)?;
    let mut waiting = pdf.array(entry(&form, "Fields")?)?;
    let mut looked = 0;
    while let Some(field) = waiting.pop() {
        looked += 1;
        if looked > MAX_PAGES {
            return None;
        }
        let Some(field) = pdf.dictionary(&field) else {
            continue;
        };
        let value = entry(&field, "V").and_then(|v| pdf.dictionary(v));
        if value
            .and_then(|v| Some(entry(&v, "Contents")?.end))
            .is_some_and(|end| end == signature.place)
        {
            return Some(field);
        }
        if let Some(kids) = entry(&field, "Kids").and_then(|v| pdf.array(v)) {
            waiting.extend(kids);
        }
    }
    None
}
