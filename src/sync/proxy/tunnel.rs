//! The handshakes that turn a connection to a proxy into a tunnel to a
//! server: HTTP CONNECT (RFC 9110 §9.3.6), SOCKS5 (RFC 1928) with username
//! and password (RFC 1929), and SOCKS4a. Each reads no further than its
//! own reply, so the first byte read afterwards is the server's.
use std::io::{self, Read, Write};
use std::net::IpAddr;

/// The longest reply headers a proxy may send to CONNECT: real ones are a
/// few hundred bytes; past this it isn't answering CONNECT.
const MAX_CONNECT_REPLY: usize = 16 * 1024;

/// Why a tunnel couldn't be opened.
#[derive(Debug)]
pub(crate) enum TunnelError {
    Io(io::Error),
    /// The proxy wants a user name and password and none were given.
    AuthRequired,
    /// The proxy refused the user name and password.
    AuthRejected,
    /// The proxy refused to connect to the server: its reason.
    Refused(String),
    /// The proxy's reply wasn't the protocol's.
    Garbled,
    /// The server's name or the credentials can't be sent (too long, or
    /// with bytes the protocol can't carry).
    Unsendable,
}
impl From<io::Error> for TunnelError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl std::fmt::Display for TunnelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(
                f,
                "{}",
                t!("sync-proxy-connection-failed", error = e.to_string())
            ),
            Self::AuthRequired => f.write_str(t!("sync-proxy-auth-required")),
            Self::AuthRejected => f.write_str(t!("sync-proxy-auth-rejected")),
            Self::Refused(why) => write!(f, "{}", t!("sync-proxy-refused", reason = why.as_str())),
            Self::Garbled => f.write_str(t!("sync-proxy-garbled")),
            Self::Unsendable => f.write_str(t!("sync-proxy-unsendable")),
        }
    }
}
impl std::error::Error for TunnelError {}
impl TunnelError {
    /// Whether trying again later may work (the network, not the settings).
    pub(crate) fn transient(&self) -> bool {
        matches!(self, Self::Io(_) | Self::Refused(_))
    }
}

/// Where the tunnel goes: a name the proxy looks up, or an address.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Dest<'a> {
    Name(&'a str),
    Ip(IpAddr),
}

/// Whether `host` may be written into a request line or a SOCKS request:
/// printable ASCII without spaces or the characters that end a name in a
/// request (an injected CRLF would add headers, or a second request).
pub(crate) fn sendable_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 255
        && host
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'/' | b'@' | b'?' | b'#' | b'\\'))
}

/// `host:port` as CONNECT's request target and Host header write it
/// (RFC 9110 §9.3.6): an IPv6 address in brackets.
fn authority(host: &str, port: u16) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// Opens a tunnel to `host`:`port` through an HTTP proxy with CONNECT.
/// `authorization` is a whole `Proxy-Authorization` value (`Basic …`).
pub(crate) fn http_connect<S: Read + Write>(
    stream: &mut S,
    host: &str,
    port: u16,
    authorization: Option<&str>,
) -> Result<(), TunnelError> {
    let host = host.trim_matches(['[', ']']);
    if !sendable_host(host) {
        return Err(TunnelError::Unsendable);
    }
    if authorization.is_some_and(|a| a.bytes().any(|b| b.is_ascii_control())) {
        return Err(TunnelError::Unsendable);
    }
    let target = authority(host, port);
    let mut request = format!(
        "CONNECT {target} HTTP/1.1\r\nHost: {target}\r\nUser-Agent: Picacho/{}\r\n",
        env!("CARGO_PKG_VERSION")
    );
    if let Some(value) = authorization {
        request.push_str("Proxy-Authorization: ");
        request.push_str(value);
        request.push_str("\r\n");
    }
    request.push_str("\r\n");
    stream.write_all(request.as_bytes())?;
    // The credentials aren't kept around in the request's buffer.
    zeroize::Zeroize::zeroize(&mut request);
    stream.flush()?;
    let head = read_head(stream)?;
    let text = String::from_utf8_lossy(&head);
    let status_line = text.lines().next().unwrap_or_default();
    let mut words = status_line.splitn(3, ' ');
    let version = words.next().unwrap_or_default();
    let code: u16 = words
        .next()
        .and_then(|c| c.parse().ok())
        .ok_or(TunnelError::Garbled)?;
    if !version.starts_with("HTTP/1.") {
        return Err(TunnelError::Garbled);
    }
    match code {
        200..=299 => Ok(()),
        407 if authorization.is_none() => Err(TunnelError::AuthRequired),
        407 => Err(TunnelError::AuthRejected),
        _ => {
            // The status and its reason, as printable text of a sane length.
            let reason: String = words
                .next()
                .unwrap_or_default()
                .chars()
                .filter(|c| !c.is_control())
                .take(120)
                .collect();
            Err(TunnelError::Refused(
                format!("{code} {reason}").trim().to_owned(),
            ))
        }
    }
}

/// The proxy's reply head, up to and including its blank line, read a byte
/// at a time so nothing of the tunnel after it is taken.
fn read_head<S: Read>(stream: &mut S) -> Result<Vec<u8>, TunnelError> {
    let mut head = Vec::with_capacity(256);
    let mut byte = [0u8];
    loop {
        if head.len() >= MAX_CONNECT_REPLY {
            return Err(TunnelError::Garbled);
        }
        if stream.read(&mut byte)? == 0 {
            return Err(TunnelError::Io(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                t!("sync-proxy-closed-early"),
            )));
        }
        head.push(byte[0]);
        if head.ends_with(b"\r\n\r\n") || head.ends_with(b"\n\n") {
            return Ok(head);
        }
    }
}

/// Opens a tunnel to `dest`:`port` through a SOCKS5 proxy, signing in with
/// `credentials` (user name, password) when it asks.
pub(crate) fn socks5<S: Read + Write>(
    stream: &mut S,
    dest: Dest<'_>,
    port: u16,
    credentials: Option<(&str, &str)>,
) -> Result<(), TunnelError> {
    if let Some((user, pass)) = credentials
        && (user.is_empty() || user.len() > 255 || pass.len() > 255)
    {
        return Err(TunnelError::Unsendable);
    }
    // Greeting: no authentication, and username/password when there are any.
    let greeting: &[u8] = if credentials.is_some() {
        &[5, 2, 0x00, 0x02]
    } else {
        &[5, 1, 0x00]
    };
    stream.write_all(greeting)?;
    stream.flush()?;
    let mut choice = [0u8; 2];
    stream.read_exact(&mut choice)?;
    if choice[0] != 5 {
        return Err(TunnelError::Garbled);
    }
    match (choice[1], credentials) {
        (0x00, _) => {}
        (0x02, Some((user, pass))) => {
            // RFC 1929: version 1, then each as a length and its bytes.
            let mut auth = Vec::with_capacity(3 + user.len() + pass.len());
            auth.push(1);
            auth.push(user.len() as u8);
            auth.extend_from_slice(user.as_bytes());
            auth.push(pass.len() as u8);
            auth.extend_from_slice(pass.as_bytes());
            let sent = stream.write_all(&auth);
            zeroize::Zeroize::zeroize(&mut auth);
            sent?;
            stream.flush()?;
            let mut status = [0u8; 2];
            stream.read_exact(&mut status)?;
            if status[1] != 0 {
                return Err(TunnelError::AuthRejected);
            }
        }
        (0x02, None) | (0xFF, None) => return Err(TunnelError::AuthRequired),
        (0xFF, Some(_)) => return Err(TunnelError::AuthRejected),
        _ => return Err(TunnelError::Garbled),
    }
    let mut request = vec![5, 1, 0];
    match dest {
        Dest::Ip(IpAddr::V4(v4)) => {
            request.push(1);
            request.extend_from_slice(&v4.octets());
        }
        Dest::Ip(IpAddr::V6(v6)) => {
            request.push(4);
            request.extend_from_slice(&v6.octets());
        }
        Dest::Name(name) => {
            let name = name.trim_matches(['[', ']']);
            if !sendable_host(name) {
                return Err(TunnelError::Unsendable);
            }
            request.push(3);
            request.push(name.len() as u8);
            request.extend_from_slice(name.as_bytes());
        }
    }
    request.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&request)?;
    stream.flush()?;
    let mut reply = [0u8; 4];
    stream.read_exact(&mut reply)?;
    if reply[0] != 5 {
        return Err(TunnelError::Garbled);
    }
    if reply[1] != 0 {
        return Err(TunnelError::Refused(socks5_reason(reply[1])));
    }
    // The address the proxy bound, which nothing here needs: read past it.
    let rest = match reply[3] {
        1 => 4 + 2,
        4 => 16 + 2,
        3 => {
            let mut len = [0u8];
            stream.read_exact(&mut len)?;
            usize::from(len[0]) + 2
        }
        _ => return Err(TunnelError::Garbled),
    };
    let mut skip = [0u8; 255 + 2];
    stream.read_exact(&mut skip[..rest])?;
    Ok(())
}

/// RFC 1928 §6's reply codes, as words.
fn socks5_reason(code: u8) -> String {
    match code {
        1 => t!("sync-proxy-socks-general-failure").into(),
        2 => t!("sync-proxy-socks-not-allowed").into(),
        3 => t!("sync-proxy-socks-network-unreachable").into(),
        4 => t!("sync-proxy-socks-host-unreachable").into(),
        5 => t!("sync-proxy-socks-connection-refused").into(),
        6 => t!("sync-proxy-socks-ttl-expired").into(),
        7 => t!("sync-proxy-socks-command-not-supported").into(),
        8 => t!("sync-proxy-socks-address-not-supported").into(),
        other => t!("sync-proxy-socks-code", code = other.to_string()),
    }
}

/// Opens a tunnel through a SOCKS4 proxy, by name where it takes one
/// (SOCKS4a: the address 0.0.0.1 and the name after the user id). Only
/// IPv4 addresses can be sent as addresses.
pub(crate) fn socks4a<S: Read + Write>(
    stream: &mut S,
    dest: Dest<'_>,
    port: u16,
    user: &str,
) -> Result<(), TunnelError> {
    if user.len() > 255 || user.bytes().any(|b| b == 0) {
        return Err(TunnelError::Unsendable);
    }
    let mut request = vec![4, 1];
    request.extend_from_slice(&port.to_be_bytes());
    let name = match dest {
        Dest::Ip(IpAddr::V4(v4)) => {
            request.extend_from_slice(&v4.octets());
            None
        }
        Dest::Ip(IpAddr::V6(_)) => return Err(TunnelError::Unsendable),
        Dest::Name(name) => {
            if !sendable_host(name) {
                return Err(TunnelError::Unsendable);
            }
            request.extend_from_slice(&[0, 0, 0, 1]);
            Some(name)
        }
    };
    request.extend_from_slice(user.as_bytes());
    request.push(0);
    if let Some(name) = name {
        request.extend_from_slice(name.as_bytes());
        request.push(0);
    }
    stream.write_all(&request)?;
    stream.flush()?;
    let mut reply = [0u8; 8];
    stream.read_exact(&mut reply)?;
    if reply[0] != 0 {
        return Err(TunnelError::Garbled);
    }
    match reply[1] {
        0x5A => Ok(()),
        0x5B => Err(TunnelError::Refused(
            t!("sync-proxy-socks-not-allowed").into(),
        )),
        0x5C | 0x5D => Err(TunnelError::AuthRejected),
        _ => Err(TunnelError::Garbled),
    }
}

/// A `Proxy-Authorization` value for Basic authentication (RFC 7617).
pub(crate) fn basic_authorization(user: &str, pass: &str) -> zeroize::Zeroizing<String> {
    use base64::Engine as _;
    let mut pair = zeroize::Zeroizing::new(format!("{user}:{pass}"));
    let value = format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(pair.as_bytes())
    );
    zeroize::Zeroize::zeroize(&mut *pair);
    zeroize::Zeroizing::new(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stream that answers with `reply` and keeps what was written.
    struct Scripted {
        reply: io::Cursor<Vec<u8>>,
        sent: Vec<u8>,
    }
    impl Scripted {
        fn new(reply: &[u8]) -> Self {
            Self {
                reply: io::Cursor::new(reply.to_vec()),
                sent: Vec::new(),
            }
        }
        fn left(&self) -> usize {
            self.reply.get_ref().len() - self.reply.position() as usize
        }
    }
    impl Read for Scripted {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.reply.read(buf)
        }
    }
    impl Write for Scripted {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.sent.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn connect_sends_its_target_and_reads_only_the_reply() {
        let mut s =
            Scripted::new(b"HTTP/1.1 200 Connection established\r\nVia: x\r\n\r\n* OK IMAP");
        http_connect(&mut s, "imap.example.com", 993, Some("Basic dTpw")).unwrap();
        let sent = String::from_utf8(s.sent.clone()).unwrap();
        assert!(sent.starts_with(
            "CONNECT imap.example.com:993 HTTP/1.1\r\nHost: imap.example.com:993\r\n"
        ));
        assert!(sent.contains("\r\nProxy-Authorization: Basic dTpw\r\n"));
        assert!(sent.ends_with("\r\n\r\n"));
        // The server's greeting is left for the session.
        assert_eq!(s.left(), b"* OK IMAP".len());
        let mut v6 = Scripted::new(b"HTTP/1.0 200 OK\r\n\r\n");
        http_connect(&mut v6, "2001:db8::1", 465, None).unwrap();
        assert!(
            String::from_utf8(v6.sent)
                .unwrap()
                .starts_with("CONNECT [2001:db8::1]:465 ")
        );
    }

    #[test]
    fn connect_refusals_are_told_apart() {
        let mut s = Scripted::new(b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n");
        assert!(matches!(
            http_connect(&mut s, "a.example", 1, None),
            Err(TunnelError::AuthRequired)
        ));
        let mut s = Scripted::new(b"HTTP/1.1 407 Nope\r\n\r\n");
        assert!(matches!(
            http_connect(&mut s, "a.example", 1, Some("Basic x")),
            Err(TunnelError::AuthRejected)
        ));
        let mut s = Scripted::new(b"HTTP/1.1 403 Forbidden port\r\n\r\n");
        match http_connect(&mut s, "a.example", 1, None) {
            Err(TunnelError::Refused(why)) => assert_eq!(why, "403 Forbidden port"),
            other => panic!("{other:?}"),
        }
        let mut s = Scripted::new(b"SSH-2.0-OpenSSH\r\n\r\n");
        assert!(matches!(
            http_connect(&mut s, "a.example", 1, None),
            Err(TunnelError::Garbled)
        ));
        // A reply without end is cut off rather than read forever.
        let endless = vec![b'a'; MAX_CONNECT_REPLY + 10];
        let mut s = Scripted::new(&endless);
        assert!(matches!(
            http_connect(&mut s, "a.example", 1, None),
            Err(TunnelError::Garbled)
        ));
    }

    #[test]
    fn names_that_would_inject_are_never_sent() {
        for bad in [
            "a.example\r\nX-Evil: 1",
            "a b",
            "",
            "a/b",
            "user@host",
            "\u{e9}.example",
        ] {
            let mut s = Scripted::new(b"HTTP/1.1 200 OK\r\n\r\n");
            assert!(
                matches!(
                    http_connect(&mut s, bad, 1, None),
                    Err(TunnelError::Unsendable)
                ),
                "{bad:?}"
            );
            assert!(s.sent.is_empty(), "{bad:?}");
        }
        let mut s = Scripted::new(b"HTTP/1.1 200 OK\r\n\r\n");
        assert!(matches!(
            http_connect(&mut s, "a.example", 1, Some("Basic x\r\nEvil: 1")),
            Err(TunnelError::Unsendable)
        ));
        let long = "a".repeat(256);
        let mut s = Scripted::new(&[5, 0]);
        assert!(matches!(
            socks5(&mut s, Dest::Name(&long), 1, None),
            Err(TunnelError::Unsendable)
        ));
    }

    #[test]
    fn socks5_by_name_with_a_password() {
        // Method 2 chosen, sign-in accepted, success with an IPv4 bound address.
        let mut s = Scripted::new(&[5, 2, 1, 0, 5, 0, 0, 1, 10, 0, 0, 1, 0x1f, 0x90, b'*']);
        socks5(&mut s, Dest::Name("mail.example"), 993, Some(("me", "pw"))).unwrap();
        let mut want = vec![5, 2, 0, 2, 1, 2, b'm', b'e', 2, b'p', b'w', 5, 1, 0, 3, 12];
        want.extend_from_slice(b"mail.example");
        want.extend_from_slice(&993u16.to_be_bytes());
        assert_eq!(s.sent, want);
        assert_eq!(s.left(), 1);
    }

    #[test]
    fn socks5_by_address_and_its_refusals() {
        let mut s = Scripted::new(&[
            5, 0, 5, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]);
        socks5(&mut s, Dest::Ip("2001:db8::2".parse().unwrap()), 25, None).unwrap();
        // After the greeting: CONNECT to an IPv6 address (type 4).
        assert_eq!(&s.sent[3..7], &[5, 1, 0, 4]);
        assert_eq!(s.left(), 0);
        let mut s = Scripted::new(&[5, 0, 5, 5, 0, 1, 0, 0, 0, 0, 0, 0]);
        assert!(matches!(
            socks5(&mut s, Dest::Ip("192.0.2.1".parse().unwrap()), 25, None),
            Err(TunnelError::Refused(_))
        ));
        let mut s = Scripted::new(&[5, 0xFF]);
        assert!(matches!(
            socks5(&mut s, Dest::Name("a.example"), 1, None),
            Err(TunnelError::AuthRequired)
        ));
        let mut s = Scripted::new(&[5, 2, 1, 1]);
        assert!(matches!(
            socks5(&mut s, Dest::Name("a.example"), 1, Some(("u", "bad"))),
            Err(TunnelError::AuthRejected)
        ));
        let mut s = Scripted::new(&[4, 0]);
        assert!(matches!(
            socks5(&mut s, Dest::Name("a.example"), 1, None),
            Err(TunnelError::Garbled)
        ));
    }

    #[test]
    fn socks4a_sends_names_after_the_user() {
        let mut s = Scripted::new(&[0, 0x5A, 0, 0, 0, 0, 0, 0]);
        socks4a(&mut s, Dest::Name("pop.example"), 995, "").unwrap();
        let mut want = vec![4, 1, 0x03, 0xe3, 0, 0, 0, 1, 0];
        want.extend_from_slice(b"pop.example\0");
        assert_eq!(s.sent, want);
        let mut s = Scripted::new(&[0, 0x5B, 0, 0, 0, 0, 0, 0]);
        assert!(socks4a(&mut s, Dest::Ip("192.0.2.9".parse().unwrap()), 1, "u").is_err());
        let mut s = Scripted::new(&[]);
        assert!(matches!(
            socks4a(&mut s, Dest::Ip("::1".parse().unwrap()), 1, ""),
            Err(TunnelError::Unsendable)
        ));
    }

    #[test]
    fn basic_authorization_is_rfc_7617s() {
        assert_eq!(
            &*basic_authorization("Aladdin", "open sesame"),
            "Basic QWxhZGRpbjpvcGVuIHNlc2FtZQ=="
        );
    }
}
