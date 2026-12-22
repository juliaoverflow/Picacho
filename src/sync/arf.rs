//! Feedback reports (Abuse Reporting Format, RFC 5965) read from a
//! received message: a mailbox provider's word that one of its users
//! marked mail from your domain or server as spam, fraud or a virus (or
//! as not spam, RFC 6430), or that it failed a sender check (RFC 6591,
//! with DMARC's own fields from RFC 9991, which replaced RFC 7489's §7.3,
//! and the source port from RFC 6692), which a failed DKIM signature can
//! have asked for (RFC 6651).
//! Postmasters get these through feedback loops; the reader shows what one
//! says above its text, with the reported message's headers.
//!
//! `compose` writes one, for a message the person reports (RFC 6650), also
//! as XARF where the sender asks for that (RFC 9477).
use mailparse::ParsedMail;

pub(crate) mod compose;
mod xarf;

/// The longest any text read from a report is kept.
const MAX_TEXT: usize = 255;
/// The most values of a field that may repeat (`Original-Rcpt-To`,
/// `Reported-Domain`, `Reported-URI`, `Authentication-Results`) kept.
const MAX_REPEATED: usize = 20;
/// The most fields read from the report part.
const MAX_FIELDS: usize = 500;
/// The most bytes of the report part read.
const MAX_REPORT: usize = 64 * 1024;
/// The most parts looked through, and how deep, for the report.
const MAX_PARTS: usize = 16;
const MAX_DEPTH: usize = 4;

/// What a feedback report says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FeedbackReport {
    pub(crate) kind: Kind,
    /// The software that wrote it (`User-Agent`, §3.1).
    pub(crate) user_agent: String,
    /// The server that took the reported message in (`Reporting-MTA`),
    /// without its type.
    pub(crate) reporting_mta: String,
    /// The address of the server that handed it over (`Source-IP`).
    pub(crate) source_ip: String,
    /// Its port (`Source-Port`, RFC 6692), which tells apart senders behind
    /// one shared address (carrier-grade NAT).
    pub(crate) source_port: Option<u16>,
    /// When it arrived (`Arrival-Date`), as written.
    pub(crate) arrival_date: String,
    /// How many times this was reported (`Incidents`, §3.2), where said.
    pub(crate) incidents: Option<u64>,
    /// The envelope's sender and recipients (`Original-Mail-From`,
    /// `Original-Rcpt-To`).
    pub(crate) mail_from: String,
    pub(crate) rcpt_to: Vec<String>,
    /// The domains and links the report is about (`Reported-Domain`,
    /// `Reported-URI`).
    pub(crate) domains: Vec<String>,
    pub(crate) uris: Vec<String>,
    /// For an authentication failure report: which check failed
    /// (`Auth-Failure`, RFC 6591 §3.1), and the results the receiver
    /// recorded (`Authentication-Results`).
    pub(crate) auth_failure: String,
    pub(crate) authentication_results: Vec<String>,
    /// For a DMARC failure (RFC 9991 §4): the checks that didn't pass for
    /// an aligned identity (`Identity-Alignment`: `dkim`, `spf`, or
    /// `none`), lowercase.
    pub(crate) unaligned: Vec<String>,
    /// The failed DKIM signature's domain, identity and selector
    /// (`DKIM-Domain`, `DKIM-Identity`, `DKIM-Selector`, RFC 6591 §3.2).
    pub(crate) dkim_domain: String,
    pub(crate) dkim_identity: String,
    pub(crate) dkim_selector: String,
    /// That signature, as the reported copy has it, asked for reports of
    /// its failures (`r=y`, RFC 6651 §3.1).
    pub(crate) requested: bool,
    /// The SPF record that failed (`SPF-DNS`, RFC 6591 §3.2).
    pub(crate) spf_dns: Vec<String>,
    /// What the receiver did with the message (`Delivery-Result`, RFC
    /// 6591 §3.2: delivered, spam, policy, reject or other).
    pub(crate) delivery_result: String,
    /// The reported message's own headers, from its copy in the report.
    pub(crate) original: Original,
}

/// The reported message, as its copy's headers say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Original {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) subject: String,
    pub(crate) date: String,
    pub(crate) message_id: String,
}

/// The kind of feedback (§7.3's registry).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Unwanted mail: spam.
    Abuse,
    /// Phishing or other fraud.
    Fraud,
    Virus,
    /// Mail marked as not spam after all (RFC 6430).
    NotSpam,
    /// Mail that failed DKIM, SPF or DMARC (RFC 6591).
    AuthFailure,
    #[default]
    Other,
}

impl Kind {
    fn of(text: &str) -> Self {
        match text.trim().to_ascii_lowercase().as_str() {
            "abuse" => Self::Abuse,
            "fraud" => Self::Fraud,
            "virus" => Self::Virus,
            "not-spam" => Self::NotSpam,
            "auth-failure" => Self::AuthFailure,
            _ => Self::Other,
        }
    }
    /// The registry's name, as translations select on it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Abuse => "abuse",
            Self::Fraud => "fraud",
            Self::Virus => "virus",
            Self::NotSpam => "not-spam",
            Self::AuthFailure => "auth-failure",
            Self::Other => "other",
        }
    }
}

/// The feedback report in `raw`, if it is one.
#[cfg(test)]
pub(crate) fn parse(raw: &[u8]) -> Option<FeedbackReport> {
    let mail = mailparse::parse_mail(raw).ok()?;
    from_mail(&mail)
}

/// The feedback report a parsed message is, if it is one: a
/// multipart/report whose report-type is feedback-report (§2), with a
/// message/feedback-report part, and the reported message (or its
/// headers) after it.
pub(crate) fn from_mail(mail: &ParsedMail) -> Option<FeedbackReport> {
    let report = find_report(mail, 0)?;
    let fields_part = report.subparts.iter().find(|p| {
        p.ctype
            .mimetype
            .eq_ignore_ascii_case("message/feedback-report")
    })?;
    let body = fields_part.get_body_raw().ok()?;
    let mut found = parse_fields(&body[..body.len().min(MAX_REPORT)])?;
    if let Some(copy) = report.subparts.iter().find(|p| {
        let kind = p.ctype.mimetype.to_ascii_lowercase();
        kind == "message/rfc822" || kind == "text/rfc822-headers"
    }) {
        let raw = copy.get_body_raw().unwrap_or_default();
        if let Ok((headers, _)) = mailparse::parse_headers(&raw[..raw.len().min(MAX_REPORT)]) {
            let headers = &headers[..headers.len().min(MAX_FIELDS)];
            found.original = original(headers);
            found.requested = found.check() == Check::Dkim && {
                let signatures: Vec<String> = headers
                    .iter()
                    .filter(|h| h.get_key_ref().eq_ignore_ascii_case("DKIM-Signature"))
                    .map(|h| h.get_value())
                    .collect();
                crate::sync::dkim_reports::requested(
                    signatures.iter().map(String::as_str),
                    &found.dkim_domain,
                    &found.dkim_selector,
                )
            };
        }
    }
    Some(found)
}

fn find_report<'a>(mail: &'a ParsedMail<'a>, depth: usize) -> Option<&'a ParsedMail<'a>> {
    let kind = mail.ctype.mimetype.to_ascii_lowercase();
    if kind == "multipart/report"
        && mail
            .ctype
            .params
            .get("report-type")
            .is_some_and(|t| t.eq_ignore_ascii_case("feedback-report"))
    {
        return Some(mail);
    }
    // Forwarded or signed, the report is a few levels down.
    if depth < MAX_DEPTH && kind.starts_with("multipart/") {
        return mail
            .subparts
            .iter()
            .take(MAX_PARTS)
            .find_map(|p| find_report(p, depth + 1));
    }
    None
}

/// The report part's fields (§3): `Feedback-Type`, `User-Agent` and
/// `Version` are required; without a feedback type it isn't one.
pub(crate) fn parse_fields(body: &[u8]) -> Option<FeedbackReport> {
    let (fields, _) = mailparse::parse_headers(body).ok()?;
    let mut report = FeedbackReport::default();
    let mut typed = false;
    let text = |v: String| crate::sync::health::clip(&v, MAX_TEXT);
    let push = |list: &mut Vec<String>, v: String| {
        if list.len() < MAX_REPEATED {
            list.push(text(v));
        }
    };
    // `type;value` fields (Reporting-MTA's mta-name-type): the value alone.
    let value = |v: String| match v.split_once(';') {
        Some((_, rest)) => rest.trim().to_owned(),
        None => v,
    };
    for field in fields.iter().take(MAX_FIELDS) {
        let v = field.get_value();
        match field.get_key().to_ascii_lowercase().as_str() {
            "feedback-type" => {
                report.kind = Kind::of(&v);
                typed = true;
            }
            "user-agent" => report.user_agent = text(v),
            "reporting-mta" => report.reporting_mta = text(value(v)),
            // §3.2: an address literal, `IPv6:` before an IPv6 address.
            "source-ip" => {
                let ip = v.trim();
                let bare = ip
                    .get(..5)
                    .filter(|tag| tag.eq_ignore_ascii_case("IPv6:"))
                    .map_or(ip, |_| &ip[5..]);
                report.source_ip = text(bare.to_owned());
            }
            "source-port" => report.source_port = v.trim().parse().ok(),
            "arrival-date" | "received-date" => report.arrival_date = text(v),
            "incidents" => report.incidents = v.trim().parse().ok(),
            "original-mail-from" => report.mail_from = text(unbracket(&v)),
            "original-rcpt-to" => push(&mut report.rcpt_to, unbracket(&v)),
            "reported-domain" => push(&mut report.domains, v),
            "reported-uri" => push(&mut report.uris, unbracket(&v)),
            "auth-failure" => report.auth_failure = text(v),
            "identity-alignment" => {
                report.unaligned = v
                    .split(',')
                    .map(|m| m.trim().to_ascii_lowercase())
                    .filter(|m| !m.is_empty())
                    .take(MAX_REPEATED)
                    .map(text)
                    .collect()
            }
            "dkim-domain" => report.dkim_domain = text(v),
            "dkim-identity" => report.dkim_identity = text(unbracket(&v)),
            "dkim-selector" => report.dkim_selector = text(v),
            "spf-dns" => push(&mut report.spf_dns, v),
            "delivery-result" => report.delivery_result = text(v.trim().to_ascii_lowercase()),
            "authentication-results" => push(&mut report.authentication_results, v),
            _ => {}
        }
    }
    typed.then_some(report)
}

/// What an authentication failure report's check was of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    Dkim,
    Other,
}

impl FeedbackReport {
    /// The failed check's name in the registry (RFC 6591 §3.3, RFC 9991),
    /// without the comment that may follow; empty where it isn't in it.
    pub(crate) fn failure(&self) -> &'static str {
        let word = self
            .auth_failure
            .split(|c: char| c.is_whitespace() || c == '(')
            .find(|w| !w.is_empty())
            .unwrap_or_default();
        ["adsp", "bodyhash", "revoked", "signature", "spf", "dmarc"]
            .into_iter()
            .find(|known| word.eq_ignore_ascii_case(known))
            .unwrap_or_default()
    }
    fn check(&self) -> Check {
        match self.failure() {
            "bodyhash" | "revoked" | "signature" => Check::Dkim,
            _ => Check::Other,
        }
    }
    /// The sending server's address, with its port where given: `ip:port`,
    /// or `[ip]:port` for IPv6.
    pub(crate) fn source(&self) -> String {
        match self.source_port {
            Some(port) if !self.source_ip.is_empty() => {
                let ip = self.source_ip.trim();
                if ip.contains(':') && !ip.starts_with('[') {
                    format!("[{ip}]:{port}")
                } else {
                    format!("{ip}:{port}")
                }
            }
            _ => self.source_ip.clone(),
        }
    }
}

/// An address or URI as fields write it, without its angle brackets.
fn unbracket(v: &str) -> String {
    let v = v.trim();
    v.strip_prefix('<')
        .and_then(|v| v.strip_suffix('>'))
        .unwrap_or(v)
        .to_owned()
}

/// The reported message's headers, from its copy (§2 (c)): the whole
/// message, or its headers alone.
fn original(headers: &[mailparse::MailHeader]) -> Original {
    let header = |name: &str| {
        headers
            .iter()
            .find(|h| h.get_key().eq_ignore_ascii_case(name))
            .map(|h| crate::sync::health::clip(&h.get_value(), MAX_TEXT))
            .unwrap_or_default()
    };
    Original {
        from: header("From"),
        to: header("To"),
        subject: header("Subject"),
        date: header("Date"),
        message_id: header("Message-ID"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// RFC 5965 Appendix B.2's example, folded and with CRLFs.
    const EXAMPLE: &str = "From: <abusedesk@example.com>\r\n\
Date: Thu, 8 Mar 2005 17:40:36 EDT\r\n\
Subject: FW: Earn money\r\n\
To: <abuse@example.net>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/report; report-type=feedback-report;\r\n\
\tboundary=\"part1_13d.2e68ed54_boundary\"\r\n\
\r\n\
--part1_13d.2e68ed54_boundary\r\n\
Content-Type: text/plain; charset=\"US-ASCII\"\r\n\
Content-Transfer-Encoding: 7bit\r\n\
\r\n\
This is an email abuse report for an email message received from IP\r\n\
192.0.2.1 on Thu, 8 Mar 2005 14:00:00 EDT.\r\n\
\r\n\
--part1_13d.2e68ed54_boundary\r\n\
Content-Type: message/feedback-report\r\n\
\r\n\
Feedback-Type: abuse\r\n\
User-Agent: SomeGenerator/1.0\r\n\
Version: 1\r\n\
Original-Mail-From: <somespammer@example.net>\r\n\
Original-Rcpt-To: <user@example.com>\r\n\
Arrival-Date: Thu, 8 Mar 2005 14:00:00 EDT\r\n\
Reporting-MTA: dns; mail.example.com\r\n\
Source-IP: 192.0.2.1\r\n\
Authentication-Results: mail.example.com;\r\n\
\tspf=fail smtp.mail=somespammer@example.com\r\n\
Reported-Domain: example.net\r\n\
Reported-Uri: http://example.net/earn_money.html\r\n\
Reported-Uri: mailto:user@example.com\r\n\
Removal-Recipient: user@example.com\r\n\
\r\n\
--part1_13d.2e68ed54_boundary\r\n\
Content-Type: message/rfc822\r\n\
Content-Disposition: inline\r\n\
\r\n\
From: <somespammer@example.net>\r\n\
Received: from mailserver.example.net (mailserver.example.net\r\n\
\t[192.0.2.1]) by example.com with ESMTP id M63d4137594e46;\r\n\
\tThu, 08 Mar 2005 14:00:00 -0400\r\n\
To: <Undisclosed Recipients>\r\n\
Subject: Earn money\r\n\
MIME-Version: 1.0\r\n\
Content-type: text/plain\r\n\
Message-ID: 8787KJKJ3K4J3K4J3K4J3.mail@example.net\r\n\
Date: Thu, 02 Sep 2004 12:31:03 -0500\r\n\
\r\n\
Spam Spam Spam\r\n\
--part1_13d.2e68ed54_boundary--\r\n";

    #[test]
    fn the_rfc_example_reads() {
        let report = parse(EXAMPLE.as_bytes()).unwrap();
        assert_eq!(report.kind, Kind::Abuse);
        assert_eq!(report.user_agent, "SomeGenerator/1.0");
        assert_eq!(report.reporting_mta, "mail.example.com");
        assert_eq!(report.source_ip, "192.0.2.1");
        assert_eq!(report.mail_from, "somespammer@example.net");
        assert_eq!(report.rcpt_to, ["user@example.com"]);
        assert_eq!(report.domains, ["example.net"]);
        assert_eq!(
            report.uris,
            [
                "http://example.net/earn_money.html",
                "mailto:user@example.com"
            ]
        );
        assert_eq!(report.authentication_results.len(), 1);
        assert!(report.authentication_results[0].contains("spf=fail"));
        assert_eq!(report.original.subject, "Earn money");
        assert_eq!(report.original.from, "<somespammer@example.net>");
        assert_eq!(report.original.date, "Thu, 02 Sep 2004 12:31:03 -0500");
        assert_eq!(report.incidents, None);
        assert_eq!(report.source_port, None);
        assert_eq!(report.source(), "192.0.2.1");
    }

    /// RFC 6692: the source port, beside the address.
    #[test]
    fn source_ports_follow_the_address() {
        let fields = "Feedback-Type: abuse\r\nSource-IP: 192.0.2.1\r\nSource-Port: 56789\r\n";
        let report = parse_fields(fields.as_bytes()).unwrap();
        assert_eq!(report.source_port, Some(56789));
        assert_eq!(report.source(), "192.0.2.1:56789");
        let v6 =
            parse_fields(b"Feedback-Type: abuse\r\nSource-IP: 2001:db8::1\r\nSource-Port: 25\r\n")
                .unwrap();
        assert_eq!(v6.source(), "[2001:db8::1]:25");
        let bad =
            parse_fields(b"Feedback-Type: abuse\r\nSource-IP: 192.0.2.1\r\nSource-Port: 70000\r\n")
                .unwrap();
        assert_eq!(bad.source(), "192.0.2.1");
        let alone = parse_fields(b"Feedback-Type: abuse\r\nSource-Port: 25\r\n").unwrap();
        assert_eq!(alone.source(), "");
    }

    /// RFC 6591: an authentication failure report, the reported message's
    /// headers alone.
    #[test]
    fn auth_failure_reports_name_the_check() {
        let raw = "Content-Type: multipart/report; report-type=feedback-report; boundary=b\r\n\r\n\
--b\r\nContent-Type: text/plain\r\n\r\nA DKIM failure.\r\n\
--b\r\nContent-Type: message/feedback-report\r\n\r\n\
Feedback-Type: auth-failure\r\nUser-Agent: Reporter/1\r\nVersion: 1\r\n\
Auth-Failure: dkim\r\nIncidents: 3\r\n\r\n\
--b\r\nContent-Type: text/rfc822-headers\r\n\r\n\
From: news@example.org\r\nSubject: Weekly\r\n\r\n\
--b--\r\n";
        let report = parse(raw.as_bytes()).unwrap();
        assert_eq!(report.kind, Kind::AuthFailure);
        assert_eq!(report.auth_failure, "dkim");
        assert_eq!(report.incidents, Some(3));
        assert_eq!(report.original.from, "news@example.org");
        assert_eq!(report.original.subject, "Weekly");
    }

    /// RFC 6651: the failed signature asked for the report, in the headers
    /// RFC 6591 §B's kind of report sends back.
    #[test]
    fn dkim_failure_reports_say_who_asked() {
        let report = |failure: &str, signatures: &str| {
            let raw = format!(
                "Content-Type: multipart/report; report-type=feedback-report; boundary=b\r\n\r\n\
--b\r\nContent-Type: message/feedback-report\r\n\r\n\
Feedback-Type: auth-failure\r\nUser-Agent: Reporter/1\r\nVersion: 1\r\n\
Auth-Failure: {failure}\r\nDKIM-Domain: example.com\r\nDKIM-Selector: jan2012\r\n\r\n\
--b\r\nContent-Type: text/rfc822-headers\r\n\r\n\
{signatures}From: news@example.com\r\n\r\n--b--\r\n"
            );
            parse(raw.as_bytes()).unwrap()
        };
        let asks = "DKIM-Signature: v=1; a=rsa-sha256; c=simple/simple;\r\n\td=example.com; s=jan2012; r=y;\r\n\th=from:to; bh=YJA=; b=jHF3\r\n";
        let found = report("bodyhash (changed on the way)", asks);
        assert_eq!(found.failure(), "bodyhash");
        assert!(found.requested);
        assert_eq!(found.original.from, "news@example.com");
        assert!(report("Signature", asks).requested);
        assert!(!report("spf", asks).requested);
        // Another signature's request isn't the failed one's.
        assert!(!report("signature", &asks.replace("jan2012", "feb")).requested);
        assert!(!report("signature", &asks.replace(" r=y;", "")).requested);
        assert!(!report("signature", "").requested);
        assert_eq!(report("local-policy", "").failure(), "");
    }

    /// RFC 9991: a DMARC failure report says which checks weren't aligned,
    /// and the failed signature's and SPF record's details.
    #[test]
    fn dmarc_failure_reports_say_what_wasnt_aligned() {
        let fields = "Feedback-Type: auth-failure\r\nUser-Agent: Reporter/1\r\nVersion: 1\r\n\
Auth-Failure: dmarc\r\nIdentity-Alignment: DKIM, spf\r\nDelivery-Result: Reject\r\n\
DKIM-Domain: example.com\r\nDKIM-Identity: <@example.com>\r\nDKIM-Selector: s1\r\n\
SPF-DNS: txt : example.com : \"v=spf1 -all\"\r\n";
        let report = parse_fields(fields.as_bytes()).unwrap();
        assert_eq!(report.auth_failure, "dmarc");
        assert_eq!(report.unaligned, ["dkim", "spf"]);
        assert_eq!(report.delivery_result, "reject");
        assert_eq!(
            (
                report.dkim_domain.as_str(),
                report.dkim_identity.as_str(),
                report.dkim_selector.as_str()
            ),
            ("example.com", "@example.com", "s1")
        );
        assert_eq!(report.spf_dns.len(), 1);
        let aligned =
            parse_fields(b"Feedback-Type: auth-failure\r\nIdentity-Alignment: none\r\n").unwrap();
        assert_eq!(aligned.unaligned, ["none"]);
    }

    /// Other reports, and a feedback report without its type, aren't one.
    #[test]
    fn other_messages_arent_feedback_reports() {
        assert!(parse(b"Content-Type: text/plain\r\n\r\nHi\r\n").is_none());
        let dsn = "Content-Type: multipart/report; report-type=delivery-status; boundary=b\r\n\r\n\
--b\r\nContent-Type: message/delivery-status\r\n\r\nReporting-MTA: dns; x\r\n\r\n--b--\r\n";
        assert!(parse(dsn.as_bytes()).is_none());
        let untyped = "Content-Type: multipart/report; report-type=feedback-report; boundary=b\r\n\r\n\
--b\r\nContent-Type: message/feedback-report\r\n\r\nUser-Agent: X/1\r\nVersion: 1\r\n\r\n--b--\r\n";
        assert!(parse(untyped.as_bytes()).is_none());
        // Forwarded inside another message's parts, it's still found.
        let forwarded = format!(
            "Content-Type: multipart/mixed; boundary=outer\r\n\r\n--outer\r\n{}\r\n--outer--\r\n",
            EXAMPLE.split_once("MIME-Version: 1.0\r\n").unwrap().1
        );
        assert_eq!(parse(forwarded.as_bytes()).unwrap().kind, Kind::Abuse);
    }

    #[test]
    fn repeated_fields_are_bounded() {
        let mut fields = String::from("Feedback-Type: fraud\r\n");
        for i in 0..100 {
            fields.push_str(&format!("Reported-Domain: d{i}.example\r\n"));
        }
        let report = parse_fields(fields.as_bytes()).unwrap();
        assert_eq!(report.kind, Kind::Fraud);
        assert_eq!(report.domains.len(), MAX_REPEATED);
    }
}
