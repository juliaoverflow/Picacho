//! RFC 8550 §3 and RFC 9598: the email addresses a certificate is for, and
//! the form addresses are compared in.
//!
//! Addresses with an ASCII local part are rfc822Name entries (RFC 5280
//! §4.2.1.6); those with a non-ASCII one are SmtpUTF8Mailbox otherNames
//! (RFC 9598 §3), whose domain is always in A-labels. The subject's PKCS#9
//! emailAddress is read too, as older certificates put the address there.
use super::der;
use openssl::x509::X509;

/// RFC 9598 §3: id-on-SmtpUTF8Mailbox, 1.3.6.1.5.5.7.8.9.
pub(super) const SMTP_UTF8_MAILBOX: &str = "1.3.6.1.5.5.7.8.9";
const UTF8_STRING: u8 = 0x0c;

/// `address` in the form certificates' addresses are compared in: the
/// domain in A-labels and lowercase (RFC 9598 §5's setup), and an ASCII
/// local part lowercased (RFC 8550 §3 compares it case-insensitively).
/// A non-ASCII local part is kept byte for byte: RFC 9598 §5 forbids case
/// folding or normalizing it.
pub(crate) fn key(address: &str) -> String {
    let address = address.trim();
    let address = address
        .strip_prefix('<')
        .and_then(|a| a.strip_suffix('>'))
        .unwrap_or(address);
    let Some((local, domain)) = address.rsplit_once('@') else {
        return address.to_lowercase();
    };
    let domain = idna::domain_to_ascii(domain).unwrap_or_else(|_| domain.to_lowercase());
    if local.is_ascii() {
        format!("{}@{domain}", local.to_ascii_lowercase())
    } else {
        format!("{local}@{domain}")
    }
}

/// A certificate's email addresses, each as `key` gives it: its
/// subjectAltName's rfc822Name and SmtpUTF8Mailbox entries, then its
/// subject's emailAddress.
pub(crate) fn of(cert: &X509) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |address: String| {
        if !out.contains(&address) {
            out.push(address);
        }
    };
    if let Some(names) = cert.subject_alt_names() {
        // rfc822Name is an IA5String: one with other bytes isn't an address.
        for email in names.iter().filter_map(|n| n.email()) {
            if email.is_ascii() && email.contains('@') {
                add(key(email));
            }
        }
    }
    for mailbox in smtp_utf8_mailboxes(cert) {
        add(mailbox);
    }
    for entry in cert
        .subject_name()
        .entries_by_nid(openssl::nid::Nid::PKCS9_EMAILADDRESS)
    {
        // RFC 8550 §3: an IA5String, at most 255 characters.
        if let Ok(e) = entry.data().to_string()
            && e.is_ascii()
            && e.len() <= 255
            && e.contains('@')
        {
            add(key(&e));
        }
    }
    out
}

/// The values of a certificate's SmtpUTF8Mailbox otherNames, each as
/// written (`None` for one that can't be read), however they are written.
fn mailbox_values(cert: &X509) -> Vec<Option<String>> {
    use x509_parser::extensions::GeneralName;
    let Ok(der) = cert.to_der() else {
        return Vec::new();
    };
    let Ok((_, parsed)) = x509_parser::parse_x509_certificate(&der) else {
        return Vec::new();
    };
    let Ok(Some(names)) = parsed.subject_alternative_name() else {
        return Vec::new();
    };
    names
        .value
        .general_names
        .iter()
        .filter_map(|name| match name {
            GeneralName::OtherName(oid, value) if oid.to_id_string() == SMTP_UTF8_MAILBOX => {
                Some(mailbox_text(value))
            }
            _ => None,
        })
        .collect()
}

/// Whether a certificate has SmtpUTF8Mailbox entries at all, as RFC 9598
/// writes them or not: OpenSSL's name constraint check misreads those
/// (`constraints`).
pub(super) fn has_mailbox(cert: &X509) -> bool {
    !mailbox_values(cert).is_empty()
}

/// The SmtpUTF8Mailbox entries of a certificate's subjectAltName that are
/// as RFC 9598 §3 says they must be (`conforming`), as written.
fn smtp_utf8_mailboxes(cert: &X509) -> Vec<String> {
    mailbox_values(cert)
        .into_iter()
        .flatten()
        .filter(|text| conforming(text))
        .collect()
}

/// An otherName's `[0] EXPLICIT` value, read as an SmtpUTF8Mailbox's
/// UTF8String, whether or not it is written as RFC 9598 says.
pub(super) fn mailbox_text(value: &[u8]) -> Option<String> {
    let explicit = der::single(value).ok()?;
    if explicit.tag != der::CONTEXT_0 {
        return None;
    }
    let mut inner = explicit.children().ok()?;
    let text = inner.read_tag(UTF8_STRING).ok()?;
    inner.finish().ok()?;
    std::str::from_utf8(text.value).ok().map(str::to_owned)
}

/// An otherName's value, read as an SmtpUTF8Mailbox as RFC 9598 writes it.
#[cfg(test)]
fn smtp_utf8_mailbox(value: &[u8]) -> Option<String> {
    mailbox_text(value).filter(|text| conforming(text))
}

/// RFC 9598 §3: a local part with non-ASCII characters (an ASCII one
/// belongs in an rfc822Name, and §5 says the two never match), no byte
/// order mark, and a domain of A-labels and NR-LDH labels, lowercase.
/// Comparison is octet for octet, so a domain in another form (U-labels,
/// as the obsolete RFC 8398 allowed, or capitals) would never match the
/// sender, and could slip past an authority's name constraints.
fn conforming(mailbox: &str) -> bool {
    let Some((local, domain)) = mailbox.rsplit_once('@') else {
        return false;
    };
    !local.is_empty()
        && !local.is_ascii()
        && !mailbox.contains('\u{feff}')
        && !mailbox.chars().any(char::is_control)
        && domain.is_ascii()
        && idna::domain_to_ascii(domain).is_ok_and(|d| d == domain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_compared_as_rfc_8550_and_9598_say() {
        // RFC 8550 §3: the domain, and an ASCII local part, ignore case.
        assert_eq!(key(" Ana@Example.ORG "), "ana@example.org");
        assert_eq!(key("<ana@example.org>"), "ana@example.org");
        // RFC 9598 §5: a U-label domain is compared as its A-label.
        assert_eq!(key("ana@大学.example.com"), "ana@xn--pss25c.example.com");
        assert_eq!(
            key("ana@XN--PSS25C.example.com"),
            "ana@xn--pss25c.example.com"
        );
        // A non-ASCII local part isn't folded or normalized.
        assert_eq!(key("Ünal@例え.jp"), "Ünal@xn--r8jz45g.jp");
        assert_ne!(key("Ünal@example.com"), key("ünal@example.com"));
        // NFC and NFD forms are different addresses.
        assert_ne!(key("u\u{308}@example.com"), key("ü@example.com"));
    }

    #[test]
    fn smtp_utf8_mailboxes_are_read_only_as_rfc_9598_writes_them() {
        // RFC 9598 Appendix B's example.
        let example = [
            0x0c, 0x1d, 0xe5, 0x8c, 0xbb, 0xe7, 0x94, 0x9f, 0x40, 0x78, 0x6e, 0x2d, 0x2d, 0x70,
            0x73, 0x73, 0x32, 0x35, 0x63, 0x2e, 0x65, 0x78, 0x61, 0x6d, 0x70, 0x6c, 0x65, 0x2e,
            0x63, 0x6f, 0x6d,
        ];
        let value = der::encode(der::CONTEXT_0, &[&example]);
        assert_eq!(
            smtp_utf8_mailbox(&value).as_deref(),
            Some("医生@xn--pss25c.example.com")
        );
        assert!(conforming("学生@elementary.school.example.com"));
        assert!(!conforming("student@example.com"), "ASCII local part");
        assert!(!conforming("学生@大学.example.com"), "U-label domain");
        assert!(!conforming("学生@Example.com"), "capitals");
        assert!(!conforming("\u{feff}学生@example.com"), "byte order mark");
        assert!(!conforming("学生@xn--zz.example.com"), "not an A-label");
        assert!(!conforming("学生"), "no domain");
        // Not UTF8String, or not wrapped as [0] EXPLICIT.
        let mut ia5 = example;
        ia5[0] = 0x16;
        assert!(smtp_utf8_mailbox(&der::encode(der::CONTEXT_0, &[&ia5])).is_none());
        assert!(smtp_utf8_mailbox(&example).is_none());
    }
}
