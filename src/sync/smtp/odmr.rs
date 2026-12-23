//! On-Demand Mail Relay (ODMR, RFC 2645): mail for a domain whose own
//! server is only sometimes connected waits at its provider's relay; the
//! client signs in there (port 366), asks for the domain's mail (ATRN),
//! and the two swap roles on the same connection: the relay delivers each
//! waiting message as an SMTP client would, and this end takes them as an
//! SMTP server, then hands them on (to the account's inbox).
use super::{Endpoint, Patience, Session, open};
use anyhow::{Result, bail, ensure};
use std::io::{BufRead, BufReader, Read, Write};
use std::time::Duration;
use web_time::Instant;

/// The relay's port for ODMR (RFC 2645 §3).
pub(crate) const PORT: u16 = 366;
/// The most one message may be: offered as SIZE (RFC 1870), so the relay
/// knows before it sends one.
const MAX_MESSAGE_BYTES: usize = 100 * 1024 * 1024;
/// The most one turn takes, every message together: they are held in
/// memory until filed in the inbox. Past it the relay is told to keep the
/// rest for the next turn (452).
const MAX_TURN_BYTES: usize = 256 * 1024 * 1024;
/// The most messages one turn takes; the rest wait at the relay (452).
const MAX_MESSAGES: usize = 10_000;
/// The most recipients one message names here (RFC 5321 §4.5.3.1.8 asks
/// for 100 at least); the relay sends the rest in another transaction.
const MAX_RECIPIENTS: usize = 1_000;
/// The most transactions refused for the turn's limits before the relay,
/// which should stop, is left.
const MAX_REFUSED: usize = 100;
/// The longest a command line may be: RFC 5321 §4.5.3.1.4's 512 octets,
/// with room for extensions' parameters.
const MAX_LINE: usize = 4096;
/// The longest one message may take to arrive.
const MAX_MESSAGE_TIME: Duration = Duration::from_secs(30 * 60);
/// The longest a turn lasts: a relay that sends no more mail but keeps
/// talking is left then, the mail it handed over kept.
const MAX_TURN_TIME: Duration = Duration::from_secs(2 * 60 * 60);
/// Replies held back while the relay's pipelined commands are read (RFC
/// 2920 §3.2) go out at least at this size.
const MAX_HELD_REPLIES: usize = 16 * 1024;
/// How much of a message is read at once.
const PIECE: usize = 64 * 1024;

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
                && d.len() <= 253
                && d.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-.".contains(c)),
            t!("sync-smtp-thats-not-a-domain-name")
        );
    }
    let (mut session, limits) = crate::sync::sasl::signing_in(|| open(endpoint, secret, tls))?;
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

/// ATRN, then the swapped session, until the relay QUITs. Messages taken
/// (answered 250) are the relay's no longer, so they are returned even
/// where the session then breaks.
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
    let mut server = Server {
        reader: &mut session.reader,
        held: Vec::new(),
    };
    let mut out = Vec::new();
    match server.serve(&mut out) {
        Ok(()) => Ok(out),
        Err(e) if !out.is_empty() => {
            #[cfg(any(target_os = "android", target_os = "ios"))]
            log::warn!("ODMR: the relay's session ended early: {e:#}");
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            eprintln!("Picacho: ODMR: the relay's session ended early: {e:#}");
            Ok(out)
        }
        Err(e) => Err(e),
    }
}

/// Why a message being received isn't kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Overflow {
    /// Larger than `MAX_MESSAGE_BYTES`: refused for good (552).
    Message,
    /// Past the turn's `MAX_TURN_BYTES`: kept at the relay for next time
    /// (452).
    Turn,
}
impl Overflow {
    fn reply(self) -> &'static str {
        match self {
            Self::Message => "552 Message too big",
            Self::Turn => "452 Too much mail for one turn, keep the rest",
        }
    }
}

/// The transaction the relay is in.
#[derive(Default)]
struct Transaction {
    /// MAIL was taken.
    open: bool,
    message: Relayed,
    /// BDAT chunks have begun the message (DATA can't follow, RFC 3030 §3).
    chunked: bool,
    overflow: Option<Overflow>,
    started: Option<Instant>,
}

/// This end of the swapped session: an SMTP server for the relay.
struct Server<'a, S: Read + Write + Patience> {
    reader: &'a mut BufReader<S>,
    /// Replies not yet sent: with PIPELINING they go once the relay's
    /// commands read so far are answered (RFC 2920 §3.2).
    held: Vec<u8>,
}
impl<S: Read + Write + Patience> Server<'_, S> {
    fn say(&mut self, line: &str) -> Result<()> {
        self.held.extend_from_slice(line.as_bytes());
        self.held.extend_from_slice(b"\r\n");
        if self.held.len() >= MAX_HELD_REPLIES {
            self.flush()?;
        }
        Ok(())
    }
    fn flush(&mut self) -> Result<()> {
        if !self.held.is_empty() {
            let stream = self.reader.get_mut();
            stream.write_all(&self.held)?;
            stream.flush()?;
            self.held.clear();
        }
        Ok(())
    }
    /// Before a read that may wait for the relay: what it is waiting for
    /// goes first.
    fn before_read(&mut self) -> Result<()> {
        if self.reader.buffer().is_empty() {
            self.flush()?;
        }
        Ok(())
    }
    /// The next command line; `None` for one too long, which is read past.
    fn line(&mut self) -> Result<Option<String>> {
        self.before_read()?;
        let mut raw = Vec::new();
        let n = self
            .reader
            .by_ref()
            .take(MAX_LINE as u64)
            .read_until(b'\n', &mut raw)?;
        ensure!(n > 0, t!("sync-smtp-odmr-the-relay-closed-the-connection"));
        if !raw.ends_with(b"\n") {
            // The rest of the line, a piece at a time: the wire's budget
            // bounds a relay that never ends it.
            loop {
                raw.clear();
                let n = self
                    .reader
                    .by_ref()
                    .take(PIECE as u64)
                    .read_until(b'\n', &mut raw)?;
                ensure!(n > 0, t!("sync-smtp-odmr-the-relay-closed-the-connection"));
                if raw.ends_with(b"\n") {
                    return Ok(None);
                }
            }
        }
        let line = String::from_utf8_lossy(&raw);
        Ok(Some(line.trim_end_matches(['\r', '\n']).to_owned()))
    }

    /// Takes messages until QUIT, adding each to `out` as it is answered.
    fn serve(&mut self, out: &mut Vec<Relayed>) -> Result<()> {
        self.say("220 Picacho ODMR ready")?;
        let mut current = Transaction::default();
        let mut taken = 0usize;
        let mut refused = 0usize;
        // A message refused for the turn's size: the rest wait too.
        let mut turn_full = false;
        let ends = Instant::now() + MAX_TURN_TIME;
        loop {
            if Instant::now() >= ends {
                self.say("421 Turn over")?;
                self.flush()?;
                return Ok(());
            }
            let Some(line) = self.line()? else {
                self.say("500 Line too long")?;
                continue;
            };
            let upper = line.to_ascii_uppercase();
            let verb = upper.split_whitespace().next().unwrap_or_default();
            match verb {
                "EHLO" => {
                    current = Transaction::default();
                    self.say(&format!(
                        "250-Picacho\r\n250-8BITMIME\r\n250-PIPELINING\r\n250-CHUNKING\r\n250-SIZE {MAX_MESSAGE_BYTES}\r\n250 SMTPUTF8"
                    ))?;
                }
                "HELO" => {
                    current = Transaction::default();
                    self.say("250 Picacho")?;
                }
                "MAIL" => {
                    if current.open {
                        self.say("503 Already in a transaction")?;
                        continue;
                    }
                    let Some(from) = path_in(&line) else {
                        self.say("501 Syntax: MAIL FROM:<address>")?;
                        continue;
                    };
                    let declared = size_in(&upper);
                    let full = turn_full
                        || taken >= MAX_TURN_BYTES
                        || out.len() >= MAX_MESSAGES
                        || declared.is_some_and(|n| taken.saturating_add(n) > MAX_TURN_BYTES);
                    if declared.is_some_and(|n| n > MAX_MESSAGE_BYTES) {
                        self.say("552 Message too big")?;
                    } else if full {
                        refused += 1;
                        ensure!(
                            refused <= MAX_REFUSED,
                            t!("sync-smtp-odmr-the-relay-sent-too-many-messages")
                        );
                        self.say("452 Too much mail for one turn, keep the rest")?;
                    } else {
                        current = Transaction {
                            open: true,
                            message: Relayed {
                                from,
                                ..Default::default()
                            },
                            started: Some(Instant::now()),
                            ..Default::default()
                        };
                        self.say("250 OK")?;
                    }
                }
                "RCPT" => {
                    if !current.open {
                        self.say("503 MAIL first")?;
                        continue;
                    }
                    match path_in(&line) {
                        Some(to) if !to.is_empty() => {
                            if current.message.to.len() >= MAX_RECIPIENTS {
                                self.say("452 Too many recipients")?;
                            } else {
                                current.message.to.push(to);
                                self.say("250 OK")?;
                            }
                        }
                        _ => self.say("501 Syntax: RCPT TO:<address>")?,
                    }
                }
                "DATA" => {
                    if !current.open || current.message.to.is_empty() {
                        self.say("503 RCPT first")?;
                        continue;
                    }
                    if current.chunked {
                        self.say("503 BDAT already began this message")?;
                        continue;
                    }
                    self.say("354 Go ahead")?;
                    self.data(&mut current, taken)?;
                    turn_full |=
                        self.finish(&mut current, out, &mut taken)? == Some(Overflow::Turn);
                }
                "BDAT" => {
                    let mut words = line.split_whitespace().skip(1);
                    let size = words
                        .next()
                        .filter(|n| {
                            !n.is_empty() && n.len() <= 20 && n.bytes().all(|b| b.is_ascii_digit())
                        })
                        .and_then(|n| n.parse::<u64>().ok());
                    let last = words.next().is_some_and(|w| w.eq_ignore_ascii_case("LAST"));
                    let Some(size) = size.filter(|n| *n <= MAX_MESSAGE_BYTES as u64) else {
                        // The chunk's end can't be found, or is past any
                        // message taken here: the session can't go on.
                        self.say("552 Message too big")?;
                        self.say("421 Closing")?;
                        self.flush()?;
                        bail!(t!("sync-smtp-odmr-a-relayed-message-is-too-large"));
                    };
                    let size = size as usize;
                    if !current.open || current.message.to.is_empty() {
                        // RFC 3030 §2: a chunk is read, whatever its command's fate.
                        self.bytes(size, None, Instant::now() + MAX_MESSAGE_TIME)?;
                        self.say("503 RCPT first")?;
                        continue;
                    }
                    current.chunked = true;
                    self.chunk(&mut current, size, taken)?;
                    if let Some(overflow) = current.overflow {
                        // RFC 3030 §4.2: the transaction ends; chunks
                        // already sent after this one are read and refused.
                        current = Transaction::default();
                        turn_full |= overflow == Overflow::Turn;
                        self.say(overflow.reply())?;
                    } else if last {
                        turn_full |=
                            self.finish(&mut current, out, &mut taken)? == Some(Overflow::Turn);
                    } else {
                        self.say(&format!("250 {size} octets taken"))?;
                    }
                }
                "RSET" => {
                    current = Transaction::default();
                    self.say("250 OK")?;
                }
                "NOOP" => self.say("250 OK")?,
                "QUIT" => {
                    self.say("221 Bye")?;
                    self.flush()?;
                    return Ok(());
                }
                _ => self.say("502 Not implemented")?,
            }
        }
    }

    /// The end of a message: kept and answered 250, or refused for its
    /// size (which is returned).
    fn finish(
        &mut self,
        current: &mut Transaction,
        out: &mut Vec<Relayed>,
        taken: &mut usize,
    ) -> Result<Option<Overflow>> {
        let done = std::mem::take(current);
        if let Some(overflow) = done.overflow {
            self.say(overflow.reply())?;
            return Ok(Some(overflow));
        }
        // The envelope is held too.
        let envelope =
            done.message.from.len() + done.message.to.iter().map(String::len).sum::<usize>();
        *taken += done.message.data.len() + envelope;
        out.push(done.message);
        self.say("250 OK")?;
        Ok(None)
    }

    /// Whether `current` may hold `more` bytes, noting why not.
    fn room(current: &mut Transaction, more: usize, taken: usize) -> bool {
        if current.overflow.is_some() {
            return false;
        }
        let size = current.message.data.len().saturating_add(more);
        current.overflow = if size > MAX_MESSAGE_BYTES {
            Some(Overflow::Message)
        } else if taken.saturating_add(size) > MAX_TURN_BYTES {
            Some(Overflow::Turn)
        } else {
            None
        };
        if current.overflow.is_some() {
            current.message.data = Vec::new();
        }
        current.overflow.is_none()
    }

    /// `n` bytes of the relay's, added to `into` (else read past), a piece
    /// at a time within `deadline`.
    fn bytes(
        &mut self,
        mut n: usize,
        mut into: Option<&mut Vec<u8>>,
        deadline: Instant,
    ) -> Result<()> {
        self.before_read()?;
        let mut piece = vec![0; PIECE.min(n)];
        while n > 0 {
            let want = PIECE.min(n);
            let got = self.reader.read(&mut piece[..want])?;
            ensure!(
                got > 0,
                t!("sync-smtp-odmr-the-relay-closed-the-connection")
            );
            if let Some(into) = into.as_deref_mut() {
                into.extend_from_slice(&piece[..got]);
            }
            n -= got;
            self.reader.get_mut().received();
            ensure!(
                Instant::now() < deadline,
                t!("sync-smtp-odmr-a-relayed-message-is-too-large")
            );
        }
        Ok(())
    }

    /// A BDAT chunk of `size` bytes for `current` (RFC 3030 §2), as is.
    fn chunk(&mut self, current: &mut Transaction, size: usize, taken: usize) -> Result<()> {
        let deadline = current.started.unwrap_or_else(Instant::now) + MAX_MESSAGE_TIME;
        if Self::room(current, size, taken) {
            current.message.data.reserve(size);
            self.bytes(size, Some(&mut current.message.data), deadline)
        } else {
            self.bytes(size, None, deadline)
        }
    }

    /// DATA's lines until the lone dot (RFC 5321 §4.1.1.4), the doubled
    /// leading dots undone (§4.5.2). A line longer than a piece is read in
    /// pieces, and only a line's real start is unstuffed.
    fn data(&mut self, current: &mut Transaction, taken: usize) -> Result<()> {
        let deadline = current.started.unwrap_or_else(Instant::now) + MAX_MESSAGE_TIME;
        let mut line_start = true;
        let mut raw = Vec::new();
        loop {
            self.before_read()?;
            raw.clear();
            let n = self
                .reader
                .by_ref()
                .take(PIECE as u64)
                .read_until(b'\n', &mut raw)?;
            ensure!(n > 0, t!("sync-smtp-odmr-the-relay-closed-the-connection"));
            self.reader.get_mut().received();
            ensure!(
                Instant::now() < deadline,
                t!("sync-smtp-odmr-a-relayed-message-is-too-large")
            );
            if line_start && (raw == b".\r\n" || raw == b".\n") {
                return Ok(());
            }
            let piece = match raw.strip_prefix(b".") {
                Some(rest) if line_start => rest,
                _ => &raw[..],
            };
            line_start = raw.ends_with(b"\n");
            if Self::room(current, piece.len(), taken) {
                current.message.data.extend_from_slice(piece);
            }
        }
    }
}

/// MAIL FROM's SIZE= (RFC 1870 §6), where it names a number: among the
/// parameters after the path.
fn size_in(upper: &str) -> Option<usize> {
    let (_, parameters) = upper.split_once('>')?;
    let n: u64 = parameters
        .split_whitespace()
        .find_map(|w| w.strip_prefix("SIZE="))?
        .parse()
        .ok()?;
    Some(usize::try_from(n).unwrap_or(usize::MAX))
}

/// The address in `MAIL FROM:<…>` or `RCPT TO:<…>`.
fn path_in(line: &str) -> Option<String> {
    let open = line.find('<')?;
    let close = open + line[open..].find('>')?;
    Some(line[open + 1..close].trim().to_owned())
}

#[cfg(test)]
#[path = "odmr_tests.rs"]
mod tests;
