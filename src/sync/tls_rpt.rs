//! SMTP TLS reports (TLS-RPT, RFC 8460) read from a received message: a
//! domain's owner publishes where mail servers should report how TLS went
//! when they delivered mail to it (`_smtp._tls` TXT `rua=mailto:…`), and
//! those reports arrive as mail, a JSON document (gzip-compressed or not,
//! §5.3) attached. Read here for the app to show: per policy (MTA-STS,
//! DANE, or none), how many sessions succeeded and failed, and why.
use std::io::Read;

/// A TLS report (RFC 8460 §4.4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TlsReport {
    /// Who sent it (`organization-name`), and how to reach them.
    pub(crate) organization: String,
    pub(crate) contact: String,
    pub(crate) report_id: String,
    /// The days it covers (`date-range`), as written.
    pub(crate) start: String,
    pub(crate) end: String,
    /// The policies, at most `MOST_POLICIES` (what the reader shows), and
    /// how many there were in all.
    pub(crate) policies: Vec<PolicyResult>,
    pub(crate) policy_count: usize,
    /// Successful and failed sessions over every policy.
    pub(crate) totals: (u64, u64),
}

/// One policy's results.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PolicyResult {
    /// `sts`, `tlsa` or `no-policy-found`.
    pub(crate) kind: String,
    pub(crate) domain: String,
    pub(crate) successes: u64,
    pub(crate) failures: u64,
    /// Why sessions failed, the most failures first (at most
    /// `MOST_DETAILS`), and how many kinds there were in all.
    pub(crate) failure_details: Vec<FailureDetail>,
    pub(crate) detail_count: usize,
}

/// One kind of failure (RFC 8460 §4.3), with the servers involved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FailureDetail {
    /// `starttls-not-supported`, `certificate-expired`,
    /// `validation-failure`…
    pub(crate) result: String,
    /// The receiving server, and the sending one's address.
    pub(crate) mx: String,
    pub(crate) sending_ip: String,
    pub(crate) count: u64,
    /// The sender's own words or code for it, where given.
    pub(crate) reason: String,
}

impl TlsReport {
    /// Sessions in all that succeeded and failed, over every policy.
    pub(crate) fn totals(&self) -> (u64, u64) {
        self.totals
    }
}

/// Where a domain asks for TLS reports (RFC 8460 §3): the `rua=` addresses
/// (`mailto:` or `https:`) of its one `v=TLSRPTv1` record among `txt` (the
/// `_smtp._tls` TXT records). `None` without exactly one such record.
pub(crate) fn report_destinations(txt: &[String]) -> Option<Vec<String>> {
    let records: Vec<&String> = txt
        .iter()
        .filter(|r| {
            r.split(';')
                .next()
                .is_some_and(|v| v.trim().eq_ignore_ascii_case("v=TLSRPTv1"))
        })
        .collect();
    // §3: more than one record means none.
    let [record] = records.as_slice() else {
        return None;
    };
    let rua = record.split(';').skip(1).find_map(|field| {
        let (key, value) = field.split_once('=')?;
        key.trim().eq_ignore_ascii_case("rua").then(|| value.trim())
    })?;
    let out: Vec<String> = rua
        .split(',')
        .map(str::trim)
        .filter(|u| {
            let lower = u.to_ascii_lowercase();
            lower.starts_with("mailto:") || lower.starts_with("https://")
        })
        .map(str::to_owned)
        .collect();
    (!out.is_empty()).then_some(out)
}

/// Where `domain` asks for TLS reports, from DNS (`_smtp._tls.<domain>`).
pub(crate) fn lookup(domain: &str) -> anyhow::Result<Option<Vec<String>>> {
    let txt = crate::sync::auth::txt(&format!("_smtp._tls.{domain}"))?;
    Ok(report_destinations(&txt))
}

/// The most a report may inflate to: they are small, but a gzip bomb isn't.
const MOST: u64 = 16 * 1024 * 1024;
/// The most policies, and failure details per policy, kept: what the
/// reader shows, so its cache of reports stays small.
const MOST_POLICIES: usize = 50;
const MOST_DETAILS: usize = 20;
/// The most failure details per policy read (to find the largest).
const MOST_DETAILS_READ: usize = 1000;
/// The longest any text read from a report is kept.
const MOST_TEXT: usize = 255;

/// The TLS report in a message, if it is one.
#[cfg(test)]
pub(crate) fn parse(raw: &[u8]) -> Option<TlsReport> {
    let mail = mailparse::parse_mail(raw).ok()?;
    from_mail(&mail)
}

/// The TLS report in a parsed message, if it is one.
pub(crate) fn from_mail(mail: &mailparse::ParsedMail) -> Option<TlsReport> {
    let mut found = None;
    walk(mail, &mut found, 0);
    let (gzip, body) = found?;
    let json = if gzip {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(&body[..])
            .take(MOST + 1)
            .read_to_end(&mut out)
            .ok()?;
        out
    } else {
        body
    };
    if json.len() as u64 > MOST {
        return None;
    }
    report_from_json(&json)
}

fn walk(part: &mailparse::ParsedMail, found: &mut Option<(bool, Vec<u8>)>, depth: usize) {
    if found.is_some() || depth > 8 {
        return;
    }
    let ty = part.ctype.mimetype.to_ascii_lowercase();
    let name = crate::sync::dmarc_report::part_name(part);
    // §5.3: application/tlsrpt+gzip or +json; some senders use generic
    // types with the report's file name (`….json.gz`).
    let generic = ty == "application/octet-stream";
    let gzip = ty == "application/tlsrpt+gzip"
        || ((ty.ends_with("gzip") || generic) && name.ends_with(".json.gz"));
    let json = ty == "application/tlsrpt+json"
        || ((ty == "application/json" || generic) && name.ends_with(".json"));
    if (gzip || json)
        && let Ok(body) = part.get_body_raw()
    {
        *found = Some((gzip, body));
        return;
    }
    for sub in &part.subparts {
        walk(sub, found, depth + 1);
    }
}

fn report_from_json(json: &[u8]) -> Option<TlsReport> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let policies = v["policies"].as_array()?;
    let text = |v: &serde_json::Value| {
        crate::sync::health::clip(v.as_str().unwrap_or_default(), MOST_TEXT)
    };
    let count = |v: &serde_json::Value| v.as_u64().unwrap_or(0);
    let totals = policies.iter().fold((0u64, 0u64), |(s, f), p| {
        (
            s.saturating_add(count(&p["summary"]["total-successful-session-count"])),
            f.saturating_add(count(&p["summary"]["total-failure-session-count"])),
        )
    });
    Some(TlsReport {
        organization: text(&v["organization-name"]),
        contact: text(&v["contact-info"]),
        report_id: text(&v["report-id"]),
        start: text(&v["date-range"]["start-datetime"]),
        end: text(&v["date-range"]["end-datetime"]),
        policy_count: policies.len(),
        totals,
        policies: policies
            .iter()
            .take(MOST_POLICIES)
            .map(|p| {
                let details = p["failure-details"].as_array();
                // The largest first, by count, from the first
                // `MOST_DETAILS_READ` (each a few small fields).
                let mut kinds: Vec<(u64, &serde_json::Value)> = details
                    .into_iter()
                    .flatten()
                    .take(MOST_DETAILS_READ)
                    .map(|f| (count(&f["failed-session-count"]), f))
                    .collect();
                kinds.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
                PolicyResult {
                    kind: text(&p["policy"]["policy-type"]),
                    domain: text(&p["policy"]["policy-domain"]),
                    successes: count(&p["summary"]["total-successful-session-count"]),
                    failures: count(&p["summary"]["total-failure-session-count"]),
                    detail_count: details.map_or(0, Vec::len),
                    failure_details: kinds
                        .into_iter()
                        .take(MOST_DETAILS)
                        .map(|(n, f)| FailureDetail {
                            result: text(&f["result-type"]),
                            mx: text(&f["receiving-mx-hostname"]),
                            sending_ip: text(&f["sending-mta-ip"]),
                            count: n,
                            reason: {
                                let code = text(&f["failure-reason-code"]);
                                if code.is_empty() {
                                    text(&f["additional-information"])
                                } else {
                                    code
                                }
                            },
                        })
                        .collect(),
                }
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_records_name_where_reports_go() {
        let one = |r: &str| vec![r.to_owned()];
        assert_eq!(
            report_destinations(&one(
                "v=TLSRPTv1; rua=mailto:tls@example.com, https://r.example/tls"
            )),
            Some(vec![
                "mailto:tls@example.com".into(),
                "https://r.example/tls".into()
            ])
        );
        assert_eq!(
            report_destinations(&one("v=TLSRPTv1;rua=ftp://x.example")),
            None
        );
        assert_eq!(report_destinations(&one("v=spf1 -all")), None);
        // Two records: neither counts (§3).
        assert_eq!(
            report_destinations(&[
                "v=TLSRPTv1; rua=mailto:a@example.com".into(),
                "v=TLSRPTv1; rua=mailto:b@example.com".into(),
            ]),
            None
        );
    }
    use std::io::Write;

    /// RFC 8460 Appendix B's example, trimmed.
    const REPORT: &str = r#"{"organization-name":"Company-X","date-range":{"start-datetime":"2016-04-01T00:00:00Z","end-datetime":"2016-04-01T23:59:59Z"},"contact-info":"sts-reporting@company-x.example","report-id":"5065427c-23d3-47ca-b6e0-946ea0e8c4be","policies":[{"policy":{"policy-type":"sts","policy-string":["version: STSv1","mode: testing"],"policy-domain":"company-y.example","mx-host":["*.mail.company-y.example"]},"summary":{"total-successful-session-count":5326,"total-failure-session-count":303},"failure-details":[{"result-type":"certificate-expired","sending-mta-ip":"2001:db8:abcd:0012::1","receiving-mx-hostname":"mx1.mail.company-y.example","failed-session-count":100}]}]}"#;

    #[test]
    fn reports_are_read_compressed_or_not() {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(REPORT.as_bytes()).unwrap();
        let gz = gz.finish().unwrap();
        use base64::Engine as _;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&gz);
        let raw = format!(
            "From: noreply@company-x.example\r\nTLS-Report-Domain: company-y.example\r\nTLS-Report-Submitter: company-x.example\r\nSubject: Report Domain: company-y.example\r\nContent-Type: multipart/report; report-type=\"tlsrpt\"; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nThis is a report.\r\n--b\r\nContent-Type: application/tlsrpt+gzip\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; filename=\"company-x.example!company-y.example!1459468800!1459555199.json.gz\"\r\n\r\n{b64}\r\n--b--\r\n"
        );
        let report = parse(raw.as_bytes()).expect("a report");
        assert_eq!(report.organization, "Company-X");
        assert_eq!(report.policies[0].kind, "sts");
        assert_eq!(
            (report.policies[0].successes, report.policies[0].failures),
            (5326, 303)
        );
        let detail = &report.policies[0].failure_details[0];
        assert_eq!(detail.result, "certificate-expired");
        assert_eq!(detail.mx, "mx1.mail.company-y.example");
        assert_eq!(detail.sending_ip, "2001:db8:abcd:0012::1");
        assert_eq!(detail.count, 100);
        assert_eq!(report.totals(), (5326, 303));
        // A generic type, named as reports are.
        let generic = raw.replace("application/tlsrpt+gzip", "application/octet-stream");
        assert!(parse(generic.as_bytes()).is_some());
        let plain = format!("Content-Type: application/tlsrpt+json\r\n\r\n{REPORT}");
        assert!(parse(plain.as_bytes()).is_some());
        assert!(parse(b"Content-Type: text/plain\r\n\r\nhi").is_none());
    }
}
