//! Who the server takes this sign-in for (RFC 4532), to show in the
//! directory's settings: with Kerberos or a client certificate nothing
//! else says, and a name can be mapped to another.
use super::*;

pub(super) const WHO_AM_I: &str = "1.3.6.1.4.1.4203.1.11.3";
/// The longest identity read, in octets; `shown` cuts what is shown.
const MAX_IDENTITY: usize = 4096;

impl Session {
    /// The authorization identity: empty for no one (anonymous). Only
    /// once a bind is over (RFC 4532 §3).
    pub(super) fn who_am_i(&mut self) -> Result<String> {
        let mut op = Vec::new();
        ber::constructed(&mut op, EXTENDED_REQUEST, |c| {
            ber::tlv(c, REQUEST_NAME, WHO_AM_I.as_bytes());
        });
        let (outcome, value) = self.extended(&op)?;
        if outcome.code != SUCCESS {
            return Err(outcome.error(""));
        }
        // Anonymous is said with an empty value; none at all says nothing.
        identity(&value.ok_or_else(malformed)?)
    }
}

/// An authzId (RFC 4513 §5.2.1.8) as shown: the DN of `dn:…`, the name of
/// `u:…`, or what another form says whole.
fn identity(authz_id: &[u8]) -> Result<String> {
    ensure!(authz_id.len() <= MAX_IDENTITY, malformed());
    let text = String::from_utf8_lossy(authz_id);
    let name = ["dn:", "u:"]
        .iter()
        .find_map(|kind| {
            text.get(..kind.len())
                .filter(|head| head.eq_ignore_ascii_case(kind))
                .map(|_| &text[kind.len()..])
        })
        .unwrap_or(&text);
    Ok(shown(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identities_are_read_as_a_strangers_text() {
        let read = |id: &str| identity(id.as_bytes()).unwrap();
        assert_eq!(read(""), "");
        assert_eq!(read("dn:"), "");
        assert_eq!(read("dn:uid=ana,dc=x"), "uid=ana,dc=x");
        assert_eq!(read("u:xxyyz@EXAMPLE.NET"), "xxyyz@EXAMPLE.NET");
        assert_eq!(read("DN:cn=a"), "cn=a");
        assert_eq!(read("EXAMPLE\\ana"), "EXAMPLE\\ana");
        assert_eq!(read("u:a\u{202e}b\nc"), "a b c");
        assert_eq!(
            read(&format!("u:{}", "é".repeat(1000))).chars().count(),
            300
        );
        assert!(identity(&[b'a'; MAX_IDENTITY + 1]).is_err());
        assert!(!identity(b"u:\xff\xfe").unwrap().is_empty());
    }
}
