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
    pub(crate) policies: Vec<PolicyResult>,
}

/// One policy's results.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PolicyResult {
    /// `sts`, `tlsa` or `no-policy-found`.
    pub(crate) kind: String,
    pub(crate) domain: String,
    pub(crate) successes: u64,
    pub(crate) failures: u64,
    /// Each failure kind (`starttls-not-supported`, `certificate-expired`,
    /// `validation-failure`…) with the receiving server and how many.
    pub(crate) failure_details: Vec<(String, String, u64)>,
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

/// The TLS report in a message, if it is one.
pub(crate) fn parse(raw: &[u8]) -> Option<TlsReport> {
    let mail = mailparse::parse_mail(raw).ok()?;
    let mut found = None;
    walk(&mail, &mut found);
    let (gzip, body) = found?;
    let json = if gzip {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(&body[..])
            .take(MOST)
            .read_to_end(&mut out)
            .ok()?;
        out
    } else {
        body
    };
    report_from_json(&json)
}

fn walk(part: &mailparse::ParsedMail, found: &mut Option<(bool, Vec<u8>)>) {
    if found.is_some() {
        return;
    }
    let ty = part.ctype.mimetype.to_ascii_lowercase();
    let name = part
        .get_content_disposition()
        .params
        .get("filename")
        .cloned()
        .or_else(|| part.ctype.params.get("name").cloned())
        .unwrap_or_default()
        .to_ascii_lowercase();
    // §5.3: application/tlsrpt+gzip or +json; some senders use generic
    // types with the report's file name (`….json.gz`).
    let gzip =
        ty == "application/tlsrpt+gzip" || (ty.ends_with("gzip") && name.ends_with(".json.gz"));
    let json =
        ty == "application/tlsrpt+json" || (ty == "application/json" && name.ends_with(".json"));
    if (gzip || json)
        && let Ok(body) = part.get_body_raw()
    {
        *found = Some((gzip, body));
        return;
    }
    for sub in &part.subparts {
        walk(sub, found);
    }
}

fn report_from_json(json: &[u8]) -> Option<TlsReport> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let policies = v["policies"].as_array()?;
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    Some(TlsReport {
        organization: text(&v["organization-name"]),
        contact: text(&v["contact-info"]),
        report_id: text(&v["report-id"]),
        start: text(&v["date-range"]["start-datetime"]),
        end: text(&v["date-range"]["end-datetime"]),
        policies: policies
            .iter()
            .take(1000)
            .map(|p| PolicyResult {
                kind: text(&p["policy"]["policy-type"]),
                domain: text(&p["policy"]["policy-domain"]),
                successes: p["summary"]["total-successful-session-count"]
                    .as_u64()
                    .unwrap_or(0),
                failures: p["summary"]["total-failure-session-count"]
                    .as_u64()
                    .unwrap_or(0),
                failure_details: p["failure-details"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .take(100)
                    .map(|f| {
                        (
                            text(&f["result-type"]),
                            text(&f["receiving-mx-hostname"]),
                            f["failed-session-count"].as_u64().unwrap_or(0),
                        )
                    })
                    .collect(),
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
        assert_eq!(
            report.policies[0].failure_details[0],
            (
                "certificate-expired".into(),
                "mx1.mail.company-y.example".into(),
                100
            )
        );
        let plain = format!("Content-Type: application/tlsrpt+json\r\n\r\n{REPORT}");
        assert!(parse(plain.as_bytes()).is_some());
        assert!(parse(b"Content-Type: text/plain\r\n\r\nhi").is_none());
    }
}
