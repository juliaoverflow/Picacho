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

/// Runs a turn against the relay's side of the session, `script` (after
/// its reply to ATRN); gives what came and what this end wrote.
fn run(script: &[u8]) -> (Result<Vec<Relayed>>, String) {
    let mut replies = b"250 OK now reversing\r\n".to_vec();
    replies.extend_from_slice(script);
    let mut session = Session::new(Scripted {
        replies: std::io::Cursor::new(replies),
        written: Vec::new(),
    });
    let got = turn(&mut session, &["ana.example".into()]);
    let written = String::from_utf8_lossy(&session.reader.into_inner().written).into_owned();
    (got, written)
}

/// The replies this end wrote, after ATRN.
fn replies(written: &str) -> Vec<&str> {
    written
        .lines()
        .skip(1)
        .filter(|l| !l.starts_with("250-"))
        .collect()
}

#[test]
fn ehlo_offers_pipelining_chunking_and_size() {
    let (got, written) = run(b"EHLO relay.example\r\nQUIT\r\n");
    assert!(got.unwrap().is_empty());
    for keyword in [
        "250-PIPELINING\r\n",
        "250-CHUNKING\r\n",
        &format!("250-SIZE {MAX_MESSAGE_BYTES}\r\n"),
    ] {
        assert!(written.contains(keyword), "{written}");
    }
}

/// RFC 3030: pipelined BDAT chunks make the message as is, bare line ends
/// and leading dots included; each chunk is answered in order.
#[test]
fn chunks_make_the_message_as_is() -> Result<()> {
    let mut script = b"EHLO relay.example\r\nMAIL FROM:<bo@example.se> SIZE=14 BODY=8BITMIME\r\nRCPT TO:<ana@ana.example>\r\nBDAT 8\r\nSubject:".to_vec();
    script.extend_from_slice(b"BDAT 6 LAST\r\n\n.x\0\r\n");
    script.extend_from_slice(b"QUIT\r\n");
    let (got, written) = run(&script);
    let got = got?;
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].data, b"Subject:\n.x\0\r\n");
    assert_eq!(
        replies(&written),
        [
            "220 Picacho ODMR ready",
            "250 SMTPUTF8",
            "250 OK",
            "250 OK",
            "250 8 octets taken",
            "250 OK",
            "221 Bye"
        ]
    );
    Ok(())
}

/// A chunk outside a transaction is read past (RFC 3030 §2), so the
/// commands after it are still understood.
#[test]
fn a_chunk_without_a_transaction_is_read_past() -> Result<()> {
    let script = b"BDAT 9 LAST\r\nRCPT TO:<NOOP\r\nQUIT\r\n";
    let (got, written) = run(script);
    assert!(got?.is_empty());
    assert_eq!(
        replies(&written),
        [
            "220 Picacho ODMR ready",
            "503 RCPT first",
            "250 OK",
            "221 Bye"
        ]
    );
    Ok(())
}

/// SIZE: a message declared larger than this end takes is refused before
/// it's sent; the transaction can begin again.
#[test]
fn a_declared_size_too_large_is_refused_up_front() -> Result<()> {
    let script = format!(
        "MAIL FROM:<bo@example.se> SIZE={}\r\nMAIL FROM:<bo@example.se> SIZE=5\r\nQUIT\r\n",
        MAX_MESSAGE_BYTES + 1
    );
    let (got, written) = run(script.as_bytes());
    assert!(got?.is_empty());
    assert_eq!(
        replies(&written),
        [
            "220 Picacho ODMR ready",
            "552 Message too big",
            "250 OK",
            "221 Bye"
        ]
    );
    Ok(())
}

/// A chunk whose size can't be taken ends the session, keeping what was
/// already taken: the relay handed it over with its 250.
#[test]
fn messages_taken_survive_a_broken_session() -> Result<()> {
    let script = b"MAIL FROM:<bo@example.se>\r\nRCPT TO:<ana@ana.example>\r\nDATA\r\nHi\r\n.\r\nMAIL FROM:<bo@example.se>\r\nRCPT TO:<ana@ana.example>\r\nBDAT 99999999999999999999\r\n";
    let (got, written) = run(script);
    let got = got?;
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].data, b"Hi\r\n");
    assert!(written.ends_with("421 Closing\r\n"), "{written}");
    // With nothing taken, the session's end is an error.
    let (got, _) = run(b"MAIL FROM:<bo@example.se>\r\n");
    assert!(got.is_err());
    Ok(())
}

/// A DATA line longer than one read keeps a dot that isn't at the start
/// of its line.
#[test]
fn only_a_lines_real_start_is_unstuffed() -> Result<()> {
    let long = "a".repeat(PIECE);
    let script = format!(
        "MAIL FROM:<bo@example.se>\r\nRCPT TO:<ana@ana.example>\r\nDATA\r\n{long}.b\r\n..c\r\n.\r\nQUIT\r\n"
    );
    let (got, _) = run(script.as_bytes());
    let got = got?;
    assert_eq!(got[0].data, format!("{long}.b\r\n.c\r\n").into_bytes());
    Ok(())
}

/// The recipients past `MAX_RECIPIENTS` are refused for their number
/// (452), for the relay to send in another transaction.
#[test]
fn recipients_past_the_most_are_refused_for_now() -> Result<()> {
    let mut script = String::from("MAIL FROM:<bo@example.se>\r\n");
    for n in 0..=MAX_RECIPIENTS {
        script.push_str(&format!("RCPT TO:<r{n}@ana.example>\r\n"));
    }
    script.push_str("DATA\r\nHi\r\n.\r\nQUIT\r\n");
    let (got, written) = run(script.as_bytes());
    let got = got?;
    assert_eq!(got[0].to.len(), MAX_RECIPIENTS);
    assert_eq!(written.matches("452 Too many recipients").count(), 1);
    Ok(())
}

#[test]
fn size_is_read_after_the_path() {
    assert_eq!(size_in("MAIL FROM:<A@B> SIZE=12 BODY=8BITMIME"), Some(12));
    assert_eq!(size_in("MAIL FROM:<SIZE=9@B>"), None);
    assert_eq!(size_in("MAIL FROM:<A@B> SIZE=X"), None);
}
