//! DMARC aggregate reports (RFC 9990, DMARCbis, which replaced RFC 7489's
//! §7.2) read from a received message: a domain's owner publishes where
//! receivers should report what they saw of mail claiming to be from it
//! (`_dmarc` TXT `rua=mailto:…`), and those reports arrive as mail with an
//! XML document attached, gzip-compressed (`….xml.gz`) or plain (§3.5.2),
//! or zipped (`….zip`) by reporters still writing RFC 7489's. Both
//! versions' reports read: RFC 9990's are in a namespace, say
//! `<version>1.0</version>`, and add `np`, `testing` and
//! `discovery_method` to the policy, the envelope's domains to a record,
//! a comment to a reason and the `pass` disposition; RFC 7489's `pct` is
//! read where an older report has it. Read here for the reader to show as a table: per sending
//! server, how many messages, whether DKIM and SPF passed aligned with the
//! From domain (DMARC passes on either), and what the receiver did.
//!
//! Reports come from anyone who can send mail: everything here is bounded
//! (what an attachment may inflate to, the XML's nodes, the rows kept and
//! the length of each text) and nothing in one is fetched or followed.
use crate::sync::auth::a_labels;
use std::io::Read;
use std::net::IpAddr;

/// The most an attached report may inflate to: they are a few kilobytes
/// to a few megabytes, but a gzip or ZIP bomb isn't.
const MOST: u64 = 16 * 1024 * 1024;
/// The most XML nodes read of one report (some 25 per record, whitespace
/// included): tens of thousands of records, and a bounded parse.
const MOST_NODES: u32 = 1_000_000;
/// The most records (sending servers) kept, the most messages first: what
/// the reader's table shows, so the reader's cache of reports stays small.
/// Every record still counts toward the totals and the selectors.
pub(crate) const MOST_RECORDS: usize = 50;
/// The most DKIM selectors kept of one report.
const MOST_SELECTORS: usize = 16;
/// The most authentication results kept per record.
const MOST_RESULTS: usize = 8;
/// The most entries a zipped report's archive may list (it has one).
const MOST_ZIP_ENTRIES: usize = 8;
/// The longest any text read from a report is kept.
const MOST_TEXT: usize = 255;

/// What a policy evaluation or check said: DMARC's `pass` and `fail`, and
/// the other words authentication results use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Outcome {
    Pass,
    Fail,
    /// `softfail`, `neutral`, `none`, `temperror`, `permerror`, `policy`…
    #[default]
    Other,
}

impl Outcome {
    fn of(text: &str) -> Self {
        match text.trim().to_ascii_lowercase().as_str() {
            "pass" => Self::Pass,
            "fail" | "softfail" | "hardfail" => Self::Fail,
            _ => Self::Other,
        }
    }
}

/// The policy the reported domain published, as the receiver applied it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Published {
    pub(crate) domain: String,
    /// `none`, `quarantine` or `reject`.
    pub(crate) policy: String,
    pub(crate) subdomain_policy: String,
    /// `np` (RFC 9989 §4.7): the policy for subdomains that don't exist.
    pub(crate) nonexistent_policy: String,
    /// RFC 7489's `pct`, which RFC 9989 dropped: older reports only.
    pub(crate) percent: Option<u8>,
    /// `testing` (`t=y`, RFC 9989 §4.7): the policy is being tested, so
    /// receivers apply one a step milder.
    pub(crate) testing: bool,
    /// `discovery_method`: `psl` (RFC 7489's) or `treewalk` (RFC 9989's).
    pub(crate) discovery: String,
    /// `r` (relaxed) or `s` (strict).
    pub(crate) adkim: String,
    pub(crate) aspf: String,
}

/// One DKIM or SPF result of a record (`auth_results`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AuthResult {
    pub(crate) domain: String,
    /// DKIM's selector, SPF's scope (`mfrom`, `helo`).
    pub(crate) detail: String,
    pub(crate) result: String,
}

/// One record: the mail one server sent with one outcome.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) source_ip: String,
    pub(crate) count: u64,
    /// `none`, `quarantine` or `reject`: what the receiver did.
    /// RFC 9990 adds `pass`: no action, as DMARC passed under a policy
    /// that enforces.
    pub(crate) disposition: String,
    /// DKIM and SPF as DMARC evaluated them: passing *and* aligned.
    pub(crate) dkim: Outcome,
    pub(crate) spf: Outcome,
    pub(crate) header_from: String,
    /// The envelope's sender and recipient domains (RFC 9990 §3.1.1.10),
    /// where given.
    pub(crate) envelope_from: String,
    pub(crate) envelope_to: String,
    pub(crate) dkim_results: Vec<AuthResult>,
    pub(crate) spf_results: Vec<AuthResult>,
    /// Why the receiver applied another disposition than the policy's
    /// (`mailing_list`, `local_policy`, `policy_test_mode`…), each with its
    /// comment after a colon where it has one.
    pub(crate) reasons: Vec<String>,
}

impl Record {
    /// DMARC passes where either DKIM or SPF passed aligned (RFC 9989
    /// §4.4).
    pub(crate) fn passed(&self) -> bool {
        self.dkim == Outcome::Pass || self.spf == Outcome::Pass
    }
}

/// A DMARC aggregate report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DmarcReport {
    /// Who sent it (`org_name`), and how to reach them.
    pub(crate) organization: String,
    pub(crate) contact: String,
    pub(crate) report_id: String,
    /// The software that wrote it (`generator`, RFC 9990 §3.1.1.3).
    pub(crate) generator: String,
    /// The period it covers (Unix seconds), where given.
    pub(crate) begin: Option<i64>,
    pub(crate) end: Option<i64>,
    pub(crate) published: Published,
    /// The records, the most messages first (at most `MOST_RECORDS`).
    pub(crate) records: Vec<Record>,
    /// How many records there were in all.
    pub(crate) record_count: usize,
    /// Totals over every record: messages, those DMARC passed, those DKIM
    /// and SPF passed aligned, those quarantined and rejected.
    pub(crate) messages: u64,
    pub(crate) passed: u64,
    pub(crate) dkim_passed: u64,
    pub(crate) spf_passed: u64,
    pub(crate) quarantined: u64,
    pub(crate) rejected: u64,
    /// Errors the receiver noted (`report_metadata/error`).
    pub(crate) errors: Vec<String>,
    /// The DKIM selectors seen signing for the published domain itself,
    /// the most messages first: what a domain health check looks keys up
    /// under.
    pub(crate) dkim_selectors: Vec<String>,
}

impl DmarcReport {
    /// Messages DMARC failed.
    pub(crate) fn failed(&self) -> u64 {
        self.messages.saturating_sub(self.passed)
    }
}

/// Whether `s` can be a DKIM selector (RFC 6376 §3.1: dot-separated
/// labels), so it can be looked up as `<s>._domainkey.<domain>` and
/// nothing else.
pub(crate) fn is_selector(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63 * 2
        && s.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}

/// The DMARC aggregate report in a message, if it is one.
#[cfg(test)]
pub(crate) fn parse(raw: &[u8]) -> Option<DmarcReport> {
    let mail = mailparse::parse_mail(raw).ok()?;
    from_mail(&mail)
}

/// The DMARC aggregate report in a parsed message, if it is one.
pub(crate) fn from_mail(mail: &mailparse::ParsedMail) -> Option<DmarcReport> {
    use mailparse::MailHeaderMap as _;
    let subject = mail
        .headers
        .get_first_value("Subject")
        .unwrap_or_default()
        .to_ascii_lowercase();
    // RFC 9990 §3.5.2: "Report Domain: … Submitter: …"; a report-like file name
    // (`receiver!domain!begin!end`) does as well.
    let titled = subject.contains("report domain");
    let mut found = None;
    walk(mail, titled, &mut found, 0);
    let (kind, body) = found?;
    let xml = match kind {
        Packing::Gzip => inflate(flate2::read::GzDecoder::new(&body[..]))?,
        Packing::Zip => unzip(&body)?,
        Packing::Plain => {
            if body.len() as u64 > MOST {
                return None;
            }
            body
        }
    };
    report_from_xml(&xml)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Packing {
    Gzip,
    Zip,
    Plain,
}

/// A part's file name, lowercased.
pub(crate) fn part_name(part: &mailparse::ParsedMail) -> String {
    part.get_content_disposition()
        .params
        .get("filename")
        .cloned()
        .or_else(|| part.ctype.params.get("name").cloned())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn walk(
    part: &mailparse::ParsedMail,
    titled: bool,
    found: &mut Option<(Packing, Vec<u8>)>,
    depth: usize,
) {
    if found.is_some() || depth > 8 {
        return;
    }
    let ty = part.ctype.mimetype.to_ascii_lowercase();
    let name = part_name(part);
    // Reporters' file names: `receiver!domain!begin!end[!id].xml.gz`.
    let named = name.contains('!');
    let packing = if name.ends_with(".xml.gz")
        || name.ends_with(".xml.gzip")
        || (matches!(ty.as_str(), "application/gzip" | "application/x-gzip")
            && (named || titled || name.ends_with(".gz")))
    {
        Some(Packing::Gzip)
    } else if (named || titled)
        && (name.ends_with(".zip")
            || matches!(
                ty.as_str(),
                "application/zip" | "application/x-zip-compressed" | "application/x-zip"
            ))
    {
        // Only a report's: ordinary archives attached to ordinary mail
        // aren't opened.
        Some(Packing::Zip)
    } else if (named || titled)
        && (name.ends_with(".xml") || matches!(ty.as_str(), "text/xml" | "application/xml"))
    {
        Some(Packing::Plain)
    } else {
        None
    };
    if let Some(packing) = packing
        && let Ok(body) = part.get_body_raw()
    {
        *found = Some((packing, body));
        return;
    }
    for sub in &part.subparts {
        walk(sub, titled, found, depth + 1);
    }
}

/// Everything `reader` gives, unless it is more than `MOST`.
fn inflate(reader: impl Read) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    reader.take(MOST + 1).read_to_end(&mut out).ok()?;
    (out.len() as u64 <= MOST).then_some(out)
}

/// The XML document in a zipped report: its one `.xml` entry (the first
/// where there are several).
fn unzip(body: &[u8]) -> Option<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(body)).ok()?;
    if archive.len() > MOST_ZIP_ENTRIES {
        return None;
    }
    let index = (0..archive.len()).find(|&i| {
        archive
            .name_for_index(i)
            .and_then(Result::ok)
            .is_some_and(|n| n.to_ascii_lowercase().ends_with(".xml"))
    })?;
    let file = archive.by_index(index).ok()?;
    if file.encrypted() || file.is_dir() || file.size() > MOST {
        return None;
    }
    inflate(file)
}

/// Text kept from a report: without control characters, bounded.
fn clip(text: &str) -> String {
    crate::sync::health::clip(text, MOST_TEXT)
}

/// The report an XML document is, if it is one (`<feedback>`). Elements
/// are matched by local name: RFC 9990's reports are in a namespace
/// (`urn:ietf:params:xml:ns:dmarc-2.0`), RFC 7489's in none.
pub(crate) fn report_from_xml(xml: &[u8]) -> Option<DmarcReport> {
    let xml = xml.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(xml);
    let text = String::from_utf8_lossy(xml);
    let doc = roxmltree::Document::parse_with_options(
        &text,
        roxmltree::ParsingOptions {
            // No DTDs: their entities are how XML bombs multiply.
            allow_dtd: false,
            nodes_limit: MOST_NODES,
            ..Default::default()
        },
    )
    .ok()?;
    let root = doc.root_element();
    if root.tag_name().name() != "feedback" {
        return None;
    }
    let metadata = child(root, "report_metadata");
    let range = metadata.and_then(|m| child(m, "date_range"));
    let time = |name: &str| text_of(range, name).parse::<i64>().ok().filter(|t| *t >= 0);
    let published = child(root, "policy_published");
    let mut report = DmarcReport {
        organization: text_of(metadata, "org_name"),
        contact: text_of(metadata, "email"),
        report_id: text_of(metadata, "report_id"),
        generator: text_of(metadata, "generator"),
        begin: time("begin"),
        end: time("end"),
        published: Published {
            domain: text_of(published, "domain").to_ascii_lowercase(),
            policy: text_of(published, "p").to_ascii_lowercase(),
            subdomain_policy: text_of(published, "sp").to_ascii_lowercase(),
            nonexistent_policy: text_of(published, "np").to_ascii_lowercase(),
            testing: text_of(published, "testing").eq_ignore_ascii_case("y"),
            discovery: text_of(published, "discovery_method").to_ascii_lowercase(),
            percent: text_of(published, "pct")
                .parse::<u8>()
                .ok()
                .filter(|p| *p <= 100),
            adkim: text_of(published, "adkim").to_ascii_lowercase(),
            aspf: text_of(published, "aspf").to_ascii_lowercase(),
        },
        errors: metadata
            .into_iter()
            .flat_map(|m| m.children())
            .filter(|c| c.is_element() && c.tag_name().name() == "error")
            .filter_map(|c| c.text())
            .map(clip)
            .filter(|e| !e.is_empty())
            .take(10)
            .collect(),
        ..Default::default()
    };
    let mut selectors: Vec<(String, u64)> = Vec::new();
    for node in root
        .children()
        .filter(|c| c.is_element() && c.tag_name().name() == "record")
    {
        let row = child(node, "row");
        let evaluated = row.and_then(|r| child(r, "policy_evaluated"));
        let count = text_of(row, "count").parse::<u64>().unwrap_or(0);
        let ip = text_of(row, "source_ip");
        let identifiers = child(node, "identifiers");
        let record = Record {
            // An address as such, written as the standard form; anything
            // else is shown as written.
            source_ip: ip.parse::<IpAddr>().map(|a| a.to_string()).unwrap_or(ip),
            count,
            disposition: text_of(evaluated, "disposition").to_ascii_lowercase(),
            dkim: Outcome::of(&text_of(evaluated, "dkim")),
            spf: Outcome::of(&text_of(evaluated, "spf")),
            header_from: text_of(identifiers, "header_from").to_ascii_lowercase(),
            envelope_from: text_of(identifiers, "envelope_from").to_ascii_lowercase(),
            envelope_to: text_of(identifiers, "envelope_to").to_ascii_lowercase(),
            dkim_results: results(child(node, "auth_results"), "dkim", "selector"),
            spf_results: results(child(node, "auth_results"), "spf", "scope"),
            reasons: evaluated
                .into_iter()
                .flat_map(|e| e.children())
                .filter(|c| c.is_element() && c.tag_name().name() == "reason")
                .map(|r| {
                    let kind = text_of(Some(r), "type").to_ascii_lowercase();
                    match text_of(Some(r), "comment") {
                        comment if comment.is_empty() || kind.is_empty() => kind,
                        comment => format!("{kind}: {comment}"),
                    }
                })
                .filter(|r| !r.is_empty())
                .take(MOST_RESULTS)
                .collect(),
        };
        report.record_count += 1;
        report.messages = report.messages.saturating_add(count);
        if record.passed() {
            report.passed = report.passed.saturating_add(count);
        }
        if record.dkim == Outcome::Pass {
            report.dkim_passed = report.dkim_passed.saturating_add(count);
        }
        if record.spf == Outcome::Pass {
            report.spf_passed = report.spf_passed.saturating_add(count);
        }
        match record.disposition.as_str() {
            "quarantine" => report.quarantined = report.quarantined.saturating_add(count),
            "reject" => report.rejected = report.rejected.saturating_add(count),
            _ => {}
        }
        for r in &record.dkim_results {
            // Selectors of the domain itself only: a subdomain's keys are
            // under that subdomain.
            if !report.published.domain.is_empty()
                && a_labels(r.domain.trim_end_matches('.')) == a_labels(&report.published.domain)
                && let selector = a_labels(&r.detail)
                && is_selector(&selector)
            {
                if let Some((_, n)) = selectors.iter_mut().find(|(s, _)| *s == selector) {
                    *n = n.saturating_add(count);
                } else if selectors.len() < 4 * MOST_SELECTORS {
                    selectors.push((selector, count));
                }
            }
        }
        keep(&mut report.records, record);
    }
    largest(&mut report.records);
    selectors.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    report.dkim_selectors = selectors
        .into_iter()
        .take(MOST_SELECTORS)
        .map(|(s, _)| s)
        .collect();
    Some(report)
}

/// Keeps `record`, with at most twice `MOST_RECORDS` held at a time: past
/// that, only the `MOST_RECORDS` with the most messages stay (sorted and
/// cut now and then, rather than searched for the smallest each time).
fn keep(records: &mut Vec<Record>, record: Record) {
    records.push(record);
    if records.len() >= 2 * MOST_RECORDS {
        largest(records);
    }
}

/// Sorts the records, the most messages first, and keeps `MOST_RECORDS`.
fn largest(records: &mut Vec<Record>) {
    records.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.source_ip.cmp(&b.source_ip))
    });
    records.truncate(MOST_RECORDS);
}

/// `node`'s first child element named `name` (by local name).
fn child<'a, 'input>(
    node: roxmltree::Node<'a, 'input>,
    name: &str,
) -> Option<roxmltree::Node<'a, 'input>> {
    node.children()
        .find(|c| c.is_element() && c.tag_name().name() == name)
}

/// The text of `node`'s child element `name`, clipped; empty where none.
fn text_of(node: Option<roxmltree::Node<'_, '_>>, name: &str) -> String {
    node.and_then(|n| child(n, name))
        .and_then(|n| n.text())
        .map(clip)
        .unwrap_or_default()
}

/// A record's DKIM or SPF results (`auth_results/<kind>`).
fn results(auth: Option<roxmltree::Node<'_, '_>>, kind: &str, detail: &str) -> Vec<AuthResult> {
    let Some(auth) = auth else {
        return Vec::new();
    };
    let text = |node: roxmltree::Node<'_, '_>, name: &str| text_of(Some(node), name);
    auth.children()
        .filter(|c| c.is_element() && c.tag_name().name() == kind)
        .take(MOST_RESULTS)
        .map(|n| AuthResult {
            domain: text(n, "domain").to_ascii_lowercase(),
            detail: text(n, detail),
            result: text(n, "result").to_ascii_lowercase(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// RFC 7489 Appendix C's example, with a second record that fails.
    const REPORT: &str = r#"<?xml version="1.0" encoding="UTF-8" ?>
<feedback>
  <report_metadata>
    <org_name>acme.com</org_name>
    <email>noreply-dmarc-support@acme.com</email>
    <extra_contact_info>http://acme.com/dmarc/support</extra_contact_info>
    <report_id>9391651994964116463</report_id>
    <date_range><begin>1335571200</begin><end>1335657599</end></date_range>
  </report_metadata>
  <policy_published>
    <domain>example.com</domain><adkim>r</adkim><aspf>r</aspf>
    <p>none</p><sp>none</sp><pct>100</pct>
  </policy_published>
  <record>
    <row>
      <source_ip>72.150.241.94</source_ip><count>2</count>
      <policy_evaluated><disposition>none</disposition><dkim>fail</dkim><spf>pass</spf></policy_evaluated>
    </row>
    <identifiers><header_from>example.com</header_from></identifiers>
    <auth_results>
      <dkim><domain>example.com</domain><selector>s2024</selector><result>fail</result><human_result></human_result></dkim>
      <spf><domain>example.com</domain><scope>mfrom</scope><result>pass</result></spf>
    </auth_results>
  </record>
  <record>
    <row>
      <source_ip>2001:0db8::0001</source_ip><count>7</count>
      <policy_evaluated><disposition>quarantine</disposition><dkim>fail</dkim><spf>fail</spf>
        <reason><type>local_policy</type></reason></policy_evaluated>
    </row>
    <identifiers><header_from>Example.com</header_from></identifiers>
    <auth_results>
      <spf><domain>spoof.example</domain><result>softfail</result></spf>
    </auth_results>
  </record>
</feedback>"#;

    #[test]
    fn reports_read_as_totals_and_rows() {
        let report = report_from_xml(REPORT.as_bytes()).expect("a report");
        assert_eq!(report.organization, "acme.com");
        assert_eq!(report.begin, Some(1335571200));
        assert_eq!(report.published.domain, "example.com");
        assert_eq!(report.published.percent, Some(100));
        assert_eq!(report.record_count, 2);
        assert_eq!(report.messages, 9);
        assert_eq!(report.passed, 2);
        assert_eq!(report.failed(), 7);
        assert_eq!((report.dkim_passed, report.spf_passed), (0, 2));
        assert_eq!(report.quarantined, 7);
        // The most messages first; addresses in their standard form.
        assert_eq!(report.records[0].source_ip, "2001:db8::1");
        assert_eq!(report.records[0].reasons, ["local_policy"]);
        assert!(!report.records[0].passed());
        assert!(report.records[1].passed());
        assert_eq!(report.records[1].dkim_results[0].detail, "s2024");
        assert_eq!(report.dkim_selectors, ["s2024"]);
    }

    /// RFC 9990 Appendix B's sample, with a record its test mode let through.
    #[test]
    fn dmarcbis_reports_read_their_new_elements() {
        let xml = r#"<feedback xmlns="urn:ietf:params:xml:ns:dmarc-2.0">
  <version>1.0</version>
  <report_metadata>
    <org_name>Sample Reporter</org_name>
    <email>report_sender@example-reporter.com</email>
    <extra_contact_info>...</extra_contact_info>
    <report_id>3v98abbp8ya9n3va8yr8oa3ya</report_id>
    <date_range><begin>302832000</begin><end>302918399</end></date_range>
    <generator>Example DMARC Aggregate Reporter v1.2</generator>
  </report_metadata>
  <policy_published>
    <domain>example.com</domain><p>quarantine</p><sp>none</sp><np>reject</np>
    <testing>y</testing><discovery_method>treewalk</discovery_method>
  </policy_published>
  <record>
    <row><source_ip>192.0.2.123</source_ip><count>123</count>
      <policy_evaluated><disposition>pass</disposition><dkim>pass</dkim><spf>fail</spf></policy_evaluated></row>
    <identifiers><envelope_from>example.com</envelope_from><header_from>example.com</header_from></identifiers>
    <auth_results>
      <dkim><domain>example.com</domain><result>pass</result><selector>abc123</selector></dkim>
      <spf><domain>example.com</domain><result>fail</result></spf>
    </auth_results>
  </record>
  <record>
    <row><source_ip>192.0.2.9</source_ip><count>4</count>
      <policy_evaluated><disposition>none</disposition><dkim>fail</dkim><spf>fail</spf>
        <reason><type>policy_test_mode</type><comment>t=y</comment></reason></policy_evaluated></row>
    <identifiers><header_from>example.com</header_from></identifiers>
    <auth_results><spf><domain>example.net</domain><result>fail</result></spf></auth_results>
  </record>
</feedback>"#;
        let report = report_from_xml(xml.as_bytes()).expect("a report");
        assert_eq!(report.generator, "Example DMARC Aggregate Reporter v1.2");
        let p = &report.published;
        assert_eq!(
            (p.policy.as_str(), p.nonexistent_policy.as_str()),
            ("quarantine", "reject")
        );
        assert!(p.testing && p.percent.is_none());
        assert_eq!(p.discovery, "treewalk");
        assert_eq!((report.messages, report.passed), (127, 123));
        assert_eq!(report.records[0].disposition, "pass");
        assert_eq!(report.records[0].envelope_from, "example.com");
        assert_eq!(report.records[1].reasons, ["policy_test_mode: t=y"]);
        assert_eq!(report.dkim_selectors, ["abc123"]);
    }

    #[test]
    fn namespaced_reports_read_too_and_other_xml_doesnt() {
        let namespaced = REPORT.replace(
            "<feedback>",
            r#"<feedback xmlns="urn:ietf:params:xml:ns:dmarc-2.0">"#,
        );
        assert_eq!(report_from_xml(namespaced.as_bytes()).unwrap().messages, 9);
        assert!(report_from_xml(b"<html><body/></html>").is_none());
        assert!(report_from_xml(b"not xml").is_none());
        // Entities can't multiply: no DTD is read at all.
        let bomb = r#"<?xml version="1.0"?><!DOCTYPE feedback [<!ENTITY a "aaaaaaaaaa"><!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;">]><feedback><report_metadata><org_name>&b;</org_name></report_metadata></feedback>"#;
        assert!(report_from_xml(bomb.as_bytes()).is_none());
    }

    fn message(content_type: &str, name: &str, subject: &str, body: &[u8]) -> Vec<u8> {
        use base64::Engine as _;
        let b64 = base64::engine::general_purpose::STANDARD.encode(body);
        format!(
            "From: noreply-dmarc-support@acme.com\r\nSubject: {subject}\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nThis is an aggregate report.\r\n--b\r\nContent-Type: {content_type}\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; filename=\"{name}\"\r\n\r\n{b64}\r\n--b--\r\n"
        )
        .into_bytes()
    }

    #[test]
    fn reports_are_read_gzipped_zipped_or_plain() {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(REPORT.as_bytes()).unwrap();
        let gz = gz.finish().unwrap();
        let subject =
            "Report Domain: example.com Submitter: acme.com Report-ID: 9391651994964116463";
        let raw = message(
            "application/gzip",
            "acme.com!example.com!1335571200!1335657599.xml.gz",
            subject,
            &gz,
        );
        assert_eq!(parse(&raw).unwrap().messages, 9);
        // A generic type, named as reports are.
        let raw = message(
            "application/octet-stream",
            "acme.com!example.com!1335571200!1335657599.xml.gz",
            "Report",
            &gz,
        );
        assert!(parse(&raw).is_some());

        let mut zipped = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(std::io::Cursor::new(&mut zipped));
            writer
                .start_file(
                    "acme.com!example.com!1335571200!1335657599.xml",
                    zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated),
                )
                .unwrap();
            writer.write_all(REPORT.as_bytes()).unwrap();
            writer.finish().unwrap();
        }
        let raw = message(
            "application/zip",
            "acme.com!example.com!1335571200!1335657599.zip",
            subject,
            &zipped,
        );
        assert_eq!(parse(&raw).unwrap().record_count, 2);

        let raw = message("text/xml", "report.xml", subject, REPORT.as_bytes());
        assert!(parse(&raw).is_some());
        // An ordinary archive attached to ordinary mail isn't looked into.
        let raw = message("application/zip", "photos.zip", "Holiday", &zipped);
        assert!(parse(&raw).is_none());
        assert!(parse(b"Content-Type: text/plain\r\n\r\nhi").is_none());
    }

    #[test]
    fn bombs_are_refused() {
        // 17 MiB of zeros inflate past the limit.
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        let zeros = vec![0u8; 1 << 20];
        for _ in 0..17 {
            gz.write_all(&zeros).unwrap();
        }
        let gz = gz.finish().unwrap();
        let raw = message(
            "application/gzip",
            "a!b!1!2.xml.gz",
            "Report Domain: b",
            &gz,
        );
        assert!(parse(&raw).is_none());
    }

    #[test]
    fn selectors_are_dns_labels() {
        assert!(is_selector("s2024"));
        assert!(is_selector("selector1._eu"));
        assert!(!is_selector(""));
        assert!(!is_selector("a..b"));
        assert!(!is_selector("a b"));
        assert!(!is_selector("-a"));
        assert!(!is_selector("a/b"));
    }

    #[test]
    fn only_the_largest_records_are_kept() {
        let mut records = Vec::new();
        for i in 0..3 * MOST_RECORDS as u64 + 10 {
            keep(
                &mut records,
                Record {
                    count: i,
                    ..Default::default()
                },
            );
        }
        largest(&mut records);
        assert_eq!(records.len(), MOST_RECORDS);
        assert!(
            records
                .iter()
                .all(|r| r.count >= 2 * MOST_RECORDS as u64 + 10)
        );
        assert_eq!(records[0].count, 3 * MOST_RECORDS as u64 + 9);
        assert!(records.windows(2).all(|w| w[0].count >= w[1].count));
    }
}
