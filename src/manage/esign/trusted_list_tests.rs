use super::*;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/esign/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn cert(name: &str) -> X509 {
    X509::from_pem(&fixture(&format!("certs/{name}.pem"))).unwrap()
}

/// 1 June 2026, when the fixtures say they were signed.
const SIGNED: i64 = 1_780_315_200;

fn no_pivots(_: &str, _: &dyn Fn(&[u8]) -> Option<List>) -> Option<List> {
    None
}

fn lotl() -> List {
    open_lotl(
        &fixture("lists/lotl.xml"),
        &Signers::of([&cert("lotl")]),
        &mut no_pivots,
    )
    .unwrap()
}

/// Estonia's list in the fixtures, with `edit` made to it: read without its
/// signature, which any change breaks.
fn edited(edit: &dyn Fn(&str) -> String) -> List {
    let text = edit(&String::from_utf8(fixture("lists/ee.xml")).unwrap());
    let doc = xml::parse(&text, TRUSTED_LIST).unwrap();
    List::read(doc.root_element(), cert("lotl")).unwrap()
}

#[test]
fn a_list_is_read_only_signed_by_who_may() {
    let lotl = lotl();
    assert_eq!((lotl.territory.as_str(), lotl.sequence), ("EU", 1));
    let (url, signers) = lotl.country("EE").unwrap();
    assert_eq!(url, "https://lists.example.org/ee.xml");
    let list = List::open(&fixture("lists/ee.xml"), &signers).unwrap();
    assert_eq!(list.territory, "EE");
    assert!(list.current(SIGNED));
    assert!(lotl.country("FR").is_none());

    // By someone else, changed, and not a list.
    let refused = |bytes: &[u8]| List::open(bytes, &signers).err();
    assert_eq!(
        refused(&fixture("lists/ee-wrong-signer.xml")),
        Some(Refused::Unsigned)
    );
    let text = String::from_utf8(fixture("lists/ee-withdrawn.xml")).unwrap();
    let changed = text.replacen("Svcstatus/withdrawn", "Svcstatus/granted", 1);
    assert_ne!(text, changed);
    assert_eq!(refused(changed.as_bytes()), Some(Refused::Unsigned));
    let start = text.find("<ds:Signature").unwrap();
    let end = text.find("</ds:Signature>").unwrap() + "</ds:Signature>".len();
    let unsigned = format!("{}{}", &text[..start], &text[end..]);
    assert_eq!(refused(unsigned.as_bytes()), Some(Refused::Unsigned));
    // A forged list around a signed one (signature wrapping).
    let declaration = text.find("?>").unwrap() + 2;
    let wrapped = format!(
        "<TrustServiceStatusList xmlns=\"{TSL}\"><SchemeInformation/>{}</TrustServiceStatusList>",
        &text[declaration..]
    );
    assert!(refused(wrapped.as_bytes()).is_some());
    assert_eq!(refused(b"<a/>"), Some(Refused::Unreadable));
    assert_eq!(refused(b"%PDF"), Some(Refused::Unreadable));
    let expired = List::open(&fixture("lists/ee-expired.xml"), &signers).unwrap();
    assert!(!expired.current(SIGNED));
}

/// The LOTL is trusted only through the Official Journal's certificates:
/// today's, or those the pivots since lead to.
#[test]
fn the_list_of_lists_is_traced_to_the_official_journal() {
    let bytes = fixture("lists/lotl.xml");
    let ours = Signers::of([&cert("lotl")]);
    assert!(open_lotl(&bytes, &ours, &mut no_pivots).is_ok());
    let other = Signers::of([&cert("ana")]);
    assert_eq!(
        open_lotl(&bytes, &other, &mut no_pivots).err(),
        Some(Refused::Unsigned)
    );
    assert_eq!(
        open_lotl(&bytes, &Signers::journal(), &mut no_pivots).err(),
        Some(Refused::Unsigned)
    );
    // A country's list isn't one.
    let list = Signers::of([&cert("ana")]);
    assert!(open_lotl(&fixture("lists/ee-wrong-signer.xml"), &list, &mut no_pivots).is_err());

    // One pivot since the Journal, signed by its certificate, names the next.
    let pivoted = fixture("lists/lotl-pivoted.xml");
    let first = Signers::of([&cert("lotl")]);
    let mut asked = Vec::new();
    let opened = open_lotl(&pivoted, &first, &mut |url, open| {
        asked.push(url.to_owned());
        open(&fixture("lists/eu-lotl-pivot-2.xml"))
    });
    assert!(opened.is_ok());
    assert_eq!(
        asked,
        ["https://ec.europa.eu/tools/lotl/eu-lotl-pivot-2.xml"]
    );
    assert!(open_lotl(&pivoted, &first, &mut no_pivots).is_err());
    // The LOTL's own signer isn't enough, nor a pivot by anyone else.
    let next = Signers::of([&cert("next-lotl")]);
    let mut pivot =
        |_: &str, open: &dyn Fn(&[u8]) -> Option<List>| open(&fixture("lists/eu-lotl-pivot-2.xml"));
    assert!(open_lotl(&pivoted, &next, &mut pivot).is_err());
    let mut wrong =
        |_: &str, open: &dyn Fn(&[u8]) -> Option<List>| open(&fixture("lists/lotl.xml"));
    assert!(open_lotl(&pivoted, &first, &mut wrong).is_err());
}

#[test]
fn a_qualified_certificate_is_one_the_list_and_it_agree_on() {
    let list = edited(&str::to_owned);
    let of = |list: &List, name: &str| list.qualified(&cert(name), &[cert("ca")], SIGNED).0;
    let (ana, provider, chain) = list.qualified(&cert("ana"), &[], SIGNED);
    assert_eq!(ana, Finding::Signatures { device: true });
    // Itself and the listed authority, which the list supplies.
    assert_eq!(chain.unwrap(), [cert("ana"), cert("ca")]);
    assert_eq!(provider.as_deref(), Some("Picacho  tests"));
    assert_eq!(of(&list, "seal"), Finding::Seals { device: true });
    assert_eq!(of(&list, "software"), Finding::Signatures { device: false });
    assert_eq!(of(&list, "plain"), Finding::NotQualified);
    // Claiming to be qualified is nothing without a listed service. With
    // its issuer's certificate not here, that can't be told.
    assert_eq!(of(&list, "stranger"), Finding::Unknown);

    // Withdrawn before it signed, though granted when issued.
    let withdrawn = List::open(
        &fixture("lists/ee-withdrawn.xml"),
        &lotl().country("EE").unwrap().1,
    )
    .unwrap();
    assert!(!matches!(
        of(&withdrawn, "ana"),
        Finding::Signatures { .. } | Finding::Seals { .. }
    ));
    let replaced = |from: &str, to: &str| {
        let list = edited(&|t| {
            assert!(t.contains(from), "{from}");
            t.replacen(from, to, 1)
        });
        of(&list, "ana")
    };
    // For seals alone, by another provider, with a status or a critical
    // extension not known, one of its times unreadable.
    assert_eq!(replaced("ForeSignatures", "Other"), Finding::NotQualified);
    for (from, to) in [
        ("Picacho  tests", "Someone Else"),
        ("Svcstatus/granted", "Svcstatus/surprising"),
        ("Svcstatus/granted", "Elsewhere/granted"),
        (
            "<AdditionalServiceInformation><URI xml:lang=\"en\">http://uri.etsi.org/TrstSvc/TrustedList/SvcInfoExt/ForeSeals</URI></AdditionalServiceInformation>",
            "<Surprise/>",
        ),
        ("2025-01-01T00:00:00Z</Status", "yesterday</Status"),
    ] {
        assert_eq!(replaced(from, to), Finding::Unknown, "{from}");
    }
    // Granted only after it was issued.
    assert_ne!(
        replaced(
            "2025-01-01T00:00:00Z</Status",
            "2026-05-01T00:00:00Z</Status"
        ),
        Finding::Signatures { device: true }
    );
}

/// The list's own word on some certificates, over what they say.
#[test]
fn qualifiers_apply_to_the_certificates_their_criteria_match() {
    let with = |name: &str, qualifiers: &[&str], criteria: &str| {
        let qualifiers: String = qualifiers
            .iter()
            .map(|q| format!("<q:Qualifier uri=\"{EXTENSION}{q}\"/>"))
            .collect();
        let extension = format!(
            "<ServiceInformationExtensions><Extension Critical=\"true\"><q:Qualifications xmlns:q=\"{QUALIFICATIONS}\"><q:QualificationElement><q:Qualifiers>{qualifiers}</q:Qualifiers>{criteria}</q:QualificationElement></q:Qualifications></Extension>"
        );
        let list = edited(&|t| t.replacen("<ServiceInformationExtensions>", &extension, 1));
        list.qualified(&cert(name), &[], SIGNED).0
    };
    let signs = "<q:CriteriaList assert=\"all\"><q:KeyUsage><q:KeyUsageBit name=\"nonRepudiation\">true</q:KeyUsageBit></q:KeyUsage></q:CriteriaList>";
    let encrypts = "<q:CriteriaList assert=\"all\"><q:KeyUsage><q:KeyUsageBit name=\"keyEncipherment\">true</q:KeyUsageBit></q:KeyUsage></q:CriteriaList>";
    let yes = Finding::Signatures { device: true };
    let no_device = Finding::Signatures { device: false };
    assert_eq!(with("ana", &["QCNoQSCD"], signs), no_device);
    assert_eq!(with("ana", &["QCNoQSCD"], encrypts), yes);
    assert_eq!(with("software", &["QCWithQSCD"], signs), yes);
    assert_eq!(with("software", &["QCQSCDManagedOnBehalf"], signs), yes);
    assert_eq!(with("ana", &["NotQualified"], signs), Finding::NotQualified);
    assert_eq!(
        with("plain", &["QCStatement", "QCForESig"], signs),
        no_device
    );
    // Contradictions, qualifiers and criteria not known: not told.
    for qualifiers in [
        &["QCWithQSCD", "QCNoQSCD"][..],
        &["NotQualified", "QCStatement"],
        &["QCForWSA"],
        &["QCWithSSCD"],
        &["QCInTheFuture"],
    ] {
        assert_eq!(
            with("ana", qualifiers, signs),
            Finding::Unknown,
            "{qualifiers:?}"
        );
    }
    let future = "<q:CriteriaList assert=\"all\"><q:MoonPhase/></q:CriteriaList>";
    assert_eq!(with("ana", &["NotQualified"], future), Finding::Unknown);
    // An unknown one doesn't matter where another settles it.
    let settled =
        format!("<q:CriteriaList assert=\"all\"><q:MoonPhase/>{encrypts}</q:CriteriaList>");
    assert_eq!(with("ana", &["NotQualified"], &settled), yes);
    let none = encrypts.replace("\"all\"", "\"none\"");
    assert_eq!(with("ana", &["QCNoQSCD"], &none), no_device);
    let policy = "<q:CriteriaList assert=\"atLeastOne\"><q:PolicySet><q:PolicyIdentifier><x:Identifier xmlns:x=\"http://uri.etsi.org/01903/v1.3.2#\" Qualifier=\"OIDAsURN\">urn:oid:1.2.3</x:Identifier></q:PolicyIdentifier></q:PolicySet></q:CriteriaList>";
    assert_eq!(with("ana", &["QCNoQSCD"], policy), yes);
}

/// TS 119 615's Tables 1 and 2, cell by cell.
#[test]
fn the_standards_tables_are_followed() {
    use Verdict::{No, Unknown as Indet, Yes};
    // Rows: QcCompliance, then QcType for signatures, seals, websites.
    // Columns: no qualifier, NotQualified, QCStatement, QCForESig (or
    // QCForESeal), and both of the last.
    let signatures = [
        ((true, 0b000), [Yes, No, Yes, Yes, Yes]),
        ((true, 0b001), [Yes, No, Yes, Yes, Yes]),
        ((true, 0b010), [No, No, No, Yes, Yes]),
        ((true, 0b100), [No, No, No, Yes, Yes]),
        ((true, 0b011), [Indet, No, Indet, Yes, Yes]),
        ((true, 0b101), [Indet, No, Indet, Yes, Yes]),
        ((true, 0b110), [No, No, No, Yes, Yes]),
        ((true, 0b111), [Indet, No, Indet, Yes, Yes]),
        ((false, 0b000), [No, No, Indet, No, Yes]),
        ((false, 0b001), [No, No, Yes, No, Yes]),
        ((false, 0b010), [No, No, No, No, Yes]),
        ((false, 0b100), [No, No, No, No, Yes]),
        ((false, 0b011), [No, No, Indet, No, Yes]),
        ((false, 0b101), [No, No, Indet, No, Yes]),
        ((false, 0b110), [No, No, No, No, Yes]),
        ((false, 0b111), [No, No, Indet, No, Yes]),
    ];
    let seals = [
        ((true, 0b000), [No, No, No, Yes, Yes]),
        ((true, 0b001), [No, No, No, Yes, Yes]),
        ((true, 0b010), [Yes, No, Yes, Yes, Yes]),
        ((true, 0b100), [No, No, No, Yes, Yes]),
        ((true, 0b011), [Indet, No, Indet, Yes, Yes]),
        ((true, 0b101), [No, No, No, Yes, Yes]),
        ((true, 0b110), [Indet, No, Indet, Yes, Yes]),
        ((true, 0b111), [Indet, No, Indet, Yes, Yes]),
        ((false, 0b000), [No, No, Indet, No, Yes]),
        ((false, 0b001), [No, No, No, No, Yes]),
        ((false, 0b010), [No, No, Yes, No, Yes]),
        ((false, 0b100), [No, No, No, No, Yes]),
        ((false, 0b011), [No, No, Indet, No, Yes]),
        ((false, 0b101), [No, No, No, No, Yes]),
        ((false, 0b110), [No, No, Indet, No, Yes]),
        ((false, 0b111), [No, No, Indet, No, Yes]),
    ];
    for (for_seals, table) in [(false, signatures), (true, seals)] {
        let ours = if for_seals { "QCForESeal" } else { "QCForESig" };
        for ((qualified, kinds), row) in table {
            let claims = QcStatements {
                qualified,
                signatures: kinds & 1 != 0,
                seals: kinds & 2 != 0,
                websites: kinds & 4 != 0,
                ..QcStatements::default()
            };
            let columns: [&[&str]; 5] = [
                &[],
                &["NotQualified"],
                &["QCStatement"],
                &[ours],
                &["QCStatement", ours],
            ];
            for (qualifiers, expected) in columns.iter().zip(row) {
                let check = Check {
                    verdict: Verdict::Unknown,
                    qualifiers: qualifiers.iter().map(|q| (*q).to_owned()).collect(),
                };
                assert_eq!(
                    check.table(for_seals, &claims),
                    expected,
                    "{for_seals} {qualified} {kinds:03b} {qualifiers:?}"
                );
            }
        }
    }
}

#[test]
fn a_service_is_what_it_was_at_the_time() {
    let history = |status: &str, since: &str| {
        format!(
            "<ServiceHistory><ServiceHistoryInstance><ServiceTypeIdentifier>{SERVICE}CA/QC</ServiceTypeIdentifier><ServiceStatus>{STATUS}{status}</ServiceStatus><StatusStartingTime>{since}</StatusStartingTime><ServiceInformationExtensions><Extension Critical=\"true\"><AdditionalServiceInformation><URI xml:lang=\"en\">{EXTENSION}ForeSignatures</URI></AdditionalServiceInformation></Extension></ServiceInformationExtensions></ServiceHistoryInstance></ServiceHistory></TSPService>"
        )
    };
    // Withdrawn on 1 September 2026, granted before.
    let list = |history: &str| {
        edited(&|t| {
            t.replacen("Svcstatus/granted", "Svcstatus/withdrawn", 1)
                .replacen(
                    "2025-01-01T00:00:00Z</Status",
                    "2026-09-01T00:00:00Z</Status",
                    1,
                )
                .replacen("</TSPService>", history, 1)
        })
    };
    let good = list(&history("granted", "2025-01-01T00:00:00Z"));
    let ana = cert("ana");
    assert_eq!(
        good.qualified(&ana, &[], SIGNED).0,
        Finding::Signatures { device: true }
    );
    assert!(!matches!(
        good.qualified(&ana, &[], SIGNED + 120 * 86_400).0,
        Finding::Signatures { .. }
    ));
    // Out of order: not to be relied on.
    let odd = list(&history("granted", "2026-10-01T00:00:00Z"));
    assert_eq!(odd.qualified(&ana, &[], SIGNED).0, Finding::Unknown);
}

#[test]
fn countries_are_named_as_the_lists_name_them() {
    let named = |code: &str| {
        let mut n = openssl::x509::X509NameBuilder::new().unwrap();
        n.append_entry_by_text("C", code).unwrap();
        country(&n.build())
    };
    assert_eq!(named("EE").as_deref(), Some("EE"));
    assert_eq!(named("ee").as_deref(), Some("EE"));
    assert_eq!(named("GR").as_deref(), Some("EL"));
    assert_eq!(named("GB"), None);
    assert_eq!(country_of_issuer(&cert("ana")).as_deref(), Some("EE"));
}

#[test]
fn a_qualified_timestamping_service_is_found() {
    let list = edited(&str::to_owned);
    let tsa = cert("tsa");
    assert_eq!(
        list.timestamps(&tsa, &[], SIGNED),
        Some(("Picacho  tests".to_owned(), vec![tsa.clone()]))
    );
    assert!(list.timestamps(&cert("ana"), &[], SIGNED).is_none());
    // Before the service was listed.
    assert!(list.timestamps(&tsa, &[], 1_700_000_000).is_none());
}

/// The EU's lists as they are now, from `PICACHO_EU_LISTS`, a folder with
/// `lotl.xml` and `lists/{country}.xml`: each is signed as it should be.
#[test]
#[ignore = "needs the EU's trusted lists downloaded (PICACHO_EU_LISTS)"]
fn the_eus_own_lists_are_read() {
    let folder = std::path::PathBuf::from(std::env::var("PICACHO_EU_LISTS").unwrap());
    let bytes = std::fs::read(folder.join("lotl.xml")).unwrap();
    let lotl = open_lotl(&bytes, &Signers::journal(), &mut no_pivots).unwrap();
    let mut failed = Vec::new();
    for file in std::fs::read_dir(folder.join("lists")).unwrap().flatten() {
        let path = file.path();
        let code = path.file_stem().unwrap().to_str().unwrap().to_owned();
        let started = std::time::Instant::now();
        let (_, signers) = lotl.country(&code).unwrap();
        match List::open(&std::fs::read(&path).unwrap(), &signers) {
            Ok(list) => {
                let of = |kind: &str| list.services.iter().filter(|s| s.kind == kind).count();
                eprintln!(
                    "{code}: list {}, {} CA/QC and {} TSA/QTST services, incomplete {}, current {}, {:?}",
                    list.sequence,
                    of("CA/QC"),
                    of("TSA/QTST"),
                    list.incomplete,
                    list.current(chrono::Utc::now().timestamp()),
                    started.elapsed()
                );
            }
            Err(why) => failed.push((code, why)),
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}
