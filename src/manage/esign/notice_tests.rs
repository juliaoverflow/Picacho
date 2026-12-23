//! New notices in the Official Journal, followed from the one known here.
use super::lists::Lists;
use super::testing::{identity, signed};
use super::trusted_list::{Journal, LOTL_URL, Signers};
use crate::manage::smime::revocation::FakeFetcher;
use crate::manage::smime::testing::{Kind, Party};

const NOW: i64 = 1_780_315_200;
const FIRST: &str = "https://eur-lex.europa.eu/eli/C/2026/1944/oj";
const SECOND: &str = "https://eur-lex.europa.eu/eli/C/2030/1/oj";
const PIVOT: &str = "https://ec.europa.eu/tools/lotl/eu-lotl-pivot-500.xml";
const MOVED: &str = "https://ec.europa.eu/lists/eu-lotl.xml";

/// A LOTL by `by` that names these addresses, may be signed by `may` and
/// is at `at`.
fn lotl(number: usize, about: &[&str], may: &[&Party], by: &Party, at: &str) -> Vec<u8> {
    let about: String = about
        .iter()
        .map(|u| format!("<URI xml:lang=\"en\">{u}</URI>"))
        .collect();
    let may: String = may.iter().map(|p| identity(&p.certificate)).collect();
    signed(
        &format!(
            "<TrustServiceStatusList xmlns=\"http://uri.etsi.org/02231/v2#\"><SchemeInformation><TSLSequenceNumber>{number}</TSLSequenceNumber><SchemeInformationURI>{about}</SchemeInformationURI><SchemeTerritory>EU</SchemeTerritory><NextUpdate><dateTime>2090-01-01T00:00:00Z</dateTime></NextUpdate><PointersToOtherTSL><OtherTSLPointer><ServiceDigitalIdentities>{may}</ServiceDigitalIdentities><TSLLocation>{at}</TSLLocation><AdditionalInformation><OtherInformation><SchemeTerritory>EU</SchemeTerritory></OtherInformation><OtherInformation><MimeType>application/vnd.etsi.tsl+xml</MimeType></OtherInformation></AdditionalInformation></OtherTSLPointer></PointersToOtherTSL></SchemeInformation>{{}}</TrustServiceStatusList>"
        ),
        None,
        by,
        &[&by.certificate],
    )
    .into_bytes()
}

struct Folder(std::path::PathBuf);
impl Folder {
    fn new() -> Self {
        Self(crate::sys::temp_dir().join(format!("picacho-notice-{}", uuid::Uuid::new_v4())))
    }
    fn lists(&self, first: &Party) -> Lists {
        Lists::with(
            self.0.clone(),
            Journal::with(Signers::of([&first.certificate])),
        )
    }
    /// Makes the kept LOTL old enough to be downloaded again.
    fn age(&self) {
        let kept = crate::sys::fs::File::options()
            .append(true)
            .open(self.0.join("eu-lotl.xml"))
            .unwrap();
        let old = web_time::SystemTime::now() - std::time::Duration::from_secs(2 * 86_400);
        kept.set_modified(old).unwrap();
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}

fn people() -> (Party, Party, Party) {
    let person = |name| Party::new(name, None, &Kind::default());
    (person("First"), person("Second"), person("Mallory"))
}

/// The LOTL names a new notice above the old one for a while, then the old
/// one is taken off: whoever saw the change goes on.
#[test]
fn a_new_notice_is_followed_and_remembered() {
    let (first, second, mallory) = people();
    let pivot = lotl(500, &[FIRST], &[&second], &second, LOTL_URL);
    // Signed by the old set's, naming the new: here the new one isn't in it.
    let pivot_by_first = lotl(500, &[FIRST], &[&first, &second], &first, LOTL_URL);
    let change = lotl(501, &[SECOND, PIVOT, FIRST], &[&second], &second, MOVED);
    let after = lotl(502, &[SECOND], &[&second], &second, MOVED);

    let folder = Folder::new();
    let lists = folder.lists(&first);
    // A pivot nobody of the old notice signed leads nowhere.
    let forged = FakeFetcher::with(&[(LOTL_URL, change.clone()), (PIVOT, pivot)]);
    assert!(lists.lotl(Some(&forged), NOW).is_err());
    let good = FakeFetcher::with(&[(LOTL_URL, change), (PIVOT, pivot_by_first)]);
    assert!(lists.lotl(Some(&good), NOW).is_ok());
    folder.age();
    // It is asked for where the last one said it would be.
    let later = FakeFetcher::with(&[(MOVED, after.clone())]);
    let list = lists.lotl(Some(&later), NOW).unwrap();
    assert_eq!(list.sequence, 502);
    assert_eq!(*later.asked.lock().unwrap(), [MOVED.to_owned()]);

    // Whoever never saw the change can't tell the new notice from any.
    let new = Folder::new();
    let direct = FakeFetcher::with(&[(LOTL_URL, after)]);
    assert!(new.lists(&first).lotl(Some(&direct), NOW).is_err());

    // Nor does a file put in its place make one.
    let theirs = lotl(
        900,
        &["https://evil.example/oj", FIRST],
        &[&mallory],
        &mallory,
        LOTL_URL,
    );
    crate::sys::fs::create_dir_all(&new.0).unwrap();
    crate::sys::fs::write(new.0.join("eu-notice-1.xml"), &theirs).unwrap();
    let evil = lotl(
        901,
        &["https://evil.example/oj"],
        &[&mallory],
        &mallory,
        LOTL_URL,
    );
    let evil = FakeFetcher::with(&[(LOTL_URL, evil)]);
    assert!(new.lists(&first).lotl(Some(&evil), NOW).is_err());
}

/// The certificates of a notice are read only where they can be: from the
/// pivot after it, or the list itself where there has been none since.
#[test]
fn a_notice_whose_certificates_arent_in_the_list_isnt_followed() {
    use super::trusted_list::open_lotl;
    let (first, second, _) = people();
    let journal = Journal::with(Signers::of([&first.certificate]));
    let next = |about: &[&str], by: &Party| {
        let bytes = lotl(1, about, &[by], by, LOTL_URL);
        let pivot = lotl(500, &[FIRST], &[&first, &second], &first, LOTL_URL);
        open_lotl(&bytes, &journal, &mut |_, open| open(&pivot))
            .unwrap()
            .1
    };
    assert_eq!(next(&[FIRST], &first), None);
    assert_eq!(next(&[PIVOT, FIRST], &second), None);
    let unchanged = next(&[SECOND, FIRST], &first).unwrap();
    assert_eq!(unchanged.url, SECOND);
    assert_eq!(unchanged.signers, Signers::of([&first.certificate]));
    let changed = next(&[SECOND, PIVOT, FIRST], &second).unwrap();
    assert_eq!(
        changed.signers,
        Signers::of([&first.certificate, &second.certificate])
    );
    // A pivot since the notice, and none right after it.
    assert_eq!(next(&[PIVOT, SECOND, FIRST], &second), None);
}
