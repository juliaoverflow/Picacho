//! Where a directory is, as an LDAP URL (RFC 4516):
//! `ldaps://host[:port]/base?attributes?scope?filter?extensions`, every
//! part after the host optional. Without a host (`ldap:///dc=example,dc=com`)
//! the directory is found in DNS (`ldap::discover`).
use super::Scope;
use anyhow::{Result, bail, ensure};
use percent_encoding::percent_decode_str;

/// How the connection is protected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Security {
    /// TLS from the start (`ldaps://`, port 636).
    Tls,
    /// The StartTLS operation before anything else (`ldap://`, port 389),
    /// required: a server that refuses it isn't used.
    StartTls,
    /// None: only to this computer (`ldap://localhost`, as an SSH tunnel
    /// to a directory is), where nothing crosses a network.
    Plain,
}

/// A directory's address, read from its URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// Empty: not named, to be found in DNS.
    pub host: String,
    pub port: u16,
    pub security: Security,
    /// The base DN the URL names, if it names one.
    pub base: String,
    pub scope: Option<Scope>,
    /// The filter the URL names, if any, as written.
    pub filter: String,
}

fn invalid(url: &str) -> anyhow::Error {
    let shown: String = url.chars().take(200).collect();
    anyhow::anyhow!(t!("sync-ldap-isnt-an-ldap-address", url = shown))
}

/// Whether `url` names a directory (by its scheme) rather than a CardDAV
/// server.
pub fn is_ldap(url: &str) -> bool {
    let url = url.trim();
    ["ldap://", "ldaps://"].iter().any(|s| {
        url.get(..s.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(s))
    })
}

/// Reads `url`.
pub fn parse(url: &str) -> Result<Target> {
    let url = url.trim();
    ensure!(
        url.len() <= 4096 && !url.chars().any(char::is_control),
        invalid(url)
    );
    let (tls, rest) = if url
        .get(..8)
        .is_some_and(|h| h.eq_ignore_ascii_case("ldaps://"))
    {
        (true, &url[8..])
    } else if url
        .get(..7)
        .is_some_and(|h| h.eq_ignore_ascii_case("ldap://"))
    {
        (false, &url[7..])
    } else {
        bail!(invalid(url));
    };
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, rest) = rest.split_at(end);
    // A user name or password in the address isn't how LDAP signs in, and
    // shouldn't be kept with the address.
    ensure!(!authority.contains('@'), invalid(url));
    let (host, port) = if authority.is_empty() {
        (String::new(), None)
    } else {
        host_port(authority).ok_or_else(|| invalid(url))?
    };
    let port = port.unwrap_or(if tls { 636 } else { 389 });
    let rest = rest.strip_prefix('/').unwrap_or(rest);
    let mut fields = rest.split('?');
    let decode = |s: &str| -> Result<String> {
        Ok(percent_decode_str(s)
            .decode_utf8()
            .map_err(|_| invalid(url))?
            .into_owned())
    };
    let base = decode(fields.next().unwrap_or_default())?;
    // The attributes are Picacho's to choose.
    let _attributes = fields.next();
    let scope = match fields
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "" => None,
        "base" => Some(Scope::Base),
        "one" => Some(Scope::One),
        "sub" => Some(Scope::Sub),
        _ => bail!(invalid(url)),
    };
    let filter = decode(fields.next().unwrap_or_default())?;
    if let Some(extensions) = fields.next() {
        for ext in extensions
            .split(',')
            .map(str::trim)
            .filter(|e| !e.is_empty())
        {
            let critical = ext.starts_with('!');
            let name = ext.trim_start_matches('!');
            let name = name.split('=').next().unwrap_or_default();
            // StartTLS is used anyway; any other critical extension must
            // be understood or the URL not used (RFC 4516 §2.1).
            ensure!(
                !critical
                    || name.eq_ignore_ascii_case("StartTLS")
                    || name == "1.3.6.1.4.1.1466.20037",
                t!("sync-ldap-the-address-asks-for-an-extension", name = name)
            );
        }
    }
    ensure!(fields.next().is_none(), invalid(url));
    ensure!(base.len() <= 1024 && filter.len() <= 4096, invalid(url));
    let security = match tls {
        true => Security::Tls,
        false if !host.is_empty() && crate::sync::proxy::loopback(&host) => Security::Plain,
        false => Security::StartTls,
    };
    Ok(Target {
        host,
        port,
        security,
        base,
        scope,
        filter,
    })
}

/// Whether signing in at address `a.0` as user `a.1` is the same as at
/// `b.0` as `b.1`: the same server and the same user, so one password is
/// both's. Told from what was typed alone, as names that merely lead to one
/// address may be two servers', and strict: a password must never reach a
/// server it isn't for.
///
/// The port must be the same too, but for LDAP's two (389 with StartTLS,
/// 636 with TLS), where the certificate says it's the named server. A name
/// for this computer has no certificate, and another port on it is another
/// tunnel. Addresses without a host are the same where they are found in
/// DNS by the same domain.
pub fn same_sign_in(a: (&str, &str), b: (&str, &str)) -> bool {
    let user = |user: &str| {
        // Names and values in a DN are compared ignoring case, and spaces
        // around the separators don't count (RFC 4514 §2, §3).
        let parts = user.split(',').map(|part| match part.split_once('=') {
            Some((kind, value)) => format!("{}={}", kind.trim(), value.trim()),
            None => part.trim().to_owned(),
        });
        parts.collect::<Vec<_>>().join(",").to_lowercase()
    };
    if user(a.1).is_empty() || user(a.1) != user(b.1) {
        return false;
    }
    let (Ok(x), Ok(y)) = (parse(a.0), parse(b.0)) else {
        return false;
    };
    let host = |t: &Target| t.host.trim_end_matches('.').to_lowercase();
    let own_ports = |t: &Target| {
        matches!(
            (t.security, t.port),
            (Security::StartTls, 389) | (Security::Tls, 636)
        )
    };
    let port = x.port == y.port && x.security == y.security || own_ports(&x) && own_ports(&y);
    let named = if host(&x).is_empty() {
        let domain = super::domain_of(&x, a.1);
        domain.is_some() && domain == super::domain_of(&y, b.1)
    } else {
        true
    };
    host(&x) == host(&y) && port && named
}

/// `host[:port]` or `[v6][:port]`.
fn host_port(authority: &str) -> Option<(String, Option<u16>)> {
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let (v6, after) = rest.split_once(']')?;
        v6.parse::<std::net::Ipv6Addr>().ok()?;
        let port = match after {
            "" => None,
            p => Some(p.strip_prefix(':')?),
        };
        (format!("[{v6}]"), port)
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) => (h.to_owned(), Some(p)),
            None => (authority.to_owned(), None),
        }
    };
    let name = host.trim_matches(['[', ']']);
    if name.is_empty()
        || !host.starts_with('[')
            && !name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '.' | '_'))
    {
        return None;
    }
    let port = match port {
        None | Some("") => None,
        Some(p) => Some(p.parse::<u16>().ok().filter(|p| *p != 0)?),
    };
    Some((host, port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ldap_urls_are_read_as_rfc_4516_writes_them() {
        let t = parse("ldaps://ldap.example.com").unwrap();
        assert_eq!(
            (t.host.as_str(), t.port, t.security),
            ("ldap.example.com", 636, Security::Tls)
        );
        assert!(t.base.is_empty() && t.scope.is_none() && t.filter.is_empty());
        let t = parse("LDAP://dc1.corp.example:3268/dc=corp,dc=example").unwrap();
        assert_eq!((t.port, t.security), (3268, Security::StartTls));
        assert_eq!(t.base, "dc=corp,dc=example");
        let t = parse(
            "ldap://ldap.example.com/ou=People,%20dc=example,dc=com?cn,mail?one?(objectClass=inetOrgPerson)",
        )
        .unwrap();
        assert_eq!(t.base, "ou=People, dc=example,dc=com");
        assert_eq!(t.scope, Some(Scope::One));
        assert_eq!(t.filter, "(objectClass=inetOrgPerson)");
        // An SSH tunnel's end, on this computer: no TLS needed.
        let t = parse("ldap://127.0.0.1:3389/").unwrap();
        assert_eq!((t.port, t.security), (3389, Security::Plain));
        assert_eq!(parse("ldap://localhost").unwrap().security, Security::Plain);
        let t = parse("ldaps://[2001:db8::1]:1636/o=x").unwrap();
        assert_eq!((t.host.as_str(), t.port), ("[2001:db8::1]", 1636));
        assert_eq!(parse("ldap://[::1]").unwrap().security, Security::Plain);
        assert!(parse("ldap://x.example/??sub??!StartTLS").is_ok());
        assert!(parse("ldap://x.example/????bindname=cn%3Dme").is_ok());
        assert!(is_ldap(" LDAPS://x") && is_ldap("ldap://x") && !is_ldap("https://x"));
        // No host: found in DNS, and never taken as this computer.
        let t = parse("ldap:///dc=corp,dc=example").unwrap();
        assert_eq!(
            (t.host.as_str(), t.port, t.security),
            ("", 389, Security::StartTls)
        );
        assert_eq!(t.base, "dc=corp,dc=example");
        let t = parse("ldaps://").unwrap();
        assert_eq!(
            (t.host.as_str(), t.port, t.security),
            ("", 636, Security::Tls)
        );
    }

    #[test]
    fn a_password_is_shared_only_with_the_same_server_and_user() {
        let ana = "uid=ana,ou=People,dc=example,dc=com";
        let same = |a, b| same_sign_in((a, ana), (b, ana)) && same_sign_in((b, ana), (a, ana));
        let at = "ldaps://ldap.example.com/dc=example,dc=com";
        for other in [
            "ldaps://LDAP.example.com:636/ou=Staff,dc=example,dc=com??one",
            "ldaps://ldap.example.com.",
            // Its other port, the certificate still its own.
            "ldap://ldap.example.com",
        ] {
            assert!(same(at, other), "{other}");
        }
        for other in [
            "ldaps://ldap2.example.com",
            "ldaps://example.com",
            "ldaps://ldap.example.com.evil.test",
            "ldaps://ldap.example.com:1636",
            "ldap://ldap.example.com:3389",
            "ldaps:///dc=example,dc=com",
            "https://ldap.example.com",
            "",
        ] {
            assert!(!same(at, other), "{other}");
        }
        // This computer: each port its own tunnel.
        assert!(same(
            "ldap://localhost:3389/dc=a",
            "ldap://localhost:3389/dc=b"
        ));
        assert!(!same("ldap://localhost:3389", "ldap://localhost:3390"));
        assert!(!same("ldap://localhost", "ldaps://localhost"));
        assert!(!same("ldap://localhost", "ldap://127.0.0.1"));
        // Found in DNS: by the same domain.
        assert!(same(
            "ldap:///ou=a,dc=example,dc=com",
            "ldaps:///dc=Example,dc=com"
        ));
        assert!(!same(
            "ldap:///dc=example,dc=com",
            "ldap:///dc=example,dc=net"
        ));
        assert!(!same("ldap:///o=x", "ldap:///o=x"));
        assert!(same_sign_in(
            ("ldap:///", "ana@corp.example"),
            ("ldap:///", "Ana@corp.example")
        ));
        // Someone else, or no one.
        let as_user = |a, b| same_sign_in((at, a), (at, b));
        assert!(as_user(ana, "UID=Ana, ou = people, DC=example,dc=com"));
        assert!(!as_user(ana, "uid=bo,ou=People,dc=example,dc=com"));
        assert!(!as_user(ana, "ana@example.com"));
        assert!(!as_user("", ""));
        assert!(!as_user(" ", ""));
    }

    #[test]
    fn bad_urls_are_refused() {
        for bad in [
            "https://ldap.example.com",
            "ldap.example.com",
            "ldap://:389",
            "ldap://user:pw@ldap.example.com",
            "ldap://ldap.example.com:0",
            "ldap://ldap.example.com:99999",
            "ldap://ldap.example.com:x",
            "ldap://lda p.example.com",
            "ldap://[nonsense]",
            "ldap://x.example/??deep",
            "ldap://x.example/????!x-unknown",
            "ldap://x.example/?a?b?c?d?e",
            "ldap://x.example/\u{7}",
            "ldap://x.example/%ff",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
