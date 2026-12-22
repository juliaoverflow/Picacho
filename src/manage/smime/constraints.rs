//! RFC 9598 §6 (and RFC 9549 §2.2): an authority's rfc822Name name
//! constraints cover SmtpUTF8Mailbox addresses too, compared by their
//! domain in A-labels, the local part left out.
//!
//! OpenSSL applies them, but compares the address's domain with the
//! constraint turned into U-labels (the obsolete RFC 8398's way), so a
//! certificate RFC 9598 allows (`学生@xn--pss25c.example.com` under
//! `xn--pss25c.example.com`) fails. For a certificate with such addresses,
//! the chain is verified with OpenSSL letting through only that error at
//! the certificate itself, and the certificate's names are then checked
//! here against the constraints of every authority above it.
use super::der;
use foreign_types::ForeignTypeRef as _;
use openssl::error::ErrorStack;
use openssl::stack::Stack;
use openssl::x509::store::X509StoreRef;
use openssl::x509::{X509, X509StoreContext, X509StoreContextRef};
use std::ffi::{c_char, c_int, c_void};
use x509_parser::extensions::GeneralName;

/// x509_vfy.h's X509_V_ERR_PERMITTED_VIOLATION and
/// X509_V_ERR_EXCLUDED_VIOLATION.
const PERMITTED_VIOLATION: c_int = 47;
const EXCLUDED_VIOLATION: c_int = 48;
/// x509_vfy.h's X509_V_ERR_INVALID_PURPOSE.
const INVALID_PURPOSE: c_int = 26;

// Not in openssl-sys; libcrypto, which openssl-sys links, has them.
unsafe extern "C" {
    fn X509_STORE_CTX_set_verify_cb(
        ctx: *mut c_void,
        cb: Option<unsafe extern "C" fn(c_int, *mut c_void) -> c_int>,
    );
    fn X509_STORE_CTX_get_error(ctx: *mut c_void) -> c_int;
    fn X509_STORE_CTX_get_error_depth(ctx: *mut c_void) -> c_int;
    fn X509_STORE_CTX_set_default(ctx: *mut c_void, name: *const c_char) -> c_int;
}

/// Whether the error OpenSSL stopped at is one of `errors`, at the
/// certificate being verified (depth 0) and not one above it.
///
/// # Safety
/// `ctx` is the X509_STORE_CTX a verify callback was called with.
unsafe fn at_the_certificate(ctx: *mut c_void, errors: &[c_int]) -> bool {
    // SAFETY: as the caller promises.
    unsafe {
        X509_STORE_CTX_get_error_depth(ctx) == 0 && errors.contains(&X509_STORE_CTX_get_error(ctx))
    }
}

/// Lets through a name constraint violation at the certificate being
/// verified, and nothing else: `within` checks those names.
unsafe extern "C" fn constraints_checked_later(ok: c_int, ctx: *mut c_void) -> c_int {
    // SAFETY: OpenSSL calls this with the context being verified.
    let later = unsafe { at_the_certificate(ctx, &[PERMITTED_VIOLATION, EXCLUDED_VIOLATION]) };
    c_int::from(ok != 0 || later)
}

/// Lets through the certificate's own purpose: OpenSSL's signing one isn't
/// asked for, and its encrypting one wants keyEncipherment, where RFC 8410
/// §5 and RFC 5753 have an X25519 or EC certificate say keyAgreement.
/// `verified_chain` checked it.
unsafe extern "C" fn purpose_checked_here(ok: c_int, ctx: *mut c_void) -> c_int {
    // SAFETY: OpenSSL calls this with the context being verified.
    let ours = unsafe { at_the_certificate(ctx, &[INVALID_PURPOSE]) };
    c_int::from(ok != 0 || ours)
}

/// Both of the above.
unsafe extern "C" fn constraints_and_purpose(ok: c_int, ctx: *mut c_void) -> c_int {
    let checked = [PERMITTED_VIOLATION, EXCLUDED_VIOLATION, INVALID_PURPOSE];
    // SAFETY: OpenSSL calls this with the context being verified.
    c_int::from(ok != 0 || unsafe { at_the_certificate(ctx, &checked) })
}

/// What a certificate is verified for, as CMS_verify and CMS_encrypt do.
#[derive(Clone, Copy)]
pub(super) enum Purpose {
    Sign,
    Encrypt,
}

impl Purpose {
    fn name(self) -> &'static std::ffi::CStr {
        match self {
            // OpenSSL 3.0 has no "smime_encrypt" to look up. Above
            // the certificate itself, whose own purpose isn't left to
            // OpenSSL (`purpose_checked_here`), the two ask the same.
            Self::Sign | Self::Encrypt => c"smime_sign",
        }
    }
}

/// Runs `then` on a context set up to verify `cert` against `store`, with
/// `untrusted` to build the chain from, for `purpose` where given. For a
/// certificate with SmtpUTF8Mailbox addresses, OpenSSL's own name
/// constraint errors at it are let through (`constraints_checked_later`):
/// a caller that relies on its names checks them with `within`.
pub(super) fn verify_with<T>(
    store: &X509StoreRef,
    cert: &X509,
    untrusted: &[X509],
    purpose: Option<Purpose>,
    then: impl FnOnce(&mut X509StoreContextRef) -> Result<T, ErrorStack>,
) -> Option<T> {
    let international = super::address::has_mailbox(cert);
    let mut stack = Stack::new().ok()?;
    for c in untrusted {
        stack.push(c.clone()).ok()?;
    }
    let mut context = X509StoreContext::new().ok()?;
    context
        .init(store, cert, &stack, |c| {
            let raw = c.as_ptr().cast::<c_void>();
            // SAFETY: `raw` is the context just initialized, alive for
            // this closure; the purpose names are OpenSSL's own.
            unsafe {
                if let Some(purpose) = purpose
                    && X509_STORE_CTX_set_default(raw, purpose.name().as_ptr()) != 1
                {
                    return Err(ErrorStack::get());
                }
                let encrypting = matches!(purpose, Some(Purpose::Encrypt));
                let lenient: Option<unsafe extern "C" fn(c_int, *mut c_void) -> c_int> =
                    match (international, encrypting) {
                        (true, true) => Some(constraints_and_purpose),
                        (true, false) => Some(constraints_checked_later),
                        (false, true) => Some(purpose_checked_here),
                        (false, false) => None,
                    };
                if lenient.is_some() {
                    X509_STORE_CTX_set_verify_cb(raw, lenient);
                }
            }
            then(c)
        })
        .ok()
}

/// `cert`'s chain, verified against `store` for `purpose` with its names
/// within every authority's constraints (RFC 5280 §4.2.1.10, RFC 9598 §6);
/// `None` where it doesn't verify. For encrypting, `cert`'s own key usage
/// is checked by `profile::for_encrypting`.
pub(super) fn verified_chain(
    store: &X509StoreRef,
    cert: &X509,
    untrusted: &[X509],
    purpose: Purpose,
) -> Option<Vec<X509>> {
    if matches!(purpose, Purpose::Encrypt) && !super::profile::for_encrypting(cert) {
        return None;
    }
    let untrusted: Vec<X509> = untrusted
        .iter()
        .filter(|c| !super::no_rev_avail::invalid(c))
        .cloned()
        .collect();
    let chain = verify_with(store, cert, &untrusted, Some(purpose), |c| {
        let ok = c.verify_cert()?;
        Ok(ok.then(|| {
            c.chain()
                .map(|s| s.iter().map(|x| x.to_owned()).collect::<Vec<_>>())
                .unwrap_or_default()
        }))
    })??;
    let international = super::address::has_mailbox(cert);
    (!international || within(cert, chain.get(1..).unwrap_or_default())).then_some(chain)
}

/// The kinds of name a constraint is for (RFC 5280 §4.2.1.10).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Directory,
    Mail,
    Dns,
    Ip,
    Uri,
    /// x400Address, ediPartyName, registeredID, other otherNames: never
    /// checked here.
    Other,
}

/// One of a certificate's names, as constraints are compared with it.
enum Name<'a> {
    /// A distinguished name's RDNs, each as its DER.
    Directory(Vec<&'a [u8]>),
    /// An address: rfc822Name or emailAddress (`international` false),
    /// or SmtpUTF8Mailbox, its domain in lowercase A-labels.
    Mail {
        local: String,
        domain: String,
        international: bool,
    },
    Dns(String),
    Ip(&'a [u8]),
    /// A URI's host, where it has one.
    Uri(Option<String>),
    Other,
    /// A name of this kind that can't be read: any constraint of its kind
    /// fails it.
    Unreadable(Kind),
}

impl Name<'_> {
    fn kind(&self) -> Kind {
        match self {
            Self::Directory(_) => Kind::Directory,
            Self::Mail { .. } => Kind::Mail,
            Self::Dns(_) => Kind::Dns,
            Self::Ip(_) => Kind::Ip,
            Self::Uri(_) => Kind::Uri,
            Self::Other => Kind::Other,
            Self::Unreadable(kind) => *kind,
        }
    }
}

fn kind_of(base: &GeneralName<'_>) -> Kind {
    match base {
        GeneralName::DirectoryName(_) => Kind::Directory,
        GeneralName::RFC822Name(_) => Kind::Mail,
        GeneralName::DNSName(_) => Kind::Dns,
        GeneralName::IPAddress(_) => Kind::Ip,
        GeneralName::URI(_) => Kind::Uri,
        _ => Kind::Other,
    }
}

/// A Name's RDNs, each as its DER.
fn rdns(raw: &[u8]) -> Option<Vec<&[u8]>> {
    let mut reader = der::single(raw).ok()?.children().ok()?;
    let mut out = Vec::new();
    while !reader.is_empty() {
        out.push(reader.read().ok()?.raw);
    }
    Some(out)
}

fn mail(address: &str, international: bool) -> Name<'static> {
    let Some((local, domain)) = address.rsplit_once('@') else {
        return Name::Unreadable(Kind::Mail);
    };
    let domain = if international {
        match idna::domain_to_ascii(domain) {
            Ok(d) => d,
            Err(_) => return Name::Unreadable(Kind::Mail),
        }
    } else {
        domain.to_ascii_lowercase()
    };
    Name::Mail {
        local: local.to_owned(),
        domain,
        international,
    }
}

/// A host name OpenSSL takes a common name for (its cn2dnsid): letters,
/// digits, hyphens and at least one dot.
fn looks_like_host(cn: &str) -> bool {
    cn.contains('.')
        && !cn.starts_with('.')
        && !cn.ends_with('.')
        && cn
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
}

/// Every name of a certificate the constraints apply to: its subject, the
/// subject's emailAddress, its subjectAltName entries, and, where it has
/// no dNSName, a common name that looks like a host (as OpenSSL does).
fn names<'a>(cert: &'a x509_parser::certificate::X509Certificate<'a>) -> Option<Vec<Name<'a>>> {
    let mut out = Vec::new();
    let subject = cert.subject();
    let subject_rdns = rdns(subject.as_raw())?;
    if !subject_rdns.is_empty() {
        out.push(Name::Directory(subject_rdns));
    }
    for email in subject.iter_email() {
        out.push(match email.as_str() {
            Ok(e) => mail(e, false),
            Err(_) => Name::Unreadable(Kind::Mail),
        });
    }
    let alt = cert.subject_alternative_name().ok()?;
    for name in alt.iter().flat_map(|a| a.value.general_names.iter()) {
        out.push(match name {
            GeneralName::RFC822Name(e) => mail(e, false),
            GeneralName::OtherName(oid, value)
                if oid.to_id_string() == super::address::SMTP_UTF8_MAILBOX =>
            {
                match super::address::mailbox_text(value) {
                    Some(text) => mail(&text, true),
                    None => Name::Unreadable(Kind::Mail),
                }
            }
            GeneralName::DNSName(d) => Name::Dns(d.to_ascii_lowercase()),
            GeneralName::IPAddress(ip) => Name::Ip(ip),
            GeneralName::URI(uri) => Name::Uri(
                url::Url::parse(uri)
                    .ok()
                    .and_then(|u| u.host_str().map(str::to_ascii_lowercase)),
            ),
            GeneralName::DirectoryName(dn) => match rdns(dn.as_raw()) {
                Some(r) => Name::Directory(r),
                None => Name::Unreadable(Kind::Directory),
            },
            _ => Name::Other,
        });
    }
    if !out.iter().any(|n| matches!(n, Name::Dns(_))) {
        for cn in subject.iter_common_name() {
            if let Ok(cn) = cn.as_str()
                && looks_like_host(cn)
            {
                out.push(Name::Dns(cn.to_ascii_lowercase()));
            }
        }
    }
    Some(out)
}

/// RFC 5280 §4.2.1.10: a domain within a constraint for hosts: the host
/// itself, or with a leading period, any domain under it.
fn host_within(host: &str, constraint: &str) -> bool {
    if constraint.starts_with('.') {
        host.len() > constraint.len()
            && host
                .get(host.len() - constraint.len()..)
                .is_some_and(|tail| tail.eq_ignore_ascii_case(constraint))
    } else {
        host.eq_ignore_ascii_case(constraint)
    }
}

fn matches(name: &Name<'_>, base: &GeneralName<'_>) -> bool {
    match (name, base) {
        (Name::Directory(rdns_of_name), GeneralName::DirectoryName(c)) => {
            rdns(c.as_raw()).is_some_and(|c| rdns_of_name.starts_with(&c))
        }
        (
            Name::Mail {
                local,
                domain,
                international,
            },
            GeneralName::RFC822Name(c),
        ) => match c.rsplit_once('@') {
            // RFC 9598 §6: a mailbox constraint's local part is left out
            // for an SmtpUTF8Mailbox; RFC 9549 §2.2 deprecates them.
            Some((_, c_domain)) if *international => host_within(domain, c_domain),
            Some((c_local, c_domain)) => local == c_local && domain.eq_ignore_ascii_case(c_domain),
            None => host_within(domain, c),
        },
        (Name::Dns(host), GeneralName::DNSName(c)) => {
            let c = c.trim_start_matches('.');
            c.is_empty()
                || host.eq_ignore_ascii_case(c)
                || host
                    .strip_suffix(&c.to_ascii_lowercase())
                    .is_some_and(|rest| rest.ends_with('.'))
        }
        (Name::Ip(ip), GeneralName::IPAddress(c)) => {
            let (address, mask) = c.split_at(c.len() / 2);
            c.len() == ip.len() * 2
                && ip
                    .iter()
                    .zip(address)
                    .zip(mask)
                    .all(|((i, a), m)| i & m == a & m)
        }
        (Name::Uri(host), GeneralName::URI(c)) => {
            host.as_deref().is_some_and(|h| host_within(h, c))
        }
        _ => false,
    }
}

/// Whether `leaf`'s names are within the name constraints of each of
/// `authorities` (the chain above it): of each kind an authority permits
/// some of, every name is within one, and none is within one it excludes.
/// A kind not understood here, constrained where the certificate has
/// such a name, isn't within.
pub(super) fn within(leaf: &X509, authorities: &[X509]) -> bool {
    let Ok(leaf_der) = leaf.to_der() else {
        return false;
    };
    let Ok((_, parsed)) = x509_parser::parse_x509_certificate(&leaf_der) else {
        return false;
    };
    let Some(names) = names(&parsed) else {
        return false;
    };
    for authority in authorities {
        let Ok(der) = authority.to_der() else {
            return false;
        };
        let Ok((_, authority)) = x509_parser::parse_x509_certificate(&der) else {
            return false;
        };
        let constraints = match authority.name_constraints() {
            Ok(Some(c)) => c.value,
            Ok(None) => continue,
            Err(_) => return false,
        };
        let permitted: Vec<&GeneralName<'_>> = constraints
            .permitted_subtrees
            .iter()
            .flatten()
            .map(|s| &s.base)
            .collect();
        let excluded: Vec<&GeneralName<'_>> = constraints
            .excluded_subtrees
            .iter()
            .flatten()
            .map(|s| &s.base)
            .collect();
        for name in &names {
            let kind = name.kind();
            let allowed: Vec<_> = permitted.iter().filter(|b| kind_of(b) == kind).collect();
            let refused: Vec<_> = excluded.iter().filter(|b| kind_of(b) == kind).collect();
            if matches!(name, Name::Other | Name::Unreadable(_)) {
                if !allowed.is_empty() || !refused.is_empty() {
                    return false;
                }
                continue;
            }
            if !allowed.is_empty() && !allowed.iter().any(|b| matches(name, b)) {
                return false;
            }
            if refused.iter().any(|b| matches(name, b)) {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mailbox(address: &str) -> Name<'static> {
        mail(address, true)
    }

    #[test]
    fn international_addresses_are_within_constraints_by_their_domain() {
        let c = |s: &'static str| GeneralName::RFC822Name(s);
        let doctor = mailbox("医生@xn--pss25c.example.com");
        assert!(matches(&doctor, &c("xn--pss25c.example.com")));
        assert!(matches(&doctor, &c("XN--PSS25C.example.com")));
        assert!(matches(&doctor, &c(".example.com")));
        assert!(!matches(&doctor, &c("example.com")));
        assert!(!matches(&doctor, &c(".xn--pss25c.example.com")));
        // A mailbox constraint's local part is left out for it.
        assert!(matches(&doctor, &c("root@xn--pss25c.example.com")));
        let ascii = mail("student@xn--pss25c.example.com", false);
        assert!(matches(&ascii, &c("student@XN--pss25c.example.com")));
        assert!(!matches(&ascii, &c("Student@xn--pss25c.example.com")));
        assert!(!matches(&ascii, &c("root@xn--pss25c.example.com")));
        // A U-label domain is compared as its A-label.
        assert!(matches(
            &mailbox("医生@大学.example.com"),
            &c("xn--pss25c.example.com")
        ));
    }

    #[test]
    fn other_kinds_of_constraints_are_compared_as_rfc_5280_says() {
        let dns = Name::Dns("mail.example.com".into());
        assert!(matches(&dns, &GeneralName::DNSName("example.com")));
        assert!(matches(&dns, &GeneralName::DNSName("")));
        assert!(!matches(&dns, &GeneralName::DNSName("ample.com")));
        let ip = [192u8, 0, 2, 7];
        let net = [192u8, 0, 2, 0, 255, 255, 255, 0];
        assert!(matches(&Name::Ip(&ip), &GeneralName::IPAddress(&net)));
        assert!(!matches(
            &Name::Ip(&[198, 51, 100, 7]),
            &GeneralName::IPAddress(&net)
        ));
        let uri = Name::Uri(Some("www.example.com".into()));
        assert!(matches(&uri, &GeneralName::URI(".example.com")));
        assert!(!matches(&uri, &GeneralName::URI("example.com")));
        assert!(!looks_like_host("Ana Example") && looks_like_host("mail.example.com"));
    }
}
