//! Files made to crash whoever opens them, to fill the memory or to keep a
//! processor busy. Each is read in a process of its own with limits, as
//! neither a stack that overflows nor memory that runs out can be caught.
use super::testing::*;
use crate::manage::smime::testing::{Kind, Party};
use std::io::Write as _;
use std::process::Command;

/// 1 June 2026.
const NOW: i64 = 1_780_315_200;
const CASE: &str = "PICACHO_HOSTILE_CASE";
/// The most memory (KB) reading a file may take beside the file, and the
/// most a case's process may ask for, and the longest it may take:
/// unoptimized code and a busy machine take their time.
const MEMORY: u64 = 600_000;
const ADDRESSES: u64 = 5_000_000;
const SECONDS: u64 = 50;

/// A file by its name, and what it is.
type Case = (&'static str, fn() -> (&'static str, Vec<u8>));

const CASES: &[Case] = &[
    ("lengths-in-a-circle", || ("a.pdf", circle(&plain()))),
    ("lengths-in-a-circle-signed", || {
        ("a.pdf", circle(&agreement(&[])))
    }),
    ("object-stream", || ("a.pdf", crowded(&plain()))),
    ("object-stream-signed", || {
        ("a.pdf", crowded(&agreement(&[])))
    }),
    ("sections", || ("a.pdf", sections(&plain()))),
    ("sections-signed", || ("a.pdf", sections(&agreement(&[])))),
    ("fields", || ("a.pdf", fields())),
    ("annotations", || ("a.pdf", annotations())),
    ("includes", || ("a.xml", includes())),
    ("manifests", || ("a.xml", manifests())),
    ("references", || ("a.xml", references())),
    ("directory", || ("a.asice", directory())),
    ("index", || {
        ("a.asics", container(&ana().crowded(CONTRACT, 200_000)))
    }),
    ("elements", || ("a.p7m", elements())),
    ("same-list", || ("a.pdf", same_list())),
    ("same-place", || ("a.pdf", same_place())),
    ("long-names", || ("a.pdf", long_names())),
    ("inherited", || ("a.xml", inherited())),
    ("written-out", || ("a.xml", written_out())),
    ("reference-lists", || ("a.pdf", reference_lists())),
    ("trailers", || ("a.pdf", trailers())),
    ("texts", || ("a.xml", texts())),
    ("listing", || ("a.asics", listing())),
    ("hidden-depth", || ("a.xml", hidden_depth())),
    ("prefixes", || ("a.asice", prefixes())),
    ("same-names", || ("a.asice", same_names())),
    ("contents", || ("a.pdf", contents())),
];

/// Reads one case; does nothing unless `each_is_read_within_its_limits`
/// started it.
#[test]
#[cfg(target_os = "linux")]
#[ignore = "run by each_is_read_within_its_limits"]
fn one_case() {
    let Ok(name) = std::env::var(CASE) else {
        return;
    };
    let (_, make) = CASES.iter().find(|(n, _)| *n == name).unwrap();
    let (file, bytes) = make();
    let world = World::new(&[], &[]);
    // The most used until now is forgotten (proc_pid_clear_refs(5)).
    crate::sys::fs::write("/proc/self/clear_refs", "5").unwrap();
    let before = status("VmRSS:");
    let started = web_time::Instant::now();
    let report = world.look(file, &bytes, NOW);
    let took = started.elapsed();
    let used = status("VmHWM:").saturating_sub(before);
    println!(
        "took {} ms, {} MB: {:?}",
        took.as_millis(),
        used / 1000,
        report.map(|r| r
            .signatures
            .iter()
            .map(|s| (s.integrity, s.coverage))
            .collect::<Vec<_>>())
    );
    assert!(used < MEMORY, "{used} KB");
}

/// A line of what Linux says of this process, in KB.
fn status(name: &str) -> u64 {
    let status = crate::sys::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|l| l.starts_with(name)).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

/// `name`, a test here, as the test runner knows it.
fn path(name: &str) -> String {
    let (_, module) = module_path!().split_once("::").unwrap();
    format!("{module}::{name}")
}

#[test]
#[cfg(target_os = "linux")]
fn each_is_read_within_its_limits() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let mut failed = Vec::new();
    for (name, _) in CASES.iter().filter(|(n, _)| n.contains(&only)) {
        let output = Command::new("timeout")
            .arg(SECONDS.to_string())
            .args([
                "sh",
                "-c",
                "ulimit -v $0; exec \"$@\"",
                &ADDRESSES.to_string(),
            ])
            .arg(std::env::current_exe().unwrap())
            .args([&path("one_case"), "--exact", "--ignored", "--nocapture"])
            .env(CASE, name)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        let took = text.lines().find(|l| l.contains("took "));
        println!("{name}: {:?} {took:?}", output.status);
        if !output.status.success() || took.is_none() {
            let error = String::from_utf8_lossy(&output.stderr).into_owned();
            failed.push(format!("{name}: {:?} {error}", output.status));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

fn ana() -> Party {
    Party::new("Ana", None, &Kind::default())
}

fn plain() -> Vec<u8> {
    pdf(&[object(1, "<</Type/Catalog>>")], "")
}

fn agreement(more: &[(u32, &str)]) -> Vec<u8> {
    pdf_agreement(&ana(), more)
}

fn deflated(data: &[u8]) -> Vec<u8> {
    let mut out = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    out.write_all(data).unwrap();
    out.finish().unwrap()
}

pub(super) fn stream(entries: &str, data: &[u8]) -> Vec<u8> {
    let data = deflated(data);
    let mut out = format!(
        "<<{entries}/Filter/FlateDecode/Length {}>>stream\n",
        data.len()
    )
    .into_bytes();
    out.extend(data);
    out.extend(b"\nendstream");
    out
}

/// Two streams, each as long as the other says.
fn circle(file: &[u8]) -> Vec<u8> {
    pdf_more(
        file,
        &[
            object(1, "<</Length 2 0 R>>stream\nx\nendstream"),
            object(2, "<</Length 1 0 R>>stream\nx\nendstream"),
        ],
        "",
    )
}

/// `file` with a cross-reference stream of this data at its end.
pub(super) fn listed(
    file: &[u8],
    objects: &[(u32, Vec<u8>)],
    entries: &str,
    rows: &[u8],
) -> Vec<u8> {
    let mut out = file.to_vec();
    for (number, object) in objects {
        out.extend(format!("{number} 0 obj").bytes());
        out.extend(object);
        out.extend(b"\nendobj\n");
    }
    let at = out.len();
    out.extend(b"99 0 obj");
    out.extend(stream(&format!("/Type/XRef/Root 1 0 R{entries}"), rows));
    out.extend(format!("\nendobj\nstartxref\n{at}\n%%EOF\n").bytes());
    out
}

/// A catalog in an object stream that lists millions, all one large array.
fn crowded(file: &[u8]) -> Vec<u8> {
    let count = 2_000_000;
    let index = "1 0 ".repeat(count);
    let mut data = index.clone().into_bytes();
    data.extend(format!("[{}]", "0 ".repeat(199_000)).bytes());
    let held = stream(
        &format!("/Type/ObjStm/N {count}/First {}", index.len()),
        &data,
    );
    // Object 1 is the first in stream 98.
    let mut rows = vec![2, 0, 0, 0, 98, 0];
    rows.extend([1u8]);
    rows.extend((file.len() as u32).to_be_bytes());
    rows.extend([0]);
    listed(file, &[(98, held)], "/W[1 4 1]/Index[1 1 98 1]", &rows)
}

/// A cross-reference stream of nearly a hundred million rows of one byte.
fn sections(file: &[u8]) -> Vec<u8> {
    let rows = 96_000_000;
    listed(
        file,
        &[],
        &format!("/W[0 1 0]/Index[0 {rows}]"),
        &vec![0; rows],
    )
}

/// Fields under fields, each named a thousand times by the one above it.
fn fields() -> Vec<u8> {
    let mut more: Vec<(u32, String)> = vec![(5, "<</Fields[6 0 R 100 0 R]/SigFlags 3>>".into())];
    for i in 100..130 {
        let kids = format!("{} 0 R ", i + 1).repeat(1000);
        more.push((i, format!("<</FT/Tx/T(a)/Kids[{kids}]>>")));
    }
    more.push((130, "<</FT/Tx/T(a)>>".into()));
    let more: Vec<(u32, &str)> = more.iter().map(|(n, o)| (*n, o.as_str())).collect();
    pdf_more(
        &agreement(&more),
        &[object(130, "<</FT/Tx/T(a)/V(b)>>")],
        "",
    )
}

/// Two long lists of a page's annotations, with nothing in common.
fn annotations() -> Vec<u8> {
    let page = |first: usize| {
        let list: String = (0..190_000)
            .map(|i| format!("{} 0 R ", first + i))
            .collect();
        format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 4 0 R/Annots[{list}]>>")
    };
    let file = agreement(&[(3, &page(1000))]);
    pdf_more(&file, &[object(3, &page(500_000))], "")
}

/// An archive timestamp that names what it is of half a million times.
fn includes() -> Vec<u8> {
    let ana = ana();
    let file = xades(&ana, &[&ana.certificate]);
    let property = format!(
        "<xades:CertificateValues Id=\"values\"/><x141:ArchiveTimeStamp xmlns:x141=\"http://uri.etsi.org/01903/v1.4.1#\">{}</x141:ArchiveTimeStamp>",
        "<xades:Include URI=\"#values\"/>".repeat(400_000)
    );
    with_property(&file, &property).into_bytes()
}

/// Manifests by the hundred thousand, deep in the signature, which signs
/// many things.
fn manifests() -> Vec<u8> {
    let ana = ana();
    let depth = 90;
    let file = agreement_xml(&ana);
    let object = format!(
        "<ds:Object>{}{}{}</ds:Object></ds:Signature>",
        "<a>".repeat(depth),
        "<ds:Manifest/>".repeat(400_000),
        "</a>".repeat(depth)
    );
    file.replacen("</ds:Signature>", &object, 1).into_bytes()
}

/// Signatures nobody made, whose references each look through the whole
/// document for an id.
fn references() -> Vec<u8> {
    let ana = ana();
    let file = agreement_xml(&ana);
    let from = file.find("<ds:Signature").unwrap();
    let to = file.rfind("</Agreement>").unwrap();
    let one = file[from..to].to_owned();
    let many = one.repeat(16);
    let filler = "<b i='1' j='2' k='3'/>".repeat(300_000);
    file.replacen(&one, &format!("{filler}{many}"), 1)
        .into_bytes()
}

fn agreement_xml(who: &Party) -> String {
    super::testing::agreement(who, &[&who.certificate])
}

const CONTRACT: &[u8] = b"The rent is 100.";

/// A container with the contract and this signature of it.
fn container(signature: &[u8]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in [
        ("Contract.txt", CONTRACT),
        ("META-INF/signature.p7s", signature),
    ] {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// A CMS file of thirty million elements of two bytes, each many times
/// that once OpenSSL has read it, in the length BER leaves open.
fn elements() -> Vec<u8> {
    let mut out = b"\x30\x80\x06\x09\x2a\x86\x48\x86\xf7\x0d\x01\x07\x02\xa0\x80\x30\x80\x02\x01\x01\x31\x00\x30\x80\x06\x09\x2a\x86\x48\x86\xf7\x0d\x01\x07\x01\x00\x00\xa0\x80".to_vec();
    out.extend(b"\xa1\x80".iter());
    out.extend([5, 0].repeat(30_000_000));
    out.extend([0; 12]);
    out
}

/// Validation data in which hundreds of entries are one long list.
fn same_list() -> Vec<u8> {
    let list = format!("[{}]", "9 0 R ".repeat(190_000));
    let entries: String = (0..500)
        .map(|i| format!("/K{i}<</Cert 12 0 R/CRL 12 0 R/OCSP 12 0 R>>"))
        .collect();
    pdf_more(
        &agreement(&[]),
        &[
            object(
                1,
                "<</Type/Catalog/Pages 2 0 R/AcroForm 5 0 R/DSS<</VRI 11 0 R>>>>",
            ),
            object(9, "<</Length 1>>stream\nx\nendstream"),
            object(11, &format!("<<{entries}>>")),
            object(12, &list),
        ],
        "",
    )
}

/// Half a million objects, all in one place after ten megabytes of nothing.
fn same_place() -> Vec<u8> {
    let count = 500_000;
    let list: String = (0..190_000).map(|i| format!("{} 0 R ", i + 100)).collect();
    let mut file = pdf_more(&agreement(&[]), &[object(9, &format!("[{list}]"))], "");
    let at = file.len() as u32;
    file.extend(vec![b' '; 10 << 20]);
    let mut rows = Vec::new();
    for _ in 0..count {
        rows.push(1);
        rows.extend(at.to_be_bytes());
        rows.push(0);
    }
    let previous = memchr::memmem::rfind(&file, b"xref\n").unwrap();
    listed(
        &file,
        &[],
        &format!("/W[1 4 1]/Index[100 {count}]/Prev {previous}"),
        &rows,
    )
}

/// Fields one under the other, each with a long name of its own.
fn long_names() -> Vec<u8> {
    let count = 2_000;
    let name = "n".repeat(20_000);
    let mut more = vec![(5, "<</Fields[6 0 R 100 0 R]/SigFlags 3>>".to_owned())];
    for i in 100..100 + count {
        more.push((i, format!("<</FT/Tx/T({name})/Kids[{} 0 R]>>", i + 1)));
    }
    more.push((100 + count, "<</FT/Tx/T(a)>>".into()));
    let more: Vec<(u32, &str)> = more.iter().map(|(n, o)| (*n, o.as_str())).collect();
    pdf_more(
        &agreement(&more),
        &[object(100 + count, "<</FT/Tx/T(a)/V(b)>>")],
        "",
    )
}

/// A signature nobody made, in elements with a hundred thousand `xml:`
/// attributes between them, which all count for what it signs.
fn inherited() -> Vec<u8> {
    let long = "n".repeat(240);
    let mut text = String::new();
    for depth in 0..90 {
        text += "<a";
        for i in 0..500 {
            text += &format!(" xml:{long}{depth:03}{i:03}=\"\"");
        }
        text += ">";
    }
    let file = agreement_xml(&ana()).replace(
        "http://www.w3.org/2001/10/xml-exc-c14n#",
        "http://www.w3.org/TR/2001/REC-xml-c14n-20010315",
    );
    text += &file;
    text += &"</a>".repeat(90);
    text.into_bytes()
}

/// A signature nobody made, whose SignedInfo writes a namespace's name of a
/// kilobyte three hundred thousand times.
fn written_out() -> Vec<u8> {
    let file = agreement_xml(&ana());
    let root = format!("<Agreement xmlns:a=\"urn:{}\">", "n".repeat(1_000));
    let end = format!("{}</ds:SignedInfo>", "<a:b/>".repeat(300_000));
    file.replacen("<Agreement>", &root, 1)
        .replacen("</ds:SignedInfo>", &end, 1)
        .into_bytes()
}

/// Signatures nobody made, each with a long list of what it refers to.
fn reference_lists() -> Vec<u8> {
    let one = format!(
        "<</Type/Sig/Filter/F/SubFilter/ETSI.CAdES.detached/ByteRange[0 1 2 3]/Contents<30>/Reference[{}]>>",
        "/".repeat(199_000)
    );
    let objects: Vec<(u32, Vec<u8>)> = (10..74).map(|i| object(i, &one)).collect();
    pdf(&objects, "")
}

/// A signed file with a hundred sections, their trailers full of names.
fn trailers() -> Vec<u8> {
    let mut file = agreement(&[]);
    let list = format!("/A[{}]", "/".repeat(199_000));
    for _ in 0..100 {
        file = pdf_more(&file, &[], &list);
    }
    file
}

/// Half a million pieces of text in one element of a signature, with
/// comments between them.
fn texts() -> Vec<u8> {
    let info = "<ds:KeyInfo Id=\"key\">";
    let name = format!(
        "{info}<ds:KeyName>{}</ds:KeyName>",
        "a<!---->".repeat(480_000)
    );
    agreement_xml(&ana()).replacen(info, &name, 1).into_bytes()
}

/// A container with a thousand files, whose list of them names the last a
/// hundred thousand times.
fn listing() -> Vec<u8> {
    const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
    let long = "n".repeat(200);
    let row = format!("<m:file-entry m:full-path=\"{long}985\" m:media-type=\"\"/>");
    let list = format!(
        "<m:manifest xmlns:m=\"{MANIFEST}\">{}</m:manifest>",
        row.repeat(120_000)
    );
    let signature = ana().detached(CONTRACT, false);
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    let mut add = |name: &str, data: &[u8]| {
        zip.start_file(name, options).unwrap();
        zip.write_all(data).unwrap();
    };
    add("META-INF/signature.p7s", &signature);
    add("META-INF/manifest.xml", list.as_bytes());
    for i in 0..990 {
        add(&format!("{long}{i:03}"), CONTRACT);
    }
    zip.finish().unwrap().into_inner()
}

/// A signature with sixty thousand elements in each other between what one
/// reader takes for a comment, and another for CDATA.
fn hidden_depth() -> Vec<u8> {
    let depth = 60_000;
    let end = format!(
        "<!--><![CDATA[-->{}{}<!--]]>--></ds:SignedInfo>",
        "<a>".repeat(depth),
        "</a>".repeat(depth)
    );
    agreement_xml(&ana())
        .replacen("</ds:SignedInfo>", &end, 1)
        .into_bytes()
}

fn zipped(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in files {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(name.as_str(), options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Files in hundreds of folders each, and metadata nothing accounts for.
fn prefixes() -> Vec<u8> {
    let mut files: Vec<(String, Vec<u8>)> = (0..700)
        .map(|i| (format!("{i:03}{}", "/a".repeat(510)), Vec::new()))
        .collect();
    files.push(("META-INF/signature.p7s".into(), b"0".to_vec()));
    files.push(("META-INF/manifest.xml".into(), b"<a/>".to_vec()));
    files.extend((0..200).map(|i| (format!("META-INF/timestamp{i}.tst"), Vec::new())));
    zipped(&files)
}

/// Hundreds of signatures nobody made, none of them of the same thousand
/// files.
fn same_names() -> Vec<u8> {
    let long = "\u{1f4c4}".repeat(250);
    let mut files: Vec<(String, Vec<u8>)> = (0..950)
        .map(|i| (format!("{long}{i:03}"), Vec::new()))
        .collect();
    let empty = "<ds:Signature/>".repeat(16);
    let signatures = format!(
        "<asic:XAdESSignatures xmlns:asic=\"http://uri.etsi.org/02918/v1.2.1#\" xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\">{empty}</asic:XAdESSignatures>"
    );
    files.extend((0..16).map(|i| {
        let name = format!("META-INF/signatures{i}.xml");
        (name, signatures.clone().into_bytes())
    }));
    zipped(&files)
}

/// One signature's three megabytes of nothing, for each of the ranges it
/// says it is of.
fn contents() -> Vec<u8> {
    let one = format!(
        "<</Type/Sig/Filter/F/SubFilter/ETSI.CAdES.detached{}/Contents<{}>>>",
        "/ByteRange[0 1 2 3]".repeat(64),
        "30".repeat(3 << 20)
    );
    pdf(&[object(10, &one)], "")
}

/// A zip that lists far more files than it has.
fn directory() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("a", options).unwrap();
    let one = zip.finish().unwrap().into_inner();
    let from = memchr::memmem::find(&one, b"PK\x01\x02").unwrap();
    let to = memchr::memmem::find(&one, b"PK\x05\x06").unwrap();
    let entries = 1_500_000u32;
    let mut out = one[..from].to_vec();
    out.extend(one[from..to].repeat(entries as usize));
    let end = out.len();
    // Zip64's end records, as the count needs more than two bytes.
    let size = (end - from) as u64;
    out.extend(b"PK\x06\x06");
    out.extend(44u64.to_le_bytes());
    out.extend([45, 0, 45, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    out.extend(u64::from(entries).to_le_bytes());
    out.extend(u64::from(entries).to_le_bytes());
    out.extend(size.to_le_bytes());
    out.extend((from as u64).to_le_bytes());
    out.extend(b"PK\x06\x07\0\0\0\0");
    out.extend((end as u64).to_le_bytes());
    out.extend([1, 0, 0, 0]);
    out.extend(b"PK\x05\x06\0\0\0\0\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\0\0");
    out
}
