//! Reporting a message as abuse, by hand (Report Abuse in its menu): whom a
//! report may go to, and sending it in the Abuse Reporting Format (RFC 5965,
//! written by `sync::arf::compose`) as RFC 6650 §5 asks of reports nobody
//! arranged beforehand.
//!
//! Whom to report to is decided from what Picacho checked itself
//! (`auth::check`), never from what the message says of its sender:
//!
//! - the account's own mail provider first (§5.3: mail apps should leave
//!   reporting to it), at its own domain. Not for the big free ones: there,
//!   moving mail to Spam is how they are told;
//! - the domains whose DKIM signature verified, and the envelope sender's
//!   where SPF passed (§5.2: not where it failed), if the receiving server
//!   noted that sender. One that isn't the From domain comes first: it is likelier the service that sent the
//!   mail than the sender, who shouldn't be told (§5.3).
//!
//! Each is asked at `abuse@` (RFC 2142) its registered domain, unless that
//! domain takes no mail. Nothing is sent but what the person was shown and
//! confirmed: no rule, command or agent can report.
use super::*;
use crate::sync::arf::compose::{self, AbuseReport};
use crate::sync::mime::Details;

/// The most domains offered.
const MAX_RECIPIENTS: usize = 6;

/// Why a report may go to someone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// They run the account's mail.
    Provider,
    /// Their DKIM signature verified.
    Signed,
    /// SPF passed for their domain.
    Mailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipient {
    pub address: String,
    pub domain: String,
    pub reason: Reason,
}

/// A report ready to be looked at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbusePlan {
    /// Whom it may go to, the best choice first; empty where nobody could be
    /// told apart from a forgery.
    pub recipients: Vec<Recipient>,
    /// The account's provider is told by moving mail to Spam.
    pub spam_tells: bool,
    /// Whether the whole message can go, not only its headers.
    pub whole_fits: bool,
    /// The address the report is from.
    pub from: String,
    identity: String,
    /// The report, but for `domain` and `original`.
    pub report: AbuseReport,
    raw: Vec<u8>,
}

impl AbusePlan {
    /// The report as it goes to `recipient`.
    fn report_to(&self, recipient: &Recipient, whole: bool) -> AbuseReport {
        let whole = whole && self.whole_fits;
        AbuseReport {
            domain: recipient.domain.clone(),
            original: if whole {
                self.raw.clone()
            } else {
                compose::header_block(&self.raw).to_vec()
            },
            whole,
            ..self.report.clone()
        }
    }
}

/// The name registered under `domain`'s public suffix, ASCII, lowercase:
/// RFC 2142 §1 has role addresses there, not at each of its hosts.
fn registered(domain: &str) -> Option<String> {
    let ascii = idna::domain_to_ascii(domain.trim().trim_end_matches('.')).ok()?;
    psl::domain_str(&ascii)
        .filter(|d| crate::sync::mta_sts::is_domain(d))
        .map(str::to_owned)
}

fn address_domain(address: &str) -> Option<String> {
    registered(address.trim().rsplit_once('@')?.1)
}

/// The envelope sender the receiving server noted. A `Return-Path` below the
/// `Received` field it wrote as the message arrived was the sender's to
/// write.
fn noted_sender(raw: &[u8], details: &Details) -> Option<String> {
    let (headers, _) = mailparse::parse_headers(compose::header_block(raw)).ok()?;
    let ip = details.arrival.as_ref()?.ip?.to_string();
    headers
        .iter()
        .take_while(|h| {
            !(h.get_key_ref().eq_ignore_ascii_case("Received") && h.get_value().contains(&ip))
        })
        .find(|h| h.get_key_ref().eq_ignore_ascii_case("Return-Path"))
        .map(|h| {
            let path = h.get_value();
            path.trim().trim_matches(['<', '>']).trim().to_owned()
        })
}

/// Whom a message to `own` may be reported to, by `details` (checked).
/// `takes_mail` says whether a domain takes mail at all.
fn recipients(
    own: &str,
    details: &Details,
    takes_mail: impl Fn(&str) -> bool,
) -> (Vec<Recipient>, bool) {
    let own = address_domain(own);
    let free = own
        .as_deref()
        .is_some_and(|d| crate::manage::receipts::FREE_MAIL.contains(&d));
    // Only to put it after the others: anyone can write a From header.
    let from = crate::sync::smtp::recipients(&details.from)
        .ok()
        .and_then(|list| address_domain(&list.first()?.1));
    let mut verified: Vec<(String, Reason)> = Vec::new();
    // A signature over the start of the text alone vouches for less than
    // what would be reported.
    let signed = details.signed_by.iter().filter(|_| !details.partly_signed);
    let mailed = details.mailed_by.iter();
    for (domain, reason) in signed
        .map(|d| (d, Reason::Signed))
        .chain(mailed.map(|d| (d, Reason::Mailed)))
    {
        if let Some(domain) = registered(domain)
            && Some(&domain) != own.as_ref()
            && !verified.iter().any(|(d, _)| *d == domain)
        {
            verified.push((domain, reason));
        }
    }
    verified.sort_by_key(|(domain, _)| Some(domain) == from.as_ref());
    let provider = own
        .filter(|_| !free)
        .map(|domain| (domain, Reason::Provider));
    let found = provider
        .into_iter()
        .chain(verified)
        .take(MAX_RECIPIENTS)
        .filter(|(domain, _)| takes_mail(domain))
        .map(|(domain, reason)| Recipient {
            address: format!("abuse@{domain}"),
            domain,
            reason,
        })
        .collect();
    (found, free)
}

/// When the receiving server took the message in, from the date its own
/// `Received` field (the topmost) ends with, as RFC 5322 writes dates.
fn arrival_date(raw: &[u8]) -> Option<String> {
    use mailparse::MailHeaderMap as _;
    let (headers, _) = mailparse::parse_headers(compose::header_block(raw)).ok()?;
    let received = headers.get_first_value("Received")?;
    let at = mailparse::dateparse(received.rsplit_once(';')?.1.trim()).ok()?;
    Some(chrono::DateTime::from_timestamp(at, 0)?.to_rfc2822())
}

/// What the checks found, as `Authentication-Results` lists it (RFC 8601).
fn results(details: &Details) -> String {
    let mut out: Vec<String> = Vec::new();
    match details.dkim.as_deref() {
        Some("pass") => out.extend(
            details
                .signed_by
                .iter()
                .map(|domain| format!("dkim=pass header.d={domain}")),
        ),
        // RFC 8601 has no word for a key replaced since.
        Some(crate::sync::auth::UNVERIFIABLE) | None => {}
        Some(result) => out.push(format!("dkim={result}")),
    }
    if let Some(result) = &details.spf {
        out.push(match &details.mailed_by {
            Some(domain) => format!("spf={result} smtp.mailfrom={domain}"),
            None => format!("spf={result}"),
        });
    }
    if let Some(result) = details
        .dmarc
        .as_deref()
        .filter(|r| *r != crate::sync::auth::UNVERIFIABLE)
    {
        out.push(format!("dmarc={result}"));
    }
    out.join("; ")
}

/// Whether `domain` can take mail: not where it says it takes none (RFC
/// 7505), or names no mail server. A lookup that failed doesn't rule it out.
fn takes_mail(domain: &str) -> bool {
    // Tests stay off the network.
    cfg!(test)
        || crate::sync::auth::mx_hosts(domain)
            .map_or(true, |hosts| hosts.iter().any(|host| !host.is_empty()))
}

impl Backend {
    /// What reporting `m` would send, and to whom. Checks who sent it (as
    /// Check sender does, looking their records up in DNS). Blocks.
    pub fn plan_abuse_report(&self, a: &Account, m: &Mail) -> Result<AbusePlan> {
        ensure!(
            m.account == a.id,
            t!("manage-backend-message-belongs-to-another-account")
        );
        ensure!(
            !m.partial && m.size as usize <= large::MAX_DOWNLOAD,
            t!("manage-extras-this-message-is-too-large-to")
        );
        let _route = crate::sync::proxy::scope(&a.id);
        let raw = self.portable(a, m)?;
        let mut details = crate::sync::mime::details(&raw, self.decrypts(a, &raw));
        // Tests stay off the network.
        if !cfg!(test) {
            crate::sync::auth::check(&raw, &mut details);
        }
        Ok(plan(a, m, &raw, &details, takes_mail))
    }

    /// Sends the report `plan` made of `m` to one of its recipients, with the
    /// whole message or its headers alone, as the account's other mail is
    /// sent.
    pub fn send_abuse_report(
        &self,
        a: &Account,
        plan: &AbusePlan,
        recipient: &Recipient,
        whole: bool,
    ) -> Result<()> {
        ensure!(
            plan.recipients.contains(recipient),
            t!("abuse-report-nobody")
        );
        let draft = Draft {
            id: uuid::Uuid::new_v4().to_string(),
            account: a.id.clone(),
            identity: plan.identity.clone(),
            to: recipient.address.clone(),
            // RFC 5965 §2: the message's own, but for a forward's prefix.
            subject: format!("FW: {}", plan.report.subject),
            abuse_report: Some(Box::new(plan.report_to(recipient, whole))),
            ..Draft::default()
        };
        self.send(a, &draft)
    }
}

/// `plan_abuse_report`, once `m`'s source (`raw`) was read and checked;
/// `takes_mail` as in `recipients`.
pub(crate) fn plan(
    a: &Account,
    m: &Mail,
    raw: &[u8],
    details: &Details,
    takes_mail: impl Fn(&str) -> bool,
) -> AbusePlan {
    let raw = archive::crlf(raw);
    let identity = redirect::redirecting_identity(a, m);
    let from = identity.map_or(&a.email, |i| &i.email).trim().to_owned();
    let mail_from = noted_sender(&raw, details);
    let mut details = details.clone();
    if details.return_path.is_some() && mail_from.is_none() {
        details.mailed_by = None;
        details.spf = None;
    }
    let (recipients, spam_tells) = recipients(&from, &details, takes_mail);
    let report = AbuseReport {
        mail_from,
        rcpt_to: from.clone(),
        arrival_date: arrival_date(&raw).unwrap_or_default(),
        source_ip: details.arrival.as_ref().and_then(|arrival| arrival.ip),
        results: results(&details),
        subject: details
            .subject
            .chars()
            .filter(|c| !c.is_control())
            .collect(),
        message_id: details.message_id.clone(),
        ..AbuseReport::default()
    };
    AbusePlan {
        recipients,
        spam_tells,
        whole_fits: compose::fits(&raw),
        from,
        identity: identity.map(|i| i.id.clone()).unwrap_or_default(),
        report,
        raw,
    }
}

#[cfg(test)]
#[path = "abuse_reports_tests.rs"]
mod tests;
