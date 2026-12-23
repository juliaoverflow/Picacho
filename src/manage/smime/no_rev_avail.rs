//! RFC 9608: certificates whose authority says it publishes no revocation
//! information for them (noRevAvail). Their revocation isn't checked, and
//! one that carries the extension and contradicts it is invalid.
use openssl::x509::X509Ref;
use x509_parser::certificate::X509Certificate;
use x509_parser::extensions::ParsedExtension;
use x509_parser::oid_registry::{Oid, asn1_rs::oid};

/// §2: id-ce-noRevAvail.
const NO_REV_AVAIL: Oid<'static> = oid!(2.5.29.56);
/// RFC 6960 §4.2.2.2.1: id-pkix-ocsp-nocheck, on OCSP responders'
/// certificates.
const OCSP_NOCHECK: Oid<'static> = oid!(1.3.6.1.5.5.7.48.1.5);
const CRL_DISTRIBUTION_POINTS: Oid<'static> = oid!(2.5.29.31);
const FRESHEST_CRL: Oid<'static> = oid!(2.5.29.46);
const AUTHORITY_INFO_ACCESS: Oid<'static> = oid!(1.3.6.1.5.5.7.1.1);
/// id-ad-ocsp, an Authority Information Access method.
const OCSP: Oid<'static> = oid!(1.3.6.1.5.5.7.48.1);
/// Both extensions' value: a DER NULL.
const NULL: &[u8] = &[0x05, 0x00];

fn values<'a>(cert: &'a X509Certificate<'_>, oid: &Oid<'_>) -> Vec<&'a [u8]> {
    cert.extensions()
        .iter()
        .filter(|e| e.oid == *oid)
        .map(|e| e.value)
        .collect()
}

/// §3: whether `cert` carries noRevAvail and is invalid for it: it is an
/// authority's, or says where its revocation is published after all. So is
/// one whose noRevAvail is there twice or isn't the NULL it must be.
pub(super) fn contradicts_itself(cert: &X509Certificate<'_>) -> bool {
    match values(cert, &NO_REV_AVAIL)[..] {
        [] => return false,
        [NULL] => {}
        _ => return true,
    }
    authority(cert)
        || cert.extensions().iter().any(|e| {
            e.oid == CRL_DISTRIBUTION_POINTS
                || e.oid == FRESHEST_CRL
                || (e.oid == AUTHORITY_INFO_ACCESS
                    && match e.parsed_extension() {
                        ParsedExtension::AuthorityInfoAccess(access) => {
                            access.accessdescs.iter().any(|a| a.access_method == OCSP)
                        }
                        _ => true,
                    })
        })
}

/// `contradicts_itself`, for a certificate OpenSSL read.
pub(crate) fn invalid(cert: &X509Ref) -> bool {
    parsed(cert, contradicts_itself).unwrap_or(true)
}

/// §4: whether `cert`'s revocation isn't to be checked: it validly carries
/// noRevAvail, or is an OCSP responder's with ocsp-nocheck.
///
/// §4 names ocsp-nocheck without saying whose, but §1 has it for responders
/// only, as RFC 6960 §4.2.2.2.1 defines it. On any other certificate it
/// says nothing, and checking that one all the same is allowed (RFC 5280
/// §6.2).
pub(crate) fn skips_revocation(cert: &X509Ref) -> bool {
    parsed(cert, |c| {
        !contradicts_itself(c)
            && (!values(c, &NO_REV_AVAIL).is_empty()
                || (values(c, &OCSP_NOCHECK) == [NULL] && responder(c)))
    })
    .unwrap_or(false)
}

/// Whether `cert` is an OCSP responder's (RFC 6960 §4.2.2.2), and not an
/// authority's.
fn responder(cert: &X509Certificate<'_>) -> bool {
    let signs_ocsp = matches!(cert.extended_key_usage(), Ok(Some(u)) if u.value.ocsp_signing);
    signs_ocsp && !authority(cert)
}

fn authority(cert: &X509Certificate<'_>) -> bool {
    match cert.basic_constraints() {
        Ok(found) => found.is_some_and(|c| c.value.ca),
        Err(_) => true,
    }
}

fn parsed<T>(cert: &X509Ref, then: impl FnOnce(&X509Certificate<'_>) -> T) -> Option<T> {
    let der = cert.to_der().ok()?;
    let (_, cert) = x509_parser::parse_x509_certificate(&der).ok()?;
    Some(then(&cert))
}
