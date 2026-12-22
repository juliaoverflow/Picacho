//! A report in XARF (github.com/abusix/xarf, version 3 as of commit cc1a6e6,
//! which RFC 9477 cites), for a sender that asks for it: JSON in the place
//! of a feedback report's original message.
use super::compose::{AbuseReport, Attached};
use base64::Engine as _;
use lettre::message::header::{ContentDisposition, ContentTransferEncoding, ContentType};
use lettre::message::{Body, SinglePart};
use serde_json::json;

const FILE: &str = "xarf.json";

fn mailbox(address: &str) -> bool {
    address.is_ascii() && address.parse::<lettre::Address>().is_ok()
}

/// `report` as XARF's Spam report. `None` without what its schema requires:
/// the sending server's address and a date.
pub(super) fn json(report: &AbuseReport) -> Option<serde_json::Value> {
    let date = chrono::DateTime::parse_from_rfc2822(&report.arrival_date).ok()?;
    let mut reporter = json!({"ReporterType": "Person"});
    let mut about = json!({
        "ReportClass": "Activity",
        "ReportType": "Spam",
        "Date": date.to_utc().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        "SourceIp": report.source_ip?.to_string(),
        "Samples": [{
            "ContentType": report.attached.media_type(),
            "Base64Encoded": true,
            "Description": match report.attached {
                Attached::Whole => "The message",
                Attached::Headers => "The message's headers",
                Attached::Identifiers => "The message's identifiers",
            },
            "Payload": base64::engine::general_purpose::STANDARD.encode(&report.original),
        }],
    });
    if mailbox(&report.rcpt_to) {
        reporter["ReporterContactEmail"] = json!(report.rcpt_to);
        about["SmtpRcptToAddress"] = json!(report.rcpt_to);
    }
    if let Some(from) = report.mail_from.as_deref().filter(|a| mailbox(a)) {
        about["SmtpMailFromAddress"] = json!(from);
    }
    Some(json!({
        "Version": "3",
        "ReporterInfo": reporter,
        // Not for passing on: it says who complained.
        "Disclosure": false,
        "Report": about,
    }))
}

pub(super) fn part(json: &serde_json::Value) -> SinglePart {
    SinglePart::builder()
        .header(
            ContentType::parse(&format!("application/json; name={FILE}"))
                .expect("a valid content type"),
        )
        .header(ContentDisposition::attachment(FILE))
        .body(
            Body::new_with_encoding(json.to_string(), ContentTransferEncoding::Base64)
                .expect("base64 takes anything"),
        )
}
