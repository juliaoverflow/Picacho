//! Associated Signature Containers (ASiC, ETSI EN 319 162-1): zips with
//! files and the signatures of them, XAdES or CAdES, in META-INF.
//!
//! What a signature is of is told by the files whose digests match, by the
//! names the zip has for them. Files no signature is of are named too, as a
//! container says nothing of who added them.
use super::read::{Read, integrity};
use super::xml::{self, ATTACHMENT, DSIG};
use super::xmldsig::{self, Files};
use super::{Coverage, Found, Integrity, Unchecked};
use crate::manage::smime::document;
use crate::manage::smime::evidence::{Evidence, Stamps};
use roxmltree::Document;

/// The most files a container may list, and the most they may come to
/// inflated: one, and together.
const MAX_ENTRIES: usize = 1000;
const MAX_FILE: u64 = 100 << 20;
const MAX_INFLATED: u64 = 160 << 20;
/// The most signature files and manifests read.
const MAX_SIGNATURES: usize = 16;

/// The most the digests of one container's files go over.
const MAX_WORK: usize = 1 << 30;

const ASIC: &str = "http://uri.etsi.org/02918/v1.2.1#";

/// A container's files.
struct Container(Vec<(String, Vec<u8>)>);

/// Opens a container: every file in it, or why it isn't read.
fn open(bytes: &[u8]) -> Result<Container, Unchecked> {
    use std::io::Read as _;
    let mut zip =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| Unchecked::Damaged)?;
    if zip.len() > MAX_ENTRIES {
        return Err(Unchecked::Unsupported);
    }
    // Two files of one name, or one only some programs would find, could
    // pass one for the other.
    zip.validate_header_consistency()
        .map_err(|_| Unchecked::Damaged)?;
    let mut files = Vec::new();
    let mut left = MAX_INFLATED;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|_| Unchecked::Unsupported)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(|_| Unchecked::Damaged)?.into_owned();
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
        files.push((name, data));
    }
    Ok(Container(files))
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
    /// Those in META-INF whose name, in lowercase, `is` one looked for.
    fn meta(&self, is: impl Fn(&str) -> bool) -> Vec<usize> {
        (0..self.0.len())
            .filter(|i| {
                self.0[*i]
                    .0
                    .strip_prefix("META-INF/")
                    .is_some_and(|name| is(&name.to_ascii_lowercase()))
            })
            .collect()
    }
    /// The files it is for: all but the metadata.
    fn data(&self) -> Vec<usize> {
        (0..self.0.len())
            .filter(|i| {
                let name = &self.0[*i].0;
                name != "mimetype" && !name.starts_with("META-INF/")
            })
            .collect()
    }
    /// `found`, of the files at `of`.
    fn found(&self, mut found: Found, of: &[usize]) -> Found {
        let name = |i: &usize| crate::sync::apart::clean_name(&self.0[*i].0);
        let data = self.data();
        found.of = data.iter().filter(|i| of.contains(i)).map(name).collect();
        found.leaves = data.iter().filter(|i| !of.contains(i)).map(name).collect();
        if found.integrity == Integrity::Intact {
            found.coverage = if found.of.is_empty() {
                Coverage::Unknown
            } else if found.leaves.is_empty() && found.coverage == Coverage::Whole {
                Coverage::Whole
            } else {
                Coverage::Part
            };
        }
        found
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

fn manifest(container: &Container, bytes: &[u8], work: &mut usize) -> Option<Manifest> {
    let text = xml::text_of(bytes, ATTACHMENT)?;
    let doc = xml::parse(&text, ATTACHMENT)?;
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
    for reference in xml::children(root, ASIC, "DataObjectReference") {
        let mut check = || -> Result<usize, Integrity> {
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
            *work = work
                .checked_sub(container.0[file].1.len())
                .ok_or(Integrity::Unchecked(Unchecked::Unsupported))?;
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
pub(super) fn signatures(bytes: &[u8]) -> Read {
    let container = match open(bytes) {
        Ok(container) => container,
        Err(why) => return Read::unchecked(why),
    };
    let work = &mut { MAX_WORK };
    let mut out = xades(&container, work);
    out.extend(cades(&container, work));
    out.into()
}

/// §4.3.3.2 (4) (c) and §4.4.3.2: META-INF/*signatures*.xml.
fn xades(container: &Container, work: &mut usize) -> Vec<Found> {
    let mut out = Vec::new();
    for file in container
        .meta(|name| name.contains("signatures") && name.ends_with(".xml"))
        .into_iter()
        .take(MAX_SIGNATURES)
    {
        let Some(text) = xml::text_of(&container.0[file].1, ATTACHMENT) else {
            out.push(Found::unchecked(Unchecked::Damaged));
            continue;
        };
        let Some(doc): Option<Document> = xml::parse(&text, ATTACHMENT) else {
            out.push(Found::unchecked(Unchecked::Unsupported));
            continue;
        };
        for signature in xmldsig::signatures_within(&doc, container, work) {
            let of = signature.files.clone();
            out.push(container.found(signature.into(), &of));
        }
    }
    out
}

/// §4.3.3.2 (4) (b) and §4.4.4.2: META-INF/*signature*.p7s, of the one file
/// there is or of a manifest that lists the files; and archive manifests
/// (annex A.7), whose timestamps are of all they list.
fn cades(container: &Container, work: &mut usize) -> Vec<Found> {
    let mut manifests = |archive: bool| -> Vec<(usize, Option<Manifest>)> {
        container
            .meta(|name| {
                name.ends_with(".xml")
                    && !name.contains("evidencerecord")
                    && if archive {
                        name.contains("asicarchivemanifest")
                    } else {
                        name.contains("asicmanifest")
                    }
            })
            .into_iter()
            .take(MAX_SIGNATURES)
            .map(|i| (i, manifest(container, &container.0[i].1, work)))
            .collect()
    };
    let mut evidence = Evidence::default();
    let archives: Vec<(Manifest, Option<_>)> = manifests(true)
        .into_iter()
        .filter_map(|(i, manifest)| {
            let manifest = manifest?;
            let token = &container.0[manifest.signed_by].1;
            let read = manifest
                .whole
                .ok()
                .and_then(|()| document::timestamp(token, &container.0[i].1));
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
        let Some(signers) = document::signers(&container.0[file].1, Some(signed)) else {
            return vec![Found::unchecked(Unchecked::Damaged)];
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
            container.found(found, of)
        });
        each.collect()
    };
    let mut out = Vec::new();
    let mut listed = false;
    for (i, manifest) in manifests(false) {
        listed = true;
        let Some(manifest) = manifest else {
            out.push(Found::unchecked(Unchecked::Damaged));
            continue;
        };
        // One signed by a timestamp alone has no signer.
        if container.0[manifest.signed_by].0.ends_with(".p7s") {
            out.extend(signed(
                manifest.signed_by,
                &container.0[i].1,
                &manifest.of,
                manifest.whole,
            ));
        }
    }
    if !listed
        && let [data] = container.data().as_slice()
        && let Some(file) = container.find("META-INF/signature.p7s")
    {
        out.extend(signed(file, &container.0[*data].1, &[*data], Ok(())));
    }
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
