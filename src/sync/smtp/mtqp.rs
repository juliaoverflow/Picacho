//! Message tracking queries (MTQP, RFC 3887): what became of a message
//! sent with a tracking certifier (MTRK, RFC 3885), asked of the servers
//! that kept its tracking data. The client proves it sent the message with
//! the secret whose SHA-1 went with it (`TRACK envid secret`, §4); each
//! server answers with message/tracking-status parts (RFC 3886), and one
//! that passed the message to another tracking server ("transferred") is
//! followed there (§2, chaining by the client).
//!
//! The line protocol is POP-like (§2.3): `+OK`, `+OK+` with lines ended
//! by a lone `.`, or `-TEMP`, `-ERR`, `-BAD` with `/reason` codes. The
//! greeting lists the server's options (§3); STARTTLS is used where
//! offered (§6), and the protocol starts again after it.
use super::xtext;
use crate::sync::dsn::{self, Action, DeliveryReport};
use crate::sync::wire::Wire;
use anyhow::{Result, bail, ensure};
use std::io::{BufRead, BufReader, Read, Write};
use std::time::Duration;

/// MTQP's port (RFC 3887 §10).
pub(crate) const PORT: u16 = 1038;
/// How many servers one query asks, following transfers.
const MOST_SERVERS: usize = 6;
/// How long a server may take to answer: one that asks others itself has
/// two minutes (§2.4), so the client waits longer (§2.5).
const ANSWER_WAIT: Duration = Duration::from_secs(150);
/// The longest response taken.
const MOST_LINES: usize = 20_000;

/// A server's answer line: its status, reason codes and text.
#[derive(Debug, PartialEq, Eq)]
struct Status {
    /// `+OK`, `+OK+`, `-TEMP`, `-ERR` or `-BAD`, as written (uppercase).
    indicator: String,
    /// The `/`-separated response information, lowercase (§2.3).
    reasons: Vec<String>,
    text: String,
}
impl Status {
    fn read(line: &str) -> Result<Self> {
        let line = line.trim_end_matches(['\r', '\n']);
        let (head, text) = line.split_once([' ', '\t']).unwrap_or((line, ""));
        let mut parts = head.split('/');
        let indicator = parts.next().unwrap_or_default().to_ascii_uppercase();
        ensure!(
            matches!(
                indicator.as_str(),
                "+OK" | "+OK+" | "-TEMP" | "-ERR" | "-BAD"
            ),
            t!("sync-smtp-mtqp-not-a-tracking-server")
        );
        Ok(Self {
            indicator,
            reasons: parts.map(str::to_ascii_lowercase).collect(),
            text: text.trim().to_owned(),
        })
    }
    fn positive(&self) -> bool {
        self.indicator.starts_with('+')
    }
    fn multiline(&self) -> bool {
        self.indicator == "+OK+"
    }
    /// The server's words, for an error.
    fn explained(&self) -> String {
        let reasons = self.reasons.join("/");
        match (reasons.is_empty(), self.text.is_empty()) {
            (true, _) => self.text.clone(),
            (false, true) => reasons,
            (false, false) => format!("{reasons}: {}", self.text),
        }
    }
}

/// One MTQP connection, before or after TLS.
struct Session<S: Read + Write> {
    reader: BufReader<S>,
}
impl<S: Read + Write> Session<S> {
    fn line(&mut self) -> Result<String> {
        let mut line = String::new();
        let n = self.reader.by_ref().take(1002).read_line(&mut line)?;
        ensure!(n > 0, t!("sync-smtp-mtqp-the-server-closed-the-connection"));
        Ok(line)
    }
    /// A status line, and the lines after it if it has them (§2.3), each
    /// unstuffed.
    fn response(&mut self) -> Result<(Status, Vec<String>)> {
        let status = Status::read(&self.line()?)?;
        let mut lines = Vec::new();
        if status.multiline() {
            loop {
                let line = self.line()?;
                let line = line.trim_end_matches(['\r', '\n']);
                if line == "." {
                    break;
                }
                ensure!(
                    lines.len() < MOST_LINES,
                    t!("sync-smtp-mtqp-the-answer-is-too-long")
                );
                lines.push(line.strip_prefix('.').unwrap_or(line).to_owned());
            }
        }
        Ok((status, lines))
    }
    fn send(&mut self, line: &str) -> Result<()> {
        let stream = self.reader.get_mut();
        stream.write_all(line.as_bytes())?;
        stream.write_all(b"\r\n")?;
        stream.flush()?;
        Ok(())
    }
    /// The greeting (§3): refused, or the options it lists, lowercase.
    fn greeting(&mut self, host: &str) -> Result<Vec<String>> {
        let (status, lines) = self.response()?;
        ensure!(
            status.positive(),
            t!(
                "sync-smtp-mtqp-refused",
                host = host,
                explained = status.explained()
            )
        );
        // An option continues on lines starting with white space.
        let mut options: Vec<String> = Vec::new();
        for line in lines {
            if line.starts_with([' ', '\t']) {
                if let Some(last) = options.last_mut() {
                    last.push(' ');
                    last.push_str(line.trim());
                }
            } else {
                options.push(line.trim().to_ascii_lowercase());
            }
        }
        Ok(options)
    }
    /// TRACK (§4): the tracking statuses, or `None` where the server knows
    /// nothing of the message ("noinfo").
    fn track(
        &mut self,
        host: &str,
        envid: &str,
        secret: &str,
    ) -> Result<Option<Vec<DeliveryReport>>>
    where
        S: Patient,
    {
        self.send(&format!("TRACK {} {secret}", xtext(envid)))?;
        self.reader.get_mut().patient(ANSWER_WAIT);
        let (status, lines) = self.response()?;
        if !status.positive() {
            if status.reasons.iter().any(|r| r == "noinfo") {
                return Ok(None);
            }
            bail!(t!(
                "sync-smtp-mtqp-wouldnt-say",
                host = host,
                explained = status.explained()
            ));
        }
        Ok(Some(statuses(&lines.join("\r\n"))))
    }
}

/// A stream whose reads may wait longer for one answer.
trait Patient {
    fn patient(&mut self, wait: Duration);
}
impl Patient for Wire {
    fn patient(&mut self, wait: Duration) {
        self.wait_for(Some(wait));
    }
}
impl Patient for native_tls::TlsStream<Wire> {
    fn patient(&mut self, wait: Duration) {
        self.get_mut().wait_for(Some(wait));
    }
}

/// The tracking statuses in a TRACK answer: a MIME entity, multipart/
/// related with message/tracking-status parts (§4), each read as a
/// delivery status is (RFC 3886 §3.1).
fn statuses(entity: &str) -> Vec<DeliveryReport> {
    fn walk(p: &mailparse::ParsedMail, out: &mut Vec<DeliveryReport>, depth: usize) {
        if p.ctype
            .mimetype
            .eq_ignore_ascii_case("message/tracking-status")
        {
            if let Some(report) = p.get_body_raw().ok().and_then(|b| dsn::parse_fields(&b)) {
                out.push(report);
            }
        } else if depth < 4 {
            for sub in p.subparts.iter().take(64) {
                walk(sub, out, depth + 1);
            }
        }
    }
    let mut out = Vec::new();
    if let Ok(parsed) = mailparse::parse_mail(entity.as_bytes()) {
        walk(&parsed, &mut out, 0);
    }
    out
}

/// Connects to `host` at `port`, through the proxy Settings → Network
/// names; to an address on the internet only, when `public_only` (a
/// server another server named; see `proxy::connect_public`).
fn connect(host: &str, port: u16, public_only: bool) -> Result<Wire> {
    use crate::sync::proxy::{self, Patience, Service};
    let patience = Patience {
        total: Duration::from_secs(20),
        each: Duration::from_secs(5),
    };
    let opened = if public_only {
        proxy::connect_public(Service::Mtqp, host, port, patience)
    } else {
        proxy::connect(Service::Mtqp, host, port, patience)
    };
    match opened {
        Ok(s) => Ok(Wire::new(s)),
        Err(e) if e.not_found() => bail!(t!("sync-smtp-mtqp-couldnt-find", host = host)),
        Err(e) => bail!(t!(
            "sync-smtp-mtqp-couldnt-connect",
            host = host,
            error = e.cause()
        )),
    }
}

/// Asks the tracking server at `host`:`port` about `envid`.
fn ask(
    host: &str,
    port: u16,
    public_only: bool,
    envid: &str,
    secret: &str,
    tls: &native_tls::TlsConnector,
) -> Result<Option<Vec<DeliveryReport>>> {
    let wire = connect(host, port, public_only)?;
    let mut plain = Session {
        reader: BufReader::new(wire),
    };
    let options = plain.greeting(host)?;
    let starttls = options
        .iter()
        .any(|o| o.split_whitespace().next() == Some("starttls"));
    if !starttls {
        // Tracking needs no confidentiality (§6.1); the secret proves
        // only that it was sent from here.
        let found = plain.track(host, envid, secret);
        let _ = plain.send("QUIT");
        return found;
    }
    plain.send(&format!("STARTTLS {host}"))?;
    let (status, _) = plain.response()?;
    ensure!(
        status.positive(),
        t!(
            "sync-smtp-mtqp-refused",
            host = host,
            explained = status.explained()
        )
    );
    // Anything sent before the handshake could be an attacker's.
    ensure!(
        plain.reader.buffer().is_empty(),
        t!("sync-smtp-mtqp-data-before-encryption", host = host)
    );
    let stream = crate::sync::trust::connect(
        tls,
        host,
        port,
        crate::sync::trust::Upgrade::None,
        plain.reader.into_inner(),
    )
    .map_err(|e| {
        anyhow::anyhow!(t!(
            "sync-smtp-tls-with-failed",
            host = host,
            error = e.to_string()
        ))
    })?;
    let mut session = Session {
        reader: BufReader::new(stream),
    };
    // The protocol starts again (§6.2), with a new greeting.
    session.greeting(host)?;
    let found = session.track(host, envid, secret);
    let _ = session.send("QUIT");
    found
}

/// Where `host`'s tracking server is (§2): its `_mtqp._tcp` SRV records,
/// else the host itself on MTQP's port.
fn servers(host: &str) -> Vec<(String, u16)> {
    // An address has no SRV records.
    if host
        .trim_matches(['[', ']'])
        .parse::<std::net::IpAddr>()
        .is_ok()
    {
        return vec![(host.trim_matches(['[', ']']).to_owned(), PORT)];
    }
    match crate::sync::auth::srv(&format!("_mtqp._tcp.{host}")) {
        Ok(found) if !found.is_empty() => found,
        _ => vec![(host.to_owned(), PORT)],
    }
}

/// What one recipient's copy became, as the last server that knew it
/// says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tracked {
    pub(crate) status: dsn::RecipientStatus,
    /// The server that said so (Reporting-MTA).
    pub(crate) server: String,
}

/// What became of the message `envid` sent through `submission` (the
/// server it was handed to) with tracking secret `secret` (base64): each
/// recipient's furthest known state, following transfers to other
/// tracking servers. `None` where the first server knows nothing of it.
pub(crate) fn track(
    submission: &str,
    envid: &str,
    secret: &str,
    tls: &native_tls::TlsConnector,
) -> Result<Option<Vec<Tracked>>> {
    track_with(submission, envid, secret, &mut |host, public_only| {
        let mut last = None;
        for (server, port) in servers(host).into_iter().take(3) {
            match ask(&server, port, public_only, envid, secret, tls) {
                Ok(found) => return Ok(found),
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap_or_else(|| anyhow::anyhow!(t!("sync-smtp-mtqp-couldnt-find", host = host))))
    })
}

/// What a tracking server said: its statuses, or `None` for nothing known.
type Answer = Result<Option<Vec<DeliveryReport>>>;

/// `track`, asking each host by `ask` (host, whether it was named by a
/// server rather than the person).
fn track_with(
    submission: &str,
    envid: &str,
    secret: &str,
    ask: &mut dyn FnMut(&str, bool) -> Answer,
) -> Result<Option<Vec<Tracked>>> {
    ensure!(
        !envid.is_empty() && !secret.is_empty(),
        t!("sync-smtp-mtqp-not-tracked")
    );
    let Some(first) = ask(submission, false)? else {
        return Ok(None);
    };
    // Each recipient (as the sender wrote it), with its latest state.
    let mut out: Vec<Tracked> = Vec::new();
    let mut asked = vec![submission.to_ascii_lowercase()];
    let mut queue: Vec<String> = Vec::new();
    let take = |reports: Vec<DeliveryReport>,
                out: &mut Vec<Tracked>,
                queue: &mut Vec<String>,
                asked: &[String]| {
        // Servers that already answered within this response (chaining by
        // the server) aren't asked again (RFC 3886 §3.3.3).
        let reporting: Vec<String> = reports
            .iter()
            .map(|r| r.reporting_mta.to_ascii_lowercase())
            .collect();
        for report in reports {
            for status in report.recipients {
                if status.action == Action::Transferred {
                    let next = status.remote_mta.trim().to_ascii_lowercase();
                    if !next.is_empty()
                        && !reporting.contains(&next)
                        && !asked.contains(&next)
                        && !queue.contains(&next)
                    {
                        queue.push(next);
                    }
                }
                let tracked = Tracked {
                    status,
                    server: report.reporting_mta.clone(),
                };
                match out.iter_mut().find(|t| {
                    t.status
                        .recipient
                        .eq_ignore_ascii_case(&tracked.status.recipient)
                }) {
                    // A later server knows more, unless it knows nothing.
                    Some(known) if tracked.status.action != Action::Opaque => *known = tracked,
                    Some(_) => {}
                    None => out.push(tracked),
                }
            }
        }
    };
    take(first, &mut out, &mut queue, &asked);
    while let Some(next) = (!queue.is_empty()).then(|| queue.remove(0)) {
        if asked.len() >= MOST_SERVERS {
            break;
        }
        asked.push(next.clone());
        // A server further on that can't be reached, or knows nothing,
        // leaves the last state known.
        if let Ok(Some(reports)) = ask(&next, true) {
            take(reports, &mut out, &mut queue, &asked);
        }
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DELIVERED: &str = "Content-Type: multipart/related; boundary=%%%%; type=tracking-status\r\n\
.Dot-Stuffed-Header: as an example\r\n\
\r\n\
--%%%%\r\n\
Content-Type: message/tracking-status\r\n\
\r\n\
Original-Envelope-Id: 12345-20010101@example.com\r\n\
Reporting-MTA: dns; example2.com\r\n\
Arrival-Date: Mon, 1 Jan 2001 15:15:15 -0500\r\n\
\r\n\
Original-Recipient: rfc822; user1@example1.com\r\n\
Final-Recipient: rfc822; user1@example1.com\r\n\
Action: transferred\r\n\
Remote-MTA: dns; example3.com\r\n\
Status: 2.4.0\r\n\
\r\n\
Original-Recipient: rfc822; user2@example1.com\r\n\
Final-Recipient: rfc822; user2@example1.com\r\n\
Action: delayed\r\n\
Status: 4.4.1 (No answer from host)\r\n\
\r\n\
--%%%%--\r\n";

    /// A fixture server answering one connection with `script`: what it
    /// says first, then for each line it reads, its answer.
    fn serve(
        greeting: &str,
        answers: Vec<(&'static str, String)>,
    ) -> (u16, crate::sys::thread::JoinHandle<Vec<String>>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let greeting = greeting.to_owned();
        let server = crate::sys::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket.write_all(greeting.as_bytes()).unwrap();
            let mut reader = BufReader::new(socket.try_clone().unwrap());
            let mut seen = Vec::new();
            for (expect, answer) in answers {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let line = line.trim_end().to_owned();
                assert!(line.starts_with(expect), "{line}");
                seen.push(line);
                socket.write_all(answer.as_bytes()).unwrap();
            }
            seen
        });
        (port, server)
    }

    #[test]
    fn status_lines_read_with_their_reasons() -> Result<()> {
        let s = Status::read("-TEMP/MTQP/admin Service down for admin, call back later\r\n")?;
        assert_eq!(s.indicator, "-TEMP");
        assert_eq!(s.reasons, ["mtqp", "admin"]);
        assert_eq!(s.text, "Service down for admin, call back later");
        assert!(!s.positive());
        assert!(Status::read("+OK+/MTQP ready")?.multiline());
        assert!(Status::read("220 smtp.example ESMTP").is_err());
        Ok(())
    }

    #[test]
    fn a_plain_server_is_asked_and_its_statuses_read() -> Result<()> {
        let body: String = DELIVERED
            .lines()
            .map(|l| {
                if l.starts_with('.') {
                    format!(".{l}\r\n")
                } else {
                    format!("{l}\r\n")
                }
            })
            .collect();
        let (port, server) = serve(
            "+OK+/MTQP MTQP server ready\r\nvnd.com.example.option with a very long\r\n  list\r\n.\r\n",
            vec![
                (
                    "TRACK 12345-20010101@example.com YWJjZGVmZ2gK",
                    format!("+OK+ Tracking information follows\r\n{body}.\r\n"),
                ),
                ("QUIT", "+OK bye\r\n".into()),
            ],
        );
        let found = ask(
            "127.0.0.1",
            port,
            false,
            "12345-20010101@example.com",
            "YWJjZGVmZ2gK",
            &native_tls::TlsConnector::new()?,
        )?
        .unwrap();
        server.join().unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reporting_mta, "example2.com");
        assert_eq!(found[0].recipients[0].action, Action::Transferred);
        assert_eq!(found[0].recipients[0].remote_mta, "example3.com");
        assert_eq!(found[0].recipients[1].action, Action::Delayed);
        // Asked of this computer's own addresses only for the person's
        // server, not for one a server named.
        assert!(connect("127.0.0.1", port, true).is_err());
        Ok(())
    }

    #[test]
    fn a_server_that_knows_nothing_says_so() -> Result<()> {
        let (port, server) = serve(
            "+OK/MTQP ready\r\n",
            vec![
                ("TRACK a@b s", "-ERR/noinfo never seen it\r\n".into()),
                ("QUIT", "+OK\r\n".into()),
            ],
        );
        let tls = native_tls::TlsConnector::new()?;
        assert_eq!(ask("127.0.0.1", port, false, "a@b", "s", &tls)?, None);
        server.join().unwrap();
        let (port, server) = serve(
            "+OK/MTQP ready\r\n",
            vec![
                ("TRACK a@b s", "-TEMP/unavailable later\r\n".into()),
                ("QUIT", "+OK\r\n".into()),
            ],
        );
        let e = ask("127.0.0.1", port, false, "a@b", "s", &tls).unwrap_err();
        assert!(format!("{e:#}").contains("unavailable: later"), "{e:#}");
        server.join().unwrap();
        let (port, server) = serve("-ERR/MTQP/unavailable Service down\r\n", vec![]);
        assert!(ask("127.0.0.1", port, false, "a@b", "s", &tls).is_err());
        server.join().unwrap();
        Ok(())
    }

    #[test]
    fn transfers_are_followed_to_the_next_server() -> Result<()> {
        let first = statuses(DELIVERED);
        let next = statuses(
            &DELIVERED
                .replace(
                    "Reporting-MTA: dns; example2.com",
                    "Reporting-MTA: dns; example3.com",
                )
                .replace(
                    "Action: transferred\r\nRemote-MTA: dns; example3.com\r\nStatus: 2.4.0",
                    "Action: delivered\r\nStatus: 2.5.0",
                )
                .replace("Action: delayed", "Action: opaque"),
        );
        let mut asked = Vec::new();
        let found = track_with("smtp.example.com", "e@x", "s", &mut |host, public_only| {
            asked.push((host.to_owned(), public_only));
            Ok(Some(match host {
                "smtp.example.com" => first.clone(),
                "example3.com" => next.clone(),
                _ => Vec::new(),
            }))
        })?
        .unwrap();
        assert_eq!(
            asked,
            [
                ("smtp.example.com".to_owned(), false),
                ("example3.com".to_owned(), true)
            ]
        );
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].status.action, Action::Delivered);
        assert_eq!(found[0].server, "example3.com");
        // What the later server doesn't know leaves what the first said.
        assert_eq!(found[1].status.action, Action::Delayed);
        assert_eq!(found[1].server, "example2.com");
        // Nothing known by the first server: nothing to say.
        assert_eq!(
            track_with("smtp.example.com", "e@x", "s", &mut |_, _| Ok(None))?,
            None
        );
        assert!(track_with("smtp.example.com", "", "s", &mut |_, _| Ok(None)).is_err());
        Ok(())
    }
}
