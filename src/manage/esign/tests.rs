use super::trusted_list::{Journal, Signers};
use super::*;
use crate::manage::smime::revocation::FakeFetcher;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/esign/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

impl lists::Fetch for FakeFetcher {
    fn list(&self, url: &str) -> anyhow::Result<Vec<u8>> {
        self.get(url)
    }
}

/// 1 June 2026, when the fixtures say they were signed.
const SIGNED: i64 = 1_780_315_200;
const DAY: i64 = 86_400;
const CRL: &str = "http://crl.example.org/test-issuing-ca.crl";
const ROOT_CRL: &str = "http://crl.example.org/test-root.crl";
const EE: &str = "https://lists.example.org/ee.xml";

/// A folder of its own for each test, gone after.
struct Folder(std::path::PathBuf);
impl Folder {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("picacho-esign-{}", uuid::Uuid::new_v4())))
    }
    fn lists(&self) -> Lists {
        let lotl = X509::from_pem(&fixture("certs/lotl.pem")).unwrap();
        Lists::with(self.0.join("lists"), Journal::with(Signers::of([&lotl])))
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn answers(crl: &str, list: &str) -> FakeFetcher {
    FakeFetcher::with(&[
        (CRL, fixture(&format!("certs/{crl}.crl"))),
        (trusted_list::LOTL_URL, fixture("lists/lotl.xml")),
        (EE, fixture(&format!("lists/{list}.xml"))),
    ])
}

fn ask(folder: &Folder, file: &str, fetcher: Option<&FakeFetcher>, now: i64) -> Option<Report> {
    let lists = folder.lists();
    let sources = Sources {
        lists: &lists,
        lists_fetcher: fetcher.map(|f| f as _),
        crls: CrlCache {
            folder: folder.0.join("crls"),
        },
        added: None,
        fetcher: fetcher.map(|f| f as _),
        now,
    };
    examine(&fixture(file), &sources)
}

fn one(folder: &Folder, file: &str, fetcher: Option<&FakeFetcher>, now: i64) -> DocumentSignature {
    let mut report = ask(folder, file, fetcher, now).unwrap();
    assert_eq!(report.signatures.len(), 1, "{file}");
    assert_eq!(report.asked, fetcher.is_some());
    report.signatures.remove(0)
}

#[test]
fn only_signed_documents_are_reported() {
    let folder = Folder::new();
    assert!(ask(&folder, "pdf/unsigned.pdf", None, SIGNED).is_none());
    let sources = |lists| Sources {
        lists,
        lists_fetcher: None,
        crls: CrlCache {
            folder: folder.0.join("crls"),
        },
        added: None,
        fetcher: None,
        now: SIGNED,
    };
    let lists = folder.lists();
    for file in [
        &b""[..],
        b"<a/>",
        b"plain text",
        b"\xff\xfe\x00",
        b"<a xmlns=\"http://www.w3.org/2000/09/xmldsig#\"/>",
    ] {
        assert!(examine(file, &sources(&lists)).is_none());
    }
    // It says it is signed, and isn't read: said, not left out.
    let signed = String::from_utf8(fixture("xml/enveloping.xml")).unwrap();
    let hidden = signed.replacen("?>", "?><!DOCTYPE a [<!ENTITY x \"y\">]>", 1);
    assert_ne!(hidden, signed);
    let report = examine(hidden.as_bytes(), &sources(&lists)).unwrap();
    assert_eq!(
        report.signatures[0].integrity,
        Integrity::Unchecked(Unchecked::Unsupported)
    );
    assert!(may_be_signed("application/octet-stream", "Contract.PDF"));
    assert!(may_be_signed("application/vnd.x+xml", "x"));
    assert!(!may_be_signed("image/png", "a.png"));
}

/// Without asking anyone: what the file itself shows, and nothing about
/// who vouches for it or whether it is qualified.
#[test]
fn reading_mail_asks_nobody_and_says_so() {
    let folder = Folder::new();
    for file in ["pdf/pades.pdf", "xml/enveloped.xml", "xml/enveloping.xml"] {
        let s = one(&folder, file, None, SIGNED);
        assert_eq!(
            (s.integrity, s.coverage),
            (Integrity::Intact, Coverage::Whole)
        );
        assert_eq!(
            (s.signer.as_str(), s.issuer.as_str()),
            ("Ana", "Test Issuing CA")
        );
        assert_eq!(s.organization, "Picacho Tests");
        assert_eq!(s.voucher, Voucher::Nobody);
        assert_eq!(s.revocation, Revocation::NotAsked);
        assert_eq!(s.qualified, Qualified::NotAsked);
        assert_eq!(s.fault, None);
        assert!(s.claimed.is_some() && s.stamp.is_none() && !s.bad_stamp);
    }
    assert!(!folder.0.exists(), "nothing written");
}

#[test]
fn a_changed_document_names_no_signer() {
    let folder = Folder::new();
    let lists = folder.lists();
    let sources = Sources {
        lists: &lists,
        lists_fetcher: None,
        crls: CrlCache {
            folder: folder.0.join("crls"),
        },
        added: None,
        fetcher: None,
        now: SIGNED,
    };
    let mut file = fixture("pdf/pades.pdf");
    let at = memchr::memmem::find(&file, b"I agree to 100").unwrap();
    file[at + 11] = b'9';
    let report = examine(&file, &sources).unwrap();
    let s = &report.signatures[0];
    assert_eq!(
        (s.integrity, s.coverage),
        (Integrity::Altered, Coverage::Unknown)
    );
    assert!(s.signer.is_empty() && s.claimed.is_none());
    assert_eq!(s.qualified, Qualified::NotAsked);
}

/// PAdES and XAdES by pyHanko and xmlsec1, their issuer's service granted
/// on the country's list and their certificates not revoked.
#[test]
fn a_qualified_signature_is_one_with_nothing_in_doubt() {
    let folder = Folder::new();
    let good = answers("none-revoked", "ee");
    for (file, qualified) in [
        ("pdf/pades.pdf", Qualified::Signature),
        ("xml/enveloped.xml", Qualified::Signature),
        ("xml/enveloped-c14n11.xml", Qualified::Seal),
        ("xml/plain-dsig.xml", Qualified::No),
        ("pdf/pkcs7.pdf", Qualified::No),
    ] {
        let s = one(&folder, file, Some(&good), SIGNED);
        assert_eq!(s.qualified, qualified, "{file}");
        assert_eq!(s.revocation, Revocation::Good, "{file}");
        let listed = s.voucher
            == Voucher::List {
                country: "EE".into(),
                provider: "Picacho  tests".into(),
            };
        assert_eq!(listed, qualified != Qualified::No, "{file}");
    }
    // Kept: asked again without anyone to ask, the same.
    let s = one(&folder, "pdf/pades.pdf", None, SIGNED);
    assert_eq!(s.qualified, Qualified::Signature);
    // Its issuer isn't on the list, nor its certificate here.
    let s = one(&folder, "xml/stranger.xml", Some(&good), SIGNED);
    assert_eq!(s.qualified, Qualified::Unknown(Doubt::List));
    assert!(matches!(s.revocation, Revocation::Unknown(_)));
}

#[test]
fn doubt_about_anything_is_never_qualified() {
    let pades =
        |fetcher: &FakeFetcher, now| one(&Folder::new(), "pdf/pades.pdf", Some(fetcher), now);
    let revoked = pades(&answers("ana-revoked", "ee"), SIGNED);
    assert_eq!(revoked.revocation, Revocation::Revoked);
    assert_eq!(revoked.qualified, Qualified::Unknown(Doubt::Revocation));

    let mut silent = answers("none-revoked", "ee");
    silent.answers.remove(CRL);
    let s = pades(&silent, SIGNED);
    assert!(matches!(s.revocation, Revocation::Unknown(_)));
    assert_eq!(s.qualified, Qualified::Unknown(Doubt::Revocation));

    for list in ["ee-wrong-signer", "ee-expired"] {
        let s = pades(&answers("none-revoked", list), SIGNED);
        assert_eq!(s.qualified, Qualified::Unknown(Doubt::NoList), "{list}");
        assert_eq!(s.voucher, Voucher::Nobody);
    }
    let withdrawn = pades(&answers("none-revoked", "ee-withdrawn"), SIGNED);
    assert!(matches!(
        withdrawn.qualified,
        Qualified::No | Qualified::Unknown(Doubt::List)
    ));
    assert_eq!(withdrawn.voucher, Voucher::Nobody);
    let offline = FakeFetcher::with(&[]);
    let s = pades(&offline, SIGNED);
    assert_eq!(s.qualified, Qualified::Unknown(Doubt::NoList));
}

/// Once the certificate has ended, only a proven timestamp shows the
/// signature is from before.
#[test]
fn a_timestamp_counts_once_it_is_proven() {
    let folder = Folder::new();
    let good = answers("none-revoked", "ee");
    for file in ["pdf/pades-timestamp.pdf", "pdf/document-timestamp.pdf"] {
        let unasked = one(&Folder::new(), file, None, SIGNED);
        let stamp = unasked.stamp.unwrap();
        assert_eq!((stamp.at, stamp.by.as_str()), (SIGNED, "Test Time"));
        assert!(!stamp.proven && !unasked.bad_stamp);
        let asked = one(&folder, file, Some(&good), SIGNED + DAY);
        assert!(asked.stamp.unwrap().proven, "{file}");
        assert_eq!(asked.qualified, Qualified::Signature);
    }
    // The document timestamp was added after what was signed.
    let s = one(&folder, "pdf/document-timestamp.pdf", None, SIGNED);
    assert_eq!(s.coverage, Coverage::AddedTo);

    // Before it was issued, by a list in force: not told to be unqualified.
    let early = one(&folder, "pdf/pades.pdf", Some(&good), SIGNED - 400 * DAY);
    assert_eq!(early.qualified, Qualified::Unknown(Doubt::Certificate));

    // In 2060, when every certificate and list has ended.
    let late = 2_840_140_800;
    let s = one(&Folder::new(), "pdf/pades-timestamp.pdf", Some(&good), late);
    assert!(!s.stamp.unwrap().proven);
    assert!(matches!(s.fault, Some(Fault::Ended(_))));
    assert!(!matches!(
        s.qualified,
        Qualified::Signature | Qualified::Seal
    ));
    // Before it was issued.
    let s = one(&Folder::new(), "pdf/pades.pdf", None, SIGNED - 400 * DAY);
    assert_eq!(s.fault, Some(Fault::NotYetValid));
}

#[test]
fn each_signature_of_a_document_has_its_own_answers() {
    let folder = Folder::new();
    let good = answers("ana-revoked", "ee");
    let report = ask(&folder, "pdf/two-signers.pdf", Some(&good), SIGNED).unwrap();
    let [ana, seal] = report.signatures.as_slice() else {
        panic!("{report:?}");
    };
    assert_eq!(
        (ana.signer.as_str(), ana.coverage),
        ("Ana", Coverage::AddedTo)
    );
    assert_eq!(ana.revocation, Revocation::Revoked);
    assert_eq!(
        (seal.signer.as_str(), seal.coverage),
        ("Seal", Coverage::Whole)
    );
    assert_eq!(seal.qualified, Qualified::Seal);
    let report = ask(&folder, "xml/two-signers.xml", Some(&good), SIGNED).unwrap();
    assert_eq!(report.signatures.len(), 2);
}

#[test]
fn lists_are_downloaded_when_asked_for_and_kept() {
    let folder = Folder::new();
    let good = answers("none-revoked", "ee");
    let lists = folder.lists();
    assert!(lists.country("EE", None, SIGNED).is_err());
    assert!(lists.country("EE", Some(&good), SIGNED).is_ok());
    assert_eq!(
        *good.asked.lock().unwrap(),
        [trusted_list::LOTL_URL.to_owned(), EE.to_owned()]
    );
    // Fresh: not downloaded again, nor is one from elsewhere asked for.
    assert!(lists.country("EE", Some(&good), SIGNED).is_ok());
    assert!(lists.country("EE", None, SIGNED).is_ok());
    assert!(lists.country("FR", Some(&good), SIGNED).is_err());
    assert!(lists.country("../x", Some(&good), SIGNED).is_err());
    assert_eq!(good.asked.lock().unwrap().len(), 2);
    // The file changed on disk: its signature is checked again.
    let kept = folder.0.join("lists/EE.xml");
    let changed = String::from_utf8(std::fs::read(&kept).unwrap())
        .unwrap()
        .replacen("ForeSeals", "ForeCastle", 1);
    std::fs::write(&kept, changed).unwrap();
    assert!(lists.country("EE", None, SIGNED).is_err());
    assert!(lists.country("EE", Some(&good), SIGNED).is_ok());
    // Past its time: no longer gone by.
    assert!(lists.country("EE", None, 2_840_140_800).is_err());
}

#[test]
fn nothing_beyond_the_root_is_asked() {
    // The issuing authority is the list's own word: its root isn't asked.
    let folder = Folder::new();
    let good = answers("none-revoked", "ee");
    one(&folder, "pdf/pades.pdf", Some(&good), SIGNED);
    assert!(!good.asked.lock().unwrap().contains(&ROOT_CRL.to_owned()));
}

/// RFC 9608: a certificate without published revocation doesn't hide doubt
/// about one above it, and isn't said to be good.
#[test]
fn unpublished_revocation_leaves_other_doubts() {
    use Revocation::{Good, NotAsked, NotPublished};
    let unknown = || Revocation::Unknown("offline".into());
    for (below, above, both) in [
        (NotPublished, Good, NotPublished),
        (Good, NotPublished, NotPublished),
        (NotPublished, unknown(), unknown()),
        (NotPublished, NotAsked, NotAsked),
        (unknown(), NotPublished, unknown()),
        (Good, Good, Good),
    ] {
        assert_eq!(below.and(above), both);
    }
    assert!(Good.settled() && NotPublished.settled());
    assert!(!NotAsked.settled() && !unknown().settled() && !Revocation::Revoked.settled());
}
