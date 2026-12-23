//! XML signed by a test's own people, and trusted lists that name the
//! test's own authorities.
use super::c14n::{self, Method};
use super::lists::Lists;
use super::read::Attached;
use super::trusted_list::{Journal, LOTL_URL, Signers};
use super::xml::{ATTACHMENT, DSIG, parse};
use super::{DocumentSignature, Report, Sources, examine};
use crate::manage::smime::budget::Budget;
use crate::manage::smime::revocation::{CrlCache, FakeFetcher};
use crate::manage::smime::testing::{Kind, Party, sha256};
use base64::Engine as _;
use openssl::x509::X509;

pub(super) fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

const EXCLUSIVE: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
const ENVELOPED: &str = "http://www.w3.org/2000/09/xmldsig#enveloped-signature";

/// The exclusive canonical form of the element of `text` with this id, or
/// of all of it, signatures left out but from their own SignedInfo.
fn canonical(text: &str, id: Option<&str>) -> Vec<u8> {
    let doc = parse(text, ATTACHMENT, &Budget::new()).unwrap();
    let node = match id {
        Some(id) => doc
            .descendants()
            .find(|n| n.attribute("Id") == Some(id))
            .unwrap(),
        None => doc.root(),
    };
    let mut out = Vec::new();
    let skip = |n: roxmltree::Node<'_, '_>| n.has_tag_name((DSIG, "Signature"));
    c14n::write(
        node,
        &Method::of(EXCLUSIVE, None).unwrap(),
        &skip,
        &mut out,
        &Budget::new(),
    )
    .unwrap();
    out
}

/// `text` with a signature by `who` put where it says `{}`, over all of it
/// or the element with the id `of`, carrying `certificates`.
pub(super) fn signed(text: &str, of: Option<&str>, who: &Party, certificates: &[&X509]) -> String {
    signature(text, of, who, certificates, false)
}

const XADES: &str = "http://uri.etsi.org/01903/v1.3.2#";
const REFERENCE: &str = "<ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/>";

fn signature(
    text: &str,
    of: Option<&str>,
    who: &Party,
    certificates: &[&X509],
    xades: bool,
) -> String {
    let transforms = format!(
        "<ds:Transform Algorithm=\"{ENVELOPED}\"/><ds:Transform Algorithm=\"{EXCLUSIVE}\"/>"
    );
    let certificates: String = certificates
        .iter()
        .map(|c| {
            format!(
                "<ds:X509Certificate>{}</ds:X509Certificate>",
                b64(&c.to_der().unwrap())
            )
        })
        .collect();
    let digest = b64(&sha256(&canonical(&text.replace("{}", ""), of)));
    let uri = of.map(|id| format!("#{id}")).unwrap_or_default();
    let (mut object, mut reference) = (String::new(), String::new());
    if xades {
        let properties = format!(
            "<xades:SignedProperties xmlns:xades=\"{XADES}\" Id=\"properties\"><xades:SignedSignatureProperties><xades:SigningTime>2026-06-01T12:00:00Z</xades:SigningTime></xades:SignedSignatureProperties></xades:SignedProperties>"
        );
        let digest = b64(&sha256(&canonical(&properties, Some("properties"))));
        object = format!(
            "<ds:Object><xades:QualifyingProperties xmlns:xades=\"{XADES}\">{properties}<xades:UnsignedProperties><xades:UnsignedSignatureProperties></xades:UnsignedSignatureProperties></xades:UnsignedProperties></xades:QualifyingProperties></ds:Object>"
        );
        reference = format!(
            "<ds:Reference URI=\"#properties\"><ds:Transforms><ds:Transform Algorithm=\"{EXCLUSIVE}\"/></ds:Transforms>{REFERENCE}<ds:DigestValue>{digest}</ds:DigestValue></ds:Reference>"
        );
    }
    let signature = |value: &str| {
        format!(
            "<ds:Signature xmlns:ds=\"{DSIG}\"><ds:SignedInfo Id=\"info\"><ds:CanonicalizationMethod Algorithm=\"{EXCLUSIVE}\"/><ds:SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256\"/><ds:Reference URI=\"{uri}\"><ds:Transforms>{transforms}</ds:Transforms>{REFERENCE}<ds:DigestValue>{digest}</ds:DigestValue></ds:Reference>{reference}</ds:SignedInfo><ds:SignatureValue Id=\"value\">{value}</ds:SignatureValue><ds:KeyInfo Id=\"key\"><ds:X509Data>{certificates}</ds:X509Data></ds:KeyInfo>{object}</ds:Signature>"
        )
    };
    let info = canonical(&text.replace("{}", &signature("")), Some("info"));
    let mut signer =
        openssl::sign::Signer::new(openssl::hash::MessageDigest::sha256(), &who.key).unwrap();
    signer.update(&info).unwrap();
    let value = openssl::ecdsa::EcdsaSig::from_der(&signer.sign_to_vec().unwrap()).unwrap();
    // XMLDSig §6.4.3: r and s side by side.
    let mut both = value.r().to_vec_padded(32).unwrap();
    both.extend(value.s().to_vec_padded(32).unwrap());
    text.replace("{}", &signature(&b64(&both)))
}

/// A document signed by `who`.
pub(super) fn agreement(who: &Party, certificates: &[&X509]) -> String {
    signed(
        "<Agreement><Text>Agreed.</Text>{}</Agreement>",
        None,
        who,
        certificates,
    )
}

/// The same with XAdES' properties, for `stamped`.
pub(super) fn xades(who: &Party, certificates: &[&X509]) -> String {
    let text = "<Agreement><Text>Agreed.</Text>{}</Agreement>";
    signature(text, None, who, certificates, true)
}

/// The same over the element with the id `of` in `text`, put where it says
/// `{}`.
pub(super) fn xades_of(text: &str, of: &str, who: &Party, certificates: &[&X509]) -> String {
    signature(text, Some(of), who, certificates, true)
}

/// Adds an unsigned property at the end of those `file` has.
pub(super) fn with_property(file: &str, property: &str) -> String {
    let end = "</xades:UnsignedSignatureProperties>";
    file.replacen(end, &format!("{property}{end}"), 1)
}

/// `file` with a timestamp of its signature by `tsa`, made at `at`.
pub(super) fn stamped(file: &str, tsa: &Party, at: i64) -> String {
    let token = tsa.stamp(at, &canonical(file, Some("value")), &[], &[]);
    with_property(
        file,
        &format!(
            "<xades:SignatureTimeStamp><ds:CanonicalizationMethod Algorithm=\"{EXCLUSIVE}\"/><xades:EncapsulatedTimeStamp>{}</xades:EncapsulatedTimeStamp></xades:SignatureTimeStamp>",
            b64(&token)
        ),
    )
}

const LIST: &str = "https://lists.example.org/ee.xml";

/// Estonia's trusted list as a test has it, and the EU's that leads to it.
pub(super) struct World {
    folder: std::path::PathBuf,
    pub operator: Party,
    pub answers: FakeFetcher,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.folder);
    }
}

fn scheme(kind: &str, territory: &str, more: &str) -> String {
    format!(
        "<SchemeInformation><TSLSequenceNumber>1</TSLSequenceNumber><TSLType>http://uri.etsi.org/TrstSvc/TrustedList/TSLType/{kind}</TSLType>{more}<SchemeTerritory>{territory}</SchemeTerritory><NextUpdate><dateTime>2090-01-01T00:00:00Z</dateTime></NextUpdate>"
    )
}

pub(super) fn identity(c: &X509) -> String {
    format!(
        "<ServiceDigitalIdentity><DigitalId><X509Certificate>{}</X509Certificate></DigitalId></ServiceDigitalIdentity>",
        b64(&c.to_der().unwrap())
    )
}

/// A service granted since 2001 for signatures, of this type.
pub(super) fn service(kind: &str, c: &X509) -> String {
    const SVC: &str = "http://uri.etsi.org/TrstSvc";
    format!(
        "<TSPService><ServiceInformation><ServiceTypeIdentifier>{SVC}/Svctype/{kind}</ServiceTypeIdentifier>{}<ServiceStatus>{SVC}/TrustedList/Svcstatus/granted</ServiceStatus><StatusStartingTime>2001-01-01T00:00:00Z</StatusStartingTime><ServiceInformationExtensions><Extension Critical=\"true\"><AdditionalServiceInformation><URI xml:lang=\"en\">{SVC}/TrustedList/SvcInfoExt/ForeSignatures</URI></AdditionalServiceInformation></Extension></ServiceInformationExtensions></ServiceInformation></TSPService>",
        identity(c)
    )
}

fn wrap(operator: &Party, body: String) -> Vec<u8> {
    signed(
        &format!(
            "<TrustServiceStatusList xmlns=\"http://uri.etsi.org/02231/v2#\">{body}{{}}</TrustServiceStatusList>"
        ),
        None,
        operator,
        &[&operator.certificate],
    )
    .into_bytes()
}

/// The EU's list, by `operator`, with `estonia` for who signs Estonia's.
fn lotl(operator: &Party, estonia: &Party) -> Vec<u8> {
    let pointer = |territory: &str, url: &str, by: &Party| {
        format!(
            "<OtherTSLPointer><ServiceDigitalIdentities>{}</ServiceDigitalIdentities><TSLLocation>{url}</TSLLocation><AdditionalInformation><OtherInformation><SchemeTerritory>{territory}</SchemeTerritory></OtherInformation><OtherInformation><MimeType>application/vnd.etsi.tsl+xml</MimeType></OtherInformation></AdditionalInformation></OtherTSLPointer>",
            identity(&by.certificate)
        )
    };
    let journal = "<SchemeInformationURI><URI xml:lang=\"en\">https://eur-lex.europa.eu/eli/C/2026/1944/oj</URI></SchemeInformationURI>";
    wrap(
        operator,
        format!(
            "{}<PointersToOtherTSL>{}{}</PointersToOtherTSL></SchemeInformation>",
            scheme("EUlistofthelists", "EU", journal),
            pointer("EU", LOTL_URL, operator),
            pointer("EE", LIST, estonia)
        ),
    )
}

impl World {
    /// One whose list has these services; `answers` are what is online.
    pub fn new(services: &[String], answers: &[(&str, Vec<u8>)]) -> Self {
        let operator = Party::new("Lists", None, &Kind::default());
        let lotl = lotl(&operator, &operator);
        let list = wrap(
            &operator,
            format!(
                "{}</SchemeInformation><TrustServiceProviderList><TrustServiceProvider><TSPInformation><TSPName><Name xml:lang=\"en\">Picacho Tests</Name></TSPName></TSPInformation><TSPServices>{}</TSPServices></TrustServiceProvider></TrustServiceProviderList>",
                scheme("EUgeneric", "EE", ""),
                services.concat()
            ),
        );
        let mut all = answers.to_vec();
        all.extend([(LOTL_URL, lotl), (LIST, list)]);
        Self {
            folder: crate::sys::temp_dir().join(format!("picacho-world-{}", uuid::Uuid::new_v4())),
            operator,
            answers: FakeFetcher::with(&all),
        }
    }

    /// The EU's list kept here now names `other` for Estonia's.
    pub fn renames(&self, other: &Party) {
        let kept = self.folder.join("lists").join("eu-lotl.xml");
        crate::sys::fs::write(kept, lotl(&self.operator, other)).unwrap();
    }

    pub fn lists(&self) -> Lists {
        Lists::with(
            self.folder.join("lists"),
            Journal::with(Signers::of([&self.operator.certificate])),
        )
    }

    /// Estonia's list, downloaded.
    pub fn list(&self, now: i64) -> std::sync::Arc<super::trusted_list::List> {
        self.lists()
            .country("EE", Some(&self.answers), now)
            .unwrap()
    }

    /// What Check Online says of `file` at `now`.
    pub fn ask(&self, file: &str, now: i64) -> Report {
        self.ask_of("a.xml", file.as_bytes(), now)
    }

    /// The same of a file of any kind.
    pub fn ask_of(&self, name: &str, file: &[u8], now: i64) -> Report {
        let files = [Attached::whole(name, || Some(file.to_vec()))];
        self.sources(now, |sources| examine(&files, 0, sources).unwrap())
    }

    /// The same, `None` where it isn't signed.
    pub fn look(&self, name: &str, file: &[u8], now: i64) -> Option<Report> {
        let files = [Attached::whole(name, || Some(file.to_vec()))];
        self.sources(now, |sources| examine(&files, 0, sources))
    }

    /// The report on the first of several attachments together.
    pub fn report(&self, files: &[Attached<'_>], now: i64) -> Option<Report> {
        self.sources(now, |sources| examine(files, 0, sources))
    }

    /// The first signature of each of several attachments together.
    pub fn each(&self, files: &[Attached<'_>], now: i64) -> Vec<Option<DocumentSignature>> {
        self.sources(now, |sources| {
            (0..files.len())
                .map(|i| Some(examine(files, i, sources)?.signatures.remove(0)))
                .collect()
        })
    }

    /// What is said of `found` where judging it may take `budget`.
    pub fn judged(&self, found: Vec<super::Found>, now: i64, budget: Budget) -> Report {
        self.sources_with(now, budget, |sources| {
            Report::of(std::sync::Arc::new(found), None, sources)
        })
    }

    fn sources<T>(&self, now: i64, then: impl FnOnce(&Sources<'_>) -> T) -> T {
        self.sources_with(now, Budget::new(), then)
    }

    fn sources_with<T>(&self, now: i64, budget: Budget, then: impl FnOnce(&Sources<'_>) -> T) -> T {
        let lists = self.lists();
        then(&Sources {
            lists: &lists,
            lists_fetcher: Some(&self.answers),
            crls: CrlCache {
                folder: self.folder.join("crls"),
            },
            added: None,
            fetcher: Some(&self.answers),
            now,
            budget,
        })
    }
}

/// Where a signature by `pdf_signed` goes in an object.
pub(super) const SIGNATURE: &str = "{signature}";
const GAP: usize = 8_000;

/// A PDF with these objects, by hand: `trailer` is more of its trailer.
pub(super) fn pdf(objects: &[(u32, Vec<u8>)], trailer: &str) -> Vec<u8> {
    pdf_written(b"%PDF-1.7\n", objects, trailer)
}

/// `file` added to at its end (ISO 32000-1 §7.5.6).
pub(super) fn pdf_more(file: &[u8], objects: &[(u32, Vec<u8>)], trailer: &str) -> Vec<u8> {
    let at = memchr::memmem::rfind(file, b"startxref").unwrap();
    let last: String = String::from_utf8_lossy(file.get(at + 10..).unwrap_or_default())
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    pdf_written(file, objects, &format!("/Prev {last}{trailer}"))
}

fn pdf_written(before: &[u8], objects: &[(u32, Vec<u8>)], trailer: &str) -> Vec<u8> {
    let mut out = before.to_vec();
    let mut table = String::from("xref\n");
    for (number, object) in objects {
        table += &format!("{number} 1\n{:010} 00000 n \n", out.len());
        out.extend(format!("{number} 0 obj").bytes());
        out.extend(object);
        out.extend(b"\nendobj\n");
    }
    let at = out.len();
    out.extend(
        format!("{table}trailer<</Size 1000/Root 1 0 R{trailer}>>\nstartxref\n{at}\n%%EOF\n")
            .bytes(),
    );
    out
}

/// `text` as an object.
pub(super) fn object(number: u32, text: &str) -> (u32, Vec<u8>) {
    (number, text.as_bytes().to_vec())
}

/// Objects where one says `SIGNATURE`, for `pdf` or `pdf_more`.
pub(super) fn unsigned(objects: &[(u32, &str)]) -> Vec<(u32, Vec<u8>)> {
    let entries = format!(
        "/Type/Sig/Filter/Adobe.PPKLite/SubFilter/ETSI.CAdES.detached/ByteRange[0 0000000000 0000000000 0000000000]/Contents<{}>",
        "0".repeat(GAP)
    );
    objects
        .iter()
        .map(|(n, o)| object(*n, &o.replace(SIGNATURE, &entries)))
        .collect()
}

/// Signs `file`, whose last signature isn't made yet (`unsigned`).
pub(super) fn pdf_signed(mut file: Vec<u8>, who: &Party) -> Vec<u8> {
    let zeros = format!("<{}>", "0".repeat(GAP));
    let open = memchr::memmem::rfind(&file, zeros.as_bytes()).unwrap();
    let resume = open + zeros.len();
    let range = format!("[0 {open:010} {resume:010} {:010}]", file.len() - resume);
    let at = memchr::memmem::rfind(&file[..open], b"[0 0000000000").unwrap();
    file[at..at + range.len()].copy_from_slice(range.as_bytes());
    let signed = [&file[..open], &file[resume..]].concat();
    let hex: String = who
        .detached(&signed, false)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    file[open + 1..open + 1 + hex.len()].copy_from_slice(hex.as_bytes());
    file
}

/// A page of text with a form, signed by `who` in a field that shows
/// nothing. Objects: 1 catalog, 2 pages, 3 page, 4 its content, 5 form,
/// 6 field, 7 signature; `more` are put in their place or added.
pub(super) fn pdf_agreement(who: &Party, more: &[(u32, &str)]) -> Vec<u8> {
    let plain = [
        (1, "<</Type/Catalog/Pages 2 0 R/AcroForm 5 0 R>>"),
        (2, "<</Type/Pages/Kids[3 0 R]/Count 1>>"),
        (
            3,
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 4 0 R/Annots[6 0 R]>>",
        ),
        (4, "<</Length 9>>stream\nBT (a) ET\nendstream"),
        (5, "<</Fields[6 0 R]/SigFlags 3>>"),
        (
            6,
            "<</Type/Annot/Subtype/Widget/FT/Sig/T(Ana)/Rect[0 0 0 0]/P 3 0 R/V 7 0 R>>",
        ),
        (7, "<<{signature}>>"),
    ];
    let mut objects: Vec<(u32, &str)> = plain
        .into_iter()
        .map(|(n, o)| (n, more.iter().find(|(m, _)| *m == n).map_or(o, |(_, m)| *m)))
        .collect();
    objects.extend(more.iter().filter(|(m, _)| *m > 7));
    pdf_signed(pdf(&unsigned(&objects), ""), who)
}

/// `file` (`pdf_agreement`) signed again by `who`, in field 20 with these
/// entries and the signature 21.
pub(super) fn pdf_signed_again(file: &[u8], who: &Party, field: &str) -> Vec<u8> {
    let field = format!("<<{field}/FT/Sig/T(Bo)/V 21 0 R/P 3 0 R>>");
    let objects = [
        (
            3,
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 4 0 R/Annots[6 0 R 20 0 R]>>",
        ),
        (5, "<</Fields[6 0 R 20 0 R]/SigFlags 3>>"),
        (20, field.as_str()),
        (21, "<<{signature}>>"),
    ];
    pdf_signed(pdf_more(file, &unsigned(&objects), ""), who)
}
