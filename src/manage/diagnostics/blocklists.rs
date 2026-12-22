//! The DNSBL row of the domain health table: what the blocklists
//! (`sync::dnsbl`) said, graded and worded.
use crate::sync::dnsbl::Report;
use crate::sync::domain_audit::Grade;

/// The most listings a row names.
const MOST_LISTINGS: usize = 8;

/// `report`'s grade and lines: any listing is bad; lists that didn't
/// answer their test entries aren't counted as clean.
pub(super) fn row(report: &Report) -> (Grade, Vec<String>) {
    let mut details = Vec::new();
    for listing in report.listings.iter().take(MOST_LISTINGS) {
        details.push(t!(
            "diagnostics-health-dnsbl-listed",
            subject = listing.subject.label(),
            list = listing.list
        ));
        if !listing.reason.is_empty() {
            details.push(listing.reason.clone());
        }
    }
    let grade = if !report.listings.is_empty() {
        Grade::Bad
    } else if report.usable.is_empty() {
        Grade::Unknown
    } else if report.subjects.is_empty() {
        details.push(t!("diagnostics-health-dnsbl-nothing").to_owned());
        Grade::Absent
    } else {
        details.push(t!(
            "diagnostics-health-dnsbl-clear",
            lists = report.usable.join(", ")
        ));
        Grade::Good
    };
    if !report.subjects.is_empty() {
        details.push(t!(
            "diagnostics-health-dnsbl-checked",
            subjects = report
                .subjects
                .iter()
                .map(|s| s.label())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !report.unusable.is_empty() {
        details.push(t!(
            "diagnostics-health-dnsbl-unusable",
            lists = report.unusable.join(", ")
        ));
    }
    (grade, details)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::dnsbl::{Listing, Subject};
    use std::prelude::v1::test;

    fn report() -> Report {
        Report {
            subjects: vec![
                Subject::Address("mx.example.com".into(), "203.0.114.25".parse().unwrap()),
                Subject::Domain("example.com".into()),
            ],
            usable: vec!["SpamCop", "Spamhaus DBL"],
            unusable: vec!["Spamhaus ZEN"],
            listings: Vec::new(),
        }
    }

    #[test]
    fn listings_are_bad_and_unanswered_lists_arent_clean() {
        let (grade, details) = row(&report());
        assert_eq!(grade, Grade::Good);
        assert!(details[0].contains("SpamCop, Spamhaus DBL"), "{details:?}");
        assert!(
            details
                .iter()
                .any(|d| d.contains("mx.example.com (203.0.114.25)"))
        );
        assert!(details.last().unwrap().contains("Spamhaus ZEN"));
        let mut listed = report();
        listed.listings.push(Listing {
            list: "SpamCop",
            subject: listed.subjects[0].clone(),
            codes: vec![std::net::Ipv4Addr::new(127, 0, 0, 2)],
            reason: "Blocked - see https://www.spamcop.net/bl.shtml?203.0.114.25".into(),
        });
        let (grade, details) = row(&listed);
        assert_eq!(grade, Grade::Bad);
        assert!(details[0].contains("SpamCop"));
        assert!(details[1].starts_with("Blocked"));
        let mut none = report();
        none.unusable.append(&mut none.usable);
        assert_eq!(row(&none).0, Grade::Unknown);
    }
}
