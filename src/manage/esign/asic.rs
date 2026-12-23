//! Associated Signature Containers (ASiC, ETSI EN 319 162-1): zips with
//! files and the signatures of them, XAdES or CAdES, in META-INF.
//!
//! What a signature is of is told by the files whose digests match, by the
//! names the zip has for them. Files no signature is of are named too, as a
//! container says nothing of who added them.
use super::names::FileNames;
use super::read::{Read, integrity};
use super::xml::{self, ATTACHMENT, DSIG};
use super::xmldsig::{self, Files};
use super::{Coverage, Found, Integrity, Unchecked};
use crate::manage::smime::budget::Budget;
use crate::manage::smime::document;
use crate::manage::smime::evidence::{Evidence, Stamps};
use roxmltree::Document;
use std::collections::HashSet;
use std::sync::Arc;

/// The most files a container may list, and the most they may come to
/// inflated: one, and together.
const MAX_ENTRIES: usize = 1000;
/// The longest name, folders and all.
const MAX_NAME: usize = 1024;
const MAX_FILE: u64 = 100 << 20;
const MAX_INFLATED: u64 = 160 << 20;
/// The most signature files and manifests a container may have, of a kind.
const MAX_SIGNATURES: usize = 16;

const ASIC: &str = "http://uri.etsi.org/02918/v1.2.1#";

/// A container's files.
struct Container(Vec<(String, Vec<u8>)>);

/// Whether a file's name is one it can be told apart by, wherever it is
/// unpacked: no way out of its folder, or to the same place as another.
fn plain(name: &str) -> bool {
    name.len() <= MAX_NAME
        && !name.contains(['\\', ':'])
        && !name.chars().any(char::is_control)
        && name
            .trim_end_matches('/')
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
}

/// Opens a container: every file in it, or why it isn't read.
fn open(bytes: &[u8], budget: &Budget) -> Result<Container, Unchecked> {
    use std::io::Read as _;
    // The zip's own list of files is read whole before its length is known.
    // One inside another file in it counts too.
    let listed = memchr::memmem::find_iter(bytes, b"PK\x01\x02");
    if listed.take(20 * MAX_ENTRIES + 1).count() > 20 * MAX_ENTRIES {
        return Err(Unchecked::Unsupported);
    }
    let mut zip =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| Unchecked::Damaged)?;
    if zip.len() > MAX_ENTRIES {
        return Err(Unchecked::Unsupported);
    }
    // Two files of one name, or one only some programs would find, could
    // pass one for the other.
    zip.validate_header_consistency()
        .map_err(|_| Unchecked::Damaged)?;
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut folders = Vec::new();
    let mut shown = HashSet::new();
    let mut left = MAX_INFLATED;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|_| Unchecked::Unsupported)?;
        let name = entry.name().map_err(|_| Unchecked::Damaged)?.into_owned();
        if !plain(&name) {
            return Err(Unchecked::Damaged);
        }
        if name.ends_with('/') {
            // A folder has nothing in it itself.
            if entry.size() > 0 || entry.compressed_size() > 2 {
                return Err(Unchecked::Damaged);
            }
            folders.push(name);
            continue;
        }
        // Two that show, or are kept, under one name can't be told apart.
        if !shown.insert(crate::manage::impersonation::file_name(&name).look) {
            return Err(Unchecked::Damaged);
        }
        let most = left.min(MAX_FILE);
        let mut data = Vec::new();
        entry
            .take(most + 1)
            .read_to_end(&mut data)
            .map_err(|_| Unchecked::Damaged)?;
        if data.len() as u64 > most {
            return Err(Unchecked::Unsupported);
        }
        left -= data.len() as u64;
        // The name is kept again as it is shown.
        budget
            .hold(data.len() + 4 * name.len())
            .and_then(|()| budget.read(data.len()))
            .ok_or(Unchecked::TooMuch)?;
        files.push((name, data));
    }
    // One with no file in it is something of its own: its name.
    folders.retain(|folder| !files.iter().any(|(name, _)| name.starts_with(folder)));
    files.extend(folders.into_iter().map(|name| (name, Vec::new())));
    Ok(Container(files))
}

/// What a file in META-INF is for (EN 319 162-1 §4.3.3, §4.4.3, §4.4.4 and
/// annex A), by its name in lowercase.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Meta {
    /// XAdES signatures.
    Signatures,
    /// A CAdES signature.
    Signature,
    /// An ASiCManifest, and one with a timestamp of others.
    Manifest,
    Archive,
    /// Timestamps, evidence records, and the lists other kinds of zip have.
    Other,
}

impl Meta {
    fn of(name: &str) -> Option<Self> {
        let (stem, extension) = name.rsplit_once('.')?;
        let has = |what: &str| stem.contains(what);
        match extension {
            _ if name.contains('/') => None,
            "xml" if matches!(stem, "manifest" | "container") => Some(Self::Other),
            "xml" | "ers" if has("evidencerecord") => Some(Self::Other),
            "xml" if has("asicarchivemanifest") => Some(Self::Archive),
            "xml" if has("asicmanifest") => Some(Self::Manifest),
            "xml" if has("signatures") => Some(Self::Signatures),
            "p7s" if has("signature") => Some(Self::Signature),
            "tst" if has("timestamp") => Some(Self::Other),
            _ => None,
        }
    }
}

impl Container {
    fn find(&self, name: &str) -> Option<usize> {
        self.0.iter().position(|(n, _)| n == name)
    }
    /// The file a URI names (annex A.6): relative to the root, wherever it
    /// is written.
    fn at(&self, uri: &str) -> Option<usize> {
        let path = percent_encoding::percent_decode_str(uri)
            .decode_utf8()
            .ok()?;
        let path = path.strip_prefix('/').unwrap_or(&path);
        let path = path.strip_prefix("./").unwrap_or(path);
        // One whose name was written as it is, percent signs and all.
        self.find(path).or_else(|| self.find(uri))
    }
    /// The kind of metadata file `i` is, where it is one.
    fn meta(&self, i: usize) -> Option<Meta> {
        let (name, data) = &self.0[i];
        if name == "mimetype" {
            // More than a type's name could be read as something else.
            let kind = data.starts_with(b"application/") && data.len() < 64;
            return (kind && data.iter().all(u8::is_ascii_graphic)).then_some(Meta::Other);
        }
        Meta::of(&name.strip_prefix("META-INF/")?.to_ascii_lowercase())
    }
    /// The files of this kind.
    fn of_kind(&self, kind: Meta) -> Vec<usize> {
        (0..self.0.len())
            .filter(|i| self.meta(*i) == Some(kind))
            .collect()
    }
    /// The files it is for: all but the metadata.
    fn data(&self) -> Vec<usize> {
        (0..self.0.len())
            .filter(|i| self.meta(*i).is_none())
            .collect()
    }
}

/// What is said of the files in a container, the same for each signature.
struct Told {
    names: Arc<[String]>,
    /// Which are the files it is for.
    data: Vec<bool>,
    /// Those in META-INF that aren't what their names say.
    loose: Vec<usize>,
}

impl Told {
    /// `found`, of the files at `of`.
    fn found(&self, mut found: Found, of: &[usize], budget: &Budget) -> Option<Found> {
        budget.hold(4 * self.names.len())?;
        let mut signed = vec![false; self.names.len()];
        for i in budget.each(of) {
            signed[*i] = self.data[*i];
        }
        let which = |is: &dyn Fn(usize) -> bool| (0..signed.len()).filter(|i| is(*i)).collect();
        let of: Vec<usize> = which(&|i| signed[i]);
        let mut leaves: Vec<usize> = which(&|i| self.data[i] && !signed[i]);
        leaves.extend(&self.loose);
        if found.integrity == Integrity::Intact {
            found.coverage = if of.is_empty() {
                Coverage::Unknown
            } else if leaves.is_empty() && found.coverage == Coverage::Whole {
                Coverage::Whole
            } else {
                Coverage::Part
            };
        }
        found.of = FileNames::of(&self.names, of);
        found.leaves = FileNames::of(&self.names, leaves);
        Some(found)
    }
}

impl Files for Container {
    fn named(&self, uri: Option<&str>) -> Option<(usize, &[u8])> {
        let file = match uri {
            Some(uri) => self.at(uri)?,
            // §4.3.3.2 (4) (c): the one there is.
            None => match self.data().as_slice() {
                [only] => *only,
                _ => return None,
            },
        };
        Some((file, &self.0[file].1))
    }
}

/// An ASiCManifest (annex A.4): the signature or timestamp file it is
/// signed by, and the files whose digests in it match.
struct Manifest {
    signed_by: usize,
    of: Vec<usize>,
    /// Every one of them matched.
    whole: Result<(), Integrity>,
}

fn manifest(container: &Container, bytes: &[u8], budget: &Budget) -> Option<Manifest> {
    let text = xml::text_of(bytes, ATTACHMENT)?;
    let doc = xml::parse(&text, ATTACHMENT, budget)?;
    let root = doc.root_element();
    if !root.has_tag_name((ASIC, "ASiCManifest")) {
        return None;
    }
    let signed_by = xml::child(root, ASIC, "SigReference")?.attribute("URI")?;
    let mut out = Manifest {
        signed_by: container.at(signed_by)?,
        of: Vec::new(),
        whole: Ok(()),
    };
    let references = || xml::children(root, ASIC, "DataObjectReference");
    if references().nth(MAX_ENTRIES).is_some() {
        out.whole = Err(Integrity::Unchecked(Unchecked::Unsupported));
    }
    for reference in budget.each(references()).take(MAX_ENTRIES) {
        let check = || -> Result<usize, Integrity> {
            let damaged = Integrity::Unchecked(Unchecked::Damaged);
            let uri = reference.attribute("URI").ok_or(damaged)?;
            let file = container
                .at(uri)
                .ok_or(Integrity::Unchecked(Unchecked::OtherFiles))?;
            let method = xml::child(reference, DSIG, "DigestMethod")
                .and_then(|n| n.attribute("Algorithm"))
                .ok_or(damaged)?;
            let expected = xml::child(reference, DSIG, "DigestValue")
                .and_then(xml::base64)
                .ok_or(damaged)?;
            let digest = xmldsig::digest_of(method)?;
            // One file can be listed any number of times.
            budget
                .read(container.0[file].1.len())
                .ok_or(Integrity::Unchecked(Unchecked::TooMuch))?;
            let found = openssl::hash::hash(digest, &container.0[file].1).map_err(|_| damaged)?;
            (*found == *expected)
                .then_some(file)
                .ok_or(Integrity::Altered)
        };
        match check() {
            Ok(file) => out.of.push(file),
            Err(why) => out.whole = out.whole.and(Err(why)),
        }
    }
    (out.whole.is_err() || !out.of.is_empty()).then_some(out)
}

/// The signatures in a container.
pub(super) fn signatures(bytes: &[u8], budget: &Budget) -> Read {
    let container = match open(bytes, budget) {
        Ok(container) => container,
        Err(why) => return Read::unchecked(why),
    };
    // One left out would go unmentioned.
    for kind in [
        Meta::Signatures,
        Meta::Signature,
        Meta::Manifest,
        Meta::Archive,
    ] {
        if container.of_kind(kind).len() > MAX_SIGNATURES {
            return Read::unchecked(Unchecked::Unsupported);
        }
    }
    let mut known = HashSet::new();
    let mut out = xades(&container, &mut known, budget);
    out.extend(cades(&container, &mut known, budget));
    let files = 0..container.0.len();
    let told = Told {
        names: container
            .0
            .iter()
            .map(|(name, _)| crate::sync::apart::clean_name(name))
            .collect(),
        data: files.clone().map(|i| container.meta(i).is_none()).collect(),
        loose: files
            .filter(|i| container.meta(*i).is_some() && !known.contains(i))
            .filter(|i| container.0[*i].0 != "mimetype" && !container.lists(*i, budget))
            .collect(),
    };
    out.into_iter()
        .map_while(|(found, of)| told.found(found, &of, budget))
        .collect::<Vec<Found>>()
        .into()
}

impl Container {
    /// Whether file `i` is META-INF/manifest.xml as OpenDocument has it
    /// (part 3, §3): the files there are and their types, and nothing else
    /// anyone could read.
    fn lists(&self, i: usize, budget: &Budget) -> bool {
        const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
        let (name, data) = &self.0[i];
        if name != "META-INF/manifest.xml" {
            return false;
        }
        // Each file, and the folders it is in.
        let mut there: HashSet<&str> = HashSet::from(["/"]);
        for (name, _) in &self.0 {
            for (at, _) in name.match_indices('/') {
                if budget.read(at).is_none() {
                    return false;
                }
                there.insert(&name[..=at]);
            }
            there.insert(name);
        }
        let read = || {
            let text = xml::text_of(data, ATTACHMENT)?;
            let doc = xml::parse(&text, ATTACHMENT, budget)?;
            let kind = |c: char| c.is_ascii_alphanumeric() || "/.+-_".contains(c);
            let plain = |n: roxmltree::Node<'_, '_>| {
                let entry = n.has_tag_name((MANIFEST, "file-entry"));
                n.is_root()
                    || n.is_comment()
                    || (n.is_text() && n.text().is_none_or(|t| t.trim().is_empty()))
                    || ((entry || n.has_tag_name((MANIFEST, "manifest")))
                        && n.attributes().all(|a| match a.name() {
                            "media-type" => entry && a.value().chars().all(kind),
                            "full-path" => entry && there.contains(a.value()),
                            "version" => a.value().chars().all(|c| matches!(c, '0'..='9' | '.')),
                            _ => false,
                        }))
            };
            Some(budget.each(doc.descendants()).all(plain))
        };
        read().unwrap_or(false)
    }
}

/// A signature, and the files it is of.
type Signed = (Found, Vec<usize>);

/// §4.3.3.2 (4) (c) and §4.4.3.2: META-INF/*signatures*.xml.
fn xades(container: &Container, known: &mut HashSet<usize>, budget: &Budget) -> Vec<Signed> {
    let mut out = Vec::new();
    for file in container.of_kind(Meta::Signatures) {
        let Some(text) = xml::text_of(&container.0[file].1, ATTACHMENT) else {
            out.push((Found::unchecked(Unchecked::Damaged), Vec::new()));
            continue;
        };
        let Some(doc): Option<Document> = xml::parse(&text, ATTACHMENT, budget) else {
            out.push((Found::unchecked(Unchecked::Unsupported), Vec::new()));
            continue;
        };
        let signatures = xmldsig::signatures(&doc, container, budget);
        // Nothing but signatures that match: what else there is in it could
        // be read as part of the container.
        let clean = |s: &xmldsig::XmlSignature| {
            s.integrity == Integrity::Intact && s.coverage == Coverage::Whole
        };
        if !signatures.is_empty() && signatures.iter().all(clean) {
            known.insert(file);
        }
        for signature in signatures {
            let of = signature.files.clone();
            out.push((signature.into(), of));
        }
    }
    out
}

/// Whether there are signatures, and all match: only then is what holds
/// them accounted for.
fn match_all(signed: &[Signed]) -> bool {
    let intact = |(found, _): &Signed| found.integrity == Integrity::Intact;
    !signed.is_empty() && signed.iter().all(intact)
}

/// §4.3.3.2 (4) (b) and §4.4.4.2: META-INF/*signature*.p7s, of the one file
/// there is or of a manifest that lists the files; and archive manifests
/// (annex A.7), whose timestamps are of all they list.
fn cades(container: &Container, known: &mut HashSet<usize>, budget: &Budget) -> Vec<Signed> {
    let manifests = |kind: Meta| -> Vec<(usize, Option<Manifest>)> {
        container
            .of_kind(kind)
            .into_iter()
            .map(|i| (i, manifest(container, &container.0[i].1, budget)))
            .collect()
    };
    let mut evidence = Evidence::default();
    let archives: Vec<(Manifest, Option<_>)> = manifests(Meta::Archive)
        .into_iter()
        .filter_map(|(i, manifest)| {
            let manifest = manifest?;
            let token = &container.0[manifest.signed_by].1;
            let read = manifest
                .whole
                .ok()
                .and_then(|()| document::timestamp(token, &container.0[i].1, budget));
            if read.is_some() {
                known.extend([i, manifest.signed_by]);
            }
            Some((manifest, read))
        })
        .collect();
    let within = |file: usize| -> Stamps {
        archives
            .iter()
            .enumerate()
            .filter(|(_, (manifest, read))| read.is_some() && manifest.of.contains(&file))
            .map(|(bit, _)| 1 << bit)
            .sum()
    };
    for (manifest, read) in &archives {
        evidence.stamp(read.clone(), within(manifest.signed_by));
    }

    let signed = |file: usize, signed: &[u8], of: &[usize], whole: Result<(), Integrity>| {
        let Some(signers) = document::signers(&container.0[file].1, Some(signed), budget) else {
            return vec![(Found::unchecked(Unchecked::Damaged), Vec::new())];
        };
        let within = within(file);
        let each = signers.into_iter().map(|signer| {
            let mut found = Found::of_cms(signer, evidence.clone(), within);
            if found.integrity == Integrity::Intact
                && let Err(why) = whole
            {
                found = Found {
                    integrity: why,
                    ..Found::unchecked(Unchecked::Damaged)
                };
            }
            (found, of.to_vec())
        });
        each.collect::<Vec<Signed>>()
    };
    let mut out = Vec::new();
    let mut listed = false;
    let mut signatures = container.of_kind(Meta::Signature);
    for (i, manifest) in manifests(Meta::Manifest) {
        listed = true;
        let Some(manifest) = manifest else {
            out.push((Found::unchecked(Unchecked::Damaged), Vec::new()));
            continue;
        };
        // One signed by a timestamp alone has no signer.
        if container.meta(manifest.signed_by) == Some(Meta::Signature) {
            signatures.retain(|i| *i != manifest.signed_by);
            let by = signed(
                manifest.signed_by,
                &container.0[i].1,
                &manifest.of,
                manifest.whole,
            );
            if match_all(&by) {
                known.extend([i, manifest.signed_by]);
            }
            out.extend(by);
        }
    }
    if !listed
        && let [data] = container.data().as_slice()
        && let Some(file) = container.find("META-INF/signature.p7s")
    {
        signatures.retain(|i| *i != file);
        let by = signed(file, &container.0[*data].1, &[*data], Ok(()));
        if match_all(&by) {
            known.insert(file);
        }
        out.extend(by);
    }
    // Those nothing says what they are of.
    out.extend(
        signatures
            .iter()
            .map(|_| (Found::unchecked(Unchecked::OtherFiles), Vec::new())),
    );
    out
}

impl Found {
    /// A CMS signature, with timestamps of the file it is in: `shared` has
    /// them, `within` says which.
    pub(super) fn of_cms(signer: document::Signed, shared: Evidence, within: Stamps) -> Self {
        let integrity = integrity(signer.outcome);
        let mut evidence = shared;
        evidence.absorb(signer.evidence, within);
        evidence.signature |= within;
        Self {
            integrity,
            coverage: match integrity {
                Integrity::Intact => Coverage::Whole,
                _ => Coverage::Unknown,
            },
            certificate: signer.certificate,
            claimed: signer.claimed,
            evidence,
            ..Self::unchecked(Unchecked::Damaged)
        }
    }
}
