//! On-Demand Mail Relay (ODMR, RFC 2645): mail for a domain whose own
//! server is only sometimes connected waits at its provider's relay; the
//! client signs in there (port 366), asks for the domain's mail (ATRN),
//! and the two swap roles on the same connection: the relay delivers each
//! waiting message as an SMTP client would, and this end takes them as an
//! SMTP server, then hands them on (to the account's inbox).
use super::{Endpoint, Patience, Session, open};
use anyhow::{Result, bail, ensure};
use std::io::{BufRead, Read, Write};

/// The relay's port for ODMR (RFC 2645 §3).
pub(crate) const PORT: u16 = 366;
/// The most one message may be, and how many one turn takes.
const MOST_BYTES: usize = 100 * 1024 * 1024;
const MOST_MESSAGES: usize = 10_000;

/// A message the relay delivered: its envelope and its bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Relayed {
    pub(crate) from: String,
    pub(crate) to: Vec<String>,
    pub(crate) data: Vec<u8>,
}

/// Signs in to the relay at `endpoint` and takes the waiting mail of
/// `domains` (ATRN, RFC 2645 §4.1–§4.2). Returns what it delivered.
pub(crate) fn retrieve(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
    domains: &[String],
) -> Result<Vec<Relayed>> {
    for d in domains {
        ensure!(
            !d.is_empty()
                && d.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-.".contains(c)),
            t!("sync-smtp-thats-not-a-domain-name")
        );
    }
    let (mut session, limits) = open(endpoint, secret, tls)?;
    // RFC 2645 §4.1: ATRN only after signing in.
    ensure!(
        limits.atrn,
        t!(
            "sync-smtp-odmr-doesnt-relay-mail-on-demand",
            host = endpoint.host
        )
    );
    turn(&mut session, domains)
}

/// ATRN, then the swapped session, until the relay QUITs.
fn turn<S: Read + Write + Patience>(
    session: &mut Session<S>,
    domains: &[String],
) -> Result<Vec<Relayed>> {
    let line = if domains.is_empty() {
        "ATRN".to_owned()
    } else {
        format!("ATRN {}", domains.join(","))
    };
    let reply = session.command(&line)?;
    // §4.2: 450 nothing waiting; 451 a turn already running; 502, 530 refused.
    if reply.code == 450 {
        return Ok(Vec::new());
    }
    if !reply.positive() {
        bail!(t!(
            "sync-smtp-odmr-the-relay-refused",
            explained = reply.explained()
        ));
    }
    // The relay is now the client (§4.3): this end greets it.
    serve(session)
}

/// Takes messages as an SMTP server until QUIT.
fn serve<S: Read + Write + Patience>(session: &mut Session<S>) -> Result<Vec<Relayed>> {
    let reader = &mut session.reader;
    let say = |reader: &mut std::io::BufReader<S>, line: &str| -> Result<()> {
        let stream = reader.get_mut();
        stream.write_all(line.as_bytes())?;
        stream.write_all(b"\r\n")?;
        stream.flush()?;
        Ok(())
    };
    let read = |reader: &mut std::io::BufReader<S>| -> Result<String> {
        let mut line = String::new();
        let n = reader.by_ref().take(1002).read_line(&mut line)?;
        ensure!(n > 0, t!("sync-smtp-odmr-the-relay-closed-the-connection"));
        Ok(line.trim_end_matches(['\r', '\n']).to_owned())
    };
    say(reader, "220 Picacho ODMR ready")?;
    let mut out = Vec::new();
    let mut current = Relayed::default();
    loop {
        let line = read(reader)?;
        let upper = line.to_ascii_uppercase();
        let verb = upper.split_whitespace().next().unwrap_or_default();
        match verb {
            "EHLO" => say(reader, "250-Picacho\r\n250-8BITMIME\r\n250 SMTPUTF8")?,
            "HELO" => say(reader, "250 Picacho")?,
            "MAIL" => {
                current = Relayed {
                    from: path_in(&line).unwrap_or_default(),
                    ..Default::default()
                };
                say(reader, "250 OK")?;
            }
            "RCPT" => match path_in(&line) {
                Some(to) if !to.is_empty() => {
                    current.to.push(to);
                    say(reader, "250 OK")?;
                }
                _ => say(reader, "501 Syntax: RCPT TO:<address>")?,
            },
            "DATA" => {
                if current.to.is_empty() {
                    say(reader, "503 RCPT first")?;
                    continue;
                }
                say(reader, "354 Go ahead")?;
                let mut data = Vec::new();
                loop {
                    let mut raw = Vec::new();
                    let n = reader
                        .by_ref()
                        .take(64 * 1024)
                        .read_until(b'\n', &mut raw)?;
                    ensure!(n > 0, t!("sync-smtp-odmr-the-relay-closed-the-connection"));
                    if raw == b".\r\n" || raw == b".\n" {
                        break;
                    }
                    // RFC 5321 §4.5.2: a line's doubled leading dot.
                    let line = raw.strip_prefix(b".").unwrap_or(&raw);
                    data.extend_from_slice(line);
                    ensure!(
                        data.len() <= MOST_BYTES,
                        t!("sync-smtp-odmr-a-relayed-message-is-too-large")
                    );
                }
                current.data = data;
                out.push(std::mem::take(&mut current));
                say(reader, "250 OK")?;
                ensure!(
                    out.len() <= MOST_MESSAGES,
                    t!("sync-smtp-odmr-the-relay-sent-too-many-messages")
                );
            }
            "RSET" => {
                current = Relayed::default();
                say(reader, "250 OK")?;
            }
            "NOOP" => say(reader, "250 OK")?,
            "QUIT" => {
                say(reader, "221 Bye")?;
                return Ok(out);
            }
            _ => say(reader, "502 Not implemented")?,
        }
    }
}

/// The address in `MAIL FROM:<…>` or `RCPT TO:<…>`.
fn path_in(line: &str) -> Option<String> {
    let open = line.find('<')?;
    let close = open + line[open..].find('>')?;
    Some(line[open + 1..close].trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    struct Scripted {
        replies: std::io::Cursor<Vec<u8>>,
        written: Vec<u8>,
    }
    impl Read for Scripted {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.replies.read(buf)
        }
    }
    impl Write for Scripted {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.written.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl Patience for Scripted {
        fn wait_for(&mut self, _: Option<Duration>) {}
    }

    #[test]
    fn the_relay_turns_around_and_delivers() -> Result<()> {
        let script = "250 OK now reversing\r\nEHLO relay.example\r\nMAIL FROM:<bo@example.se>\r\nRCPT TO:<ana@ana.example>\r\nRCPT TO:<cy@ana.example>\r\nDATA\r\nSubject: Hi\r\n\r\n..dotted\r\nbody\r\n.\r\nQUIT\r\n";
        let mut session = Session::new(Scripted {
            replies: std::io::Cursor::new(script.as_bytes().to_vec()),
            written: Vec::new(),
        });
        let got = turn(&mut session, &["ana.example".into()])?;
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].from, "bo@example.se");
        assert_eq!(
            got[0].to,
            vec!["ana@ana.example".to_owned(), "cy@ana.example".to_owned()]
        );
        assert_eq!(got[0].data, b"Subject: Hi\r\n\r\n.dotted\r\nbody\r\n");
        let written = String::from_utf8(session.reader.into_inner().written)?;
        assert!(written.starts_with("ATRN ana.example\r\n220 "), "{written}");
        assert!(written.ends_with("221 Bye\r\n"), "{written}");
        Ok(())
    }

    #[test]
    fn nothing_waiting_is_no_mail() -> Result<()> {
        let mut session = Session::new(Scripted {
            replies: std::io::Cursor::new(b"450 No messages waiting\r\n".to_vec()),
            written: Vec::new(),
        });
        assert!(turn(&mut session, &[])?.is_empty());
        Ok(())
    }
}
