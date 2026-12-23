use super::*;
use crate::manage::speech::player::Input;
use std::os::unix::net::UnixListener;

/// A Speech Dispatcher of the test's: answers each command as the real one
/// does, writes down what it was sent, and sends the events `after_speak`
/// gives once a message is queued (with its id, 7).
struct Server {
    path: PathBuf,
    sent: Arc<Mutex<Vec<String>>>,
    _dir: TempDir,
}

/// A folder of the test's own, removed afterwards.
struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}

fn temp_dir() -> TempDir {
    let dir = crate::sys::temp_dir().join(format!(
        "picacho-ssip-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    TempDir(dir)
}

fn server(after_speak: impl Fn(&mut UnixStream) + Send + 'static) -> Server {
    server_pausing(true, after_speak)
}

/// `server`, whose module pauses at a word (sends 704) where `pauses`, or
/// never (as one without index marks).
fn server_pausing(pauses: bool, after_speak: impl Fn(&mut UnixStream) + Send + 'static) -> Server {
    let dir = temp_dir();
    let path = dir.0.join("speechd.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let sent = Arc::new(Mutex::new(Vec::new()));
    let log = sent.clone();
    crate::sys::thread::spawn(move || {
        let Ok((stream, _)) = listener.accept() else {
            return;
        };
        let mut writer = stream.try_clone().unwrap();
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        let mut data = false;
        loop {
            line.clear();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
            let got = line.trim_end_matches(['\r', '\n']).to_owned();
            log.lock().unwrap().push(got.clone());
            let answer: &[u8] = if data {
                if got != "." {
                    continue;
                }
                data = false;
                writer
                    .write_all(b"225-7\r\n225 OK MESSAGE QUEUED\r\n")
                    .unwrap();
                after_speak(&mut writer);
                continue;
            } else if got == "SPEAK" {
                data = true;
                b"230 OK RECEIVING DATA\r\n"
            } else if got.starts_with("SET SELF CLIENT_NAME") {
                b"208 OK CLIENT NAME SET\r\n"
            } else if got.starts_with("SET SELF LANGUAGE xx") {
                b"410 ERR INVALID LANGUAGE\r\n"
            } else if got.starts_with("SET") {
                b"203 OK SET\r\n"
            } else if got.starts_with("CANCEL") {
                b"210 OK CANCELED\r\n"
            } else if got == "PAUSE self" {
                writer.write_all(b"210 OK PAUSED\r\n").unwrap();
                if pauses {
                    writer
                        .write_all(b"704-7\r\n704-1\r\n704 PAUSED\r\n")
                        .unwrap();
                }
                continue;
            } else if got == "RESUME self" {
                writer.write_all(b"210 OK RESUMED\r\n").unwrap();
                if pauses {
                    writer
                        .write_all(b"705-7\r\n705-1\r\n705 RESUMED\r\n")
                        .unwrap();
                }
                continue;
            } else {
                b"300 ERR UNKNOWN\r\n"
            };
            writer.write_all(answer).unwrap();
        }
    });
    Server {
        path,
        sent,
        _dir: dir,
    }
}

fn connect(server: &Server) -> (Ssip, mpsc::Receiver<Input>) {
    let (events, received) = Events::for_tests();
    let conn = Conn::Unix(UnixStream::connect(&server.path).unwrap());
    (Ssip::start(conn, events).unwrap(), received)
}

fn next_event(received: &mpsc::Receiver<Input>) -> Event {
    received
        .recv_timeout(Duration::from_secs(5))
        .expect("an event")
        .into_event()
        .expect("an event, not a command")
}

#[test]
fn a_connection_names_itself_and_asks_for_ssml_and_events() {
    let server = server(|_| {});
    let (_ssip, _) = connect(&server);
    let sent = server.sent.lock().unwrap().clone();
    assert!(sent[0].starts_with("SET SELF CLIENT_NAME "));
    assert!(sent[0].ends_with(":picacho:read_aloud"));
    assert_eq!(
        sent[1..],
        [
            "SET SELF SSML_MODE on",
            "SET SELF NOTIFICATION ALL on",
            "SET SELF PRIORITY text"
        ]
    );
}

#[test]
fn an_utterance_is_spoken_as_marked_ssml_and_its_events_come_back_as_ours() {
    let server = server(|w| {
        w.write_all(b"701-7\r\n701-1\r\n701 BEGIN\r\n").unwrap();
        w.write_all(b"700-7\r\n700-1\r\n700-w6_3\r\n700 INDEX_MARK\r\n")
            .unwrap();
        w.write_all(b"702-7\r\n702-1\r\n702 END\r\n").unwrap();
        // Another client's (or an old) message: not ours.
        w.write_all(b"702-99\r\n702-1\r\n702 END\r\n").unwrap();
    });
    let (mut ssip, received) = connect(&server);
    ssip.speak(41, "Ready & <set>", Some("de"), Rate::new(200))
        .unwrap();
    assert_eq!(next_event(&received), Event::Started(41));
    assert_eq!(
        next_event(&received),
        Event::Word {
            id: 41,
            start: 6,
            len: Some(3)
        }
    );
    assert_eq!(next_event(&received), Event::Done(41));
    assert!(received.recv_timeout(Duration::from_millis(100)).is_err());
    let sent = server.sent.lock().unwrap().clone();
    let speak = sent.iter().position(|l| l == "SPEAK").unwrap();
    assert_eq!(sent[speak - 2], "SET SELF LANGUAGE de");
    assert_eq!(
        sent[speak - 1],
        format!("SET SELF RATE {}", ssip_rate(Rate::new(200)))
    );
    assert_eq!(
        sent[speak + 1],
        "<speak><mark name=\"w0_5\"/>Ready &amp; &lt;<mark name=\"w9_3\"/>set&gt;</speak>"
    );
    assert_eq!(sent[speak + 2], ".");
}

#[test]
fn language_and_rate_are_set_only_when_they_change() {
    let server = server(|_| {});
    let (mut ssip, _) = connect(&server);
    ssip.speak(1, "One.", Some("en"), Rate::NORMAL).unwrap();
    ssip.speak(2, "Two.", Some("en"), Rate::NORMAL).unwrap();
    // A language it has no voice for keeps the voice it had.
    ssip.speak(3, "Three.", Some("xx"), Rate::NORMAL).unwrap();
    let sent = server.sent.lock().unwrap().clone();
    let sets: Vec<&String> = sent[4..].iter().filter(|l| l.starts_with("SET")).collect();
    assert_eq!(
        sets,
        [
            "SET SELF LANGUAGE en",
            "SET SELF RATE 0",
            "SET SELF LANGUAGE xx"
        ]
    );
}

#[test]
fn stopping_cancels_and_a_cancelled_message_is_an_interruption() {
    let server = server(|w| {
        w.write_all(b"703-7\r\n703-1\r\n703 CANCELED\r\n").unwrap();
    });
    let (mut ssip, received) = connect(&server);
    ssip.speak(5, "Hello there.", None, Rate::NORMAL).unwrap();
    assert_eq!(next_event(&received), Event::Interrupted(5));
    ssip.stop();
    assert!(!ssip.broken);
    assert_eq!(
        server.sent.lock().unwrap().last().map(String::as_str),
        Some("CANCEL self")
    );
}

#[test]
fn a_server_that_goes_away_fails_the_utterance_and_breaks_the_connection() {
    let server = server(|w| {
        let _ = w.shutdown(Shutdown::Both);
    });
    let (mut ssip, received) = connect(&server);
    ssip.speak(9, "Bye.", None, Rate::NORMAL).unwrap();
    match next_event(&received) {
        Event::Failed(9, _) => {}
        other => panic!("{other:?}"),
    }
    assert!(ssip.speak(10, "Again.", None, Rate::NORMAL).is_err());
}

#[test]
fn a_server_that_doesnt_answer_breaks_the_connection() {
    let dir = temp_dir();
    let path = dir.0.join("silent.sock");
    let listener = UnixListener::bind(&path).unwrap();
    crate::sys::thread::spawn(move || {
        // Accepts, reads, never answers.
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 256];
        while stream.read(&mut buf).unwrap_or(0) > 0 {}
    });
    let (events, _received) = Events::for_tests();
    let conn = Conn::Unix(UnixStream::connect(&path).unwrap());
    let started = Instant::now();
    assert!(Ssip::start(conn, events).is_err());
    assert!(started.elapsed() < REPLY_WAIT + Duration::from_secs(2));
}

#[test]
fn lines_are_read_within_their_bounds() {
    let mut ok = std::io::Cursor::new(b"225-7\r\n225 OK\n".to_vec());
    assert_eq!(read_line(&mut ok).as_deref(), Some("225-7"));
    assert_eq!(read_line(&mut ok).as_deref(), Some("225 OK"));
    assert_eq!(read_line(&mut ok), None);
    let mut long = vec![b'7'; LINE_BYTES + 10];
    long.extend_from_slice(b"\r\n");
    assert_eq!(read_line(&mut std::io::Cursor::new(long)), None);
    // Cut off before its line break: not a line.
    assert_eq!(
        read_line(&mut std::io::Cursor::new(b"225 OK".to_vec())),
        None
    );
}

#[test]
fn reply_lines_are_parsed_strictly() {
    assert_eq!(parse_line("225-21"), Some((225, true, "21")));
    assert_eq!(
        parse_line("225 OK MESSAGE QUEUED"),
        Some((225, false, "OK MESSAGE QUEUED"))
    );
    assert_eq!(parse_line("22x OK"), None);
    assert_eq!(parse_line("225"), None);
    assert_eq!(parse_line("225:OK"), None);
    assert_eq!(parse_mark("w12_5"), Some((12, 5)));
    assert_eq!(parse_mark("__spd_1"), None);
    assert_eq!(parse_mark("w-1_5"), None);
}

#[test]
fn message_ids_are_remembered_within_bounds() {
    let mut shared = Shared::default();
    for i in 0..(KNOWN_MESSAGES as u64 + 20) {
        shared.remember(i, i + 1000);
    }
    assert_eq!(shared.messages.len(), KNOWN_MESSAGES);
    assert_eq!(shared.order.len(), KNOWN_MESSAGES);
    assert!(!shared.messages.contains_key(&0));
    assert_eq!(
        shared.forget(KNOWN_MESSAGES as u64 + 19),
        Some(KNOWN_MESSAGES as u64 + 1019)
    );
    assert_eq!(shared.messages.len(), KNOWN_MESSAGES - 1);
}

#[test]
fn ssml_marks_each_word_and_holds_nothing_xml_cant() {
    let text = "Héllo, \"wörld\"\u{0007}\nend";
    assert_eq!(
        ssml(text),
        "<speak><mark name=\"w0_6\"/>Héllo, &quot;<mark name=\"w9_6\"/>wörld&quot; <mark name=\"w18_3\"/>end</speak>"
    );
    // Every mark names a word of the text.
    for (start, len) in [(0, 6), (9, 6), (18, 3)] {
        assert!(text[start..start + len].chars().all(char::is_alphabetic));
    }
    // Words of text without spaces are marked too.
    let japanese = ssml("今日は晴れ");
    assert!(japanese.matches("<mark ").count() >= 2, "{japanese}");
}

#[test]
fn data_never_ends_early() {
    assert_eq!(
        data_block("<speak>hi</speak>"),
        "<speak>hi</speak>\r\n.\r\n"
    );
    assert_eq!(data_block("a\n.\n.b"), "a\r\n..\r\n..b\r\n.\r\n");
}

#[test]
fn speeds_map_onto_ssips_rates() {
    assert_eq!(ssip_rate(Rate::NORMAL), 0);
    assert_eq!(ssip_rate(Rate::new(300)), 100);
    assert_eq!(ssip_rate(Rate::new(50)), -100);
    assert_eq!(ssip_rate(Rate::new(200)), 63);
    assert!(ssip_rate(Rate::new(75)) < 0 && ssip_rate(Rate::new(75)) > -100);
}

#[test]
fn addresses_are_read_and_only_this_computer_is_reached() {
    let default = Some(PathBuf::from(
        "/run/user/1000/speech-dispatcher/speechd.sock",
    ));
    assert_eq!(
        parse_address("unix_socket:/tmp/s.sock", default.clone()),
        Some(Address::Unix("/tmp/s.sock".into()))
    );
    assert_eq!(
        parse_address("unix_socket", default.clone()),
        default.clone().map(Address::Unix)
    );
    assert_eq!(
        parse_address("unix_socket:relative.sock", default.clone()),
        None
    );
    assert_eq!(
        parse_address("inet_socket:127.0.0.1:6561", None),
        Some(Address::Tcp("127.0.0.1:6561".parse().unwrap()))
    );
    assert_eq!(
        parse_address("inet_socket:localhost", None),
        Some(Address::Tcp("127.0.0.1:6560".parse().unwrap()))
    );
    assert_eq!(
        parse_address("inet_socket:[::1]:7000", None),
        Some(Address::Tcp("[::1]:7000".parse().unwrap()))
    );
    assert_eq!(parse_address("inet_socket:192.168.1.5:6560", None), None);
    assert_eq!(parse_address("inet_socket:example.com:6560", None), None);
    assert_eq!(parse_address("inet_socket:127.0.0.1:port", None), None);
    assert_eq!(parse_address("carrier_pigeon:/x", default), None);
}

#[test]
fn a_socket_must_be_this_users() {
    let dir = temp_dir();
    let path = dir.0.join("mine.sock");
    let _listener = UnixListener::bind(&path).unwrap();
    assert!(ours(&path));
    assert!(!ours(&dir.0.join("missing.sock")));
    // Root's: not ours (unless the tests run as root).
    let root_owned = Path::new("/");
    // SAFETY: getuid has no preconditions.
    if unsafe { libc::getuid() } != 0 {
        assert!(!ours(root_owned));
    }
}

#[test]
fn client_names_are_plain() {
    let name = user_name();
    assert!(!name.is_empty() && name.len() <= 32);
    assert!(
        name.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    );
}

#[test]
fn a_module_that_pauses_at_a_word_is_paused_and_resumed() {
    let server = server(|_| {});
    let (mut ssip, received) = connect(&server);
    ssip.speak(3, "Hello there.", None, Rate::NORMAL).unwrap();
    assert!(ssip.pause());
    assert!(ssip.resume());
    // Neither pausing nor resuming is the player's business.
    assert!(received.recv_timeout(Duration::from_millis(100)).is_err());
    let sent = server.sent.lock().unwrap().clone();
    assert!(
        sent.ends_with(&["PAUSE self".to_owned(), "RESUME self".to_owned()]),
        "{sent:?}"
    );
}

#[test]
fn a_module_that_never_pauses_is_let_go_of_its_pause() {
    let server = server_pausing(false, |_| {});
    let (mut ssip, _) = connect(&server);
    ssip.speak(3, "Hello there.", None, Rate::NORMAL).unwrap();
    let started = Instant::now();
    assert!(!ssip.pause());
    assert!(started.elapsed() >= PAUSE_WAIT);
    // The player stops it then: cancelled, and the pause lifted so the
    // next message is spoken.
    ssip.stop();
    ssip.speak(4, "Again.", None, Rate::NORMAL).unwrap();
    let sent = server.sent.lock().unwrap().clone();
    let pause = sent.iter().position(|l| l == "PAUSE self").unwrap();
    assert_eq!(sent[pause + 1..pause + 3], ["CANCEL self", "RESUME self"]);
    assert_eq!(sent.iter().filter(|l| *l == "RESUME self").count(), 1);
}
