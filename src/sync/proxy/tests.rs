use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

/// What a fake proxy was told.
#[derive(Debug, Default, Clone, PartialEq)]
struct Heard {
    target: String,
    user: Option<String>,
    pass: Option<String>,
    authorization: Option<String>,
}

/// A SOCKS5 proxy on this computer that takes `connections` tunnels,
/// asking for a password when `auth`, and then speaks for the server
/// itself: `* OK <target>`.
fn socks5_proxy(connections: usize, auth: bool) -> (u16, mpsc::Receiver<Heard>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    crate::sys::thread::spawn(move || {
        for _ in 0..connections {
            let Ok((mut s, _)) = listener.accept() else {
                return;
            };
            let mut heard = Heard::default();
            let mut head = [0u8; 2];
            s.read_exact(&mut head).unwrap();
            let mut methods = vec![0u8; head[1] as usize];
            s.read_exact(&mut methods).unwrap();
            if auth {
                assert!(methods.contains(&2));
                s.write_all(&[5, 2]).unwrap();
                let mut v = [0u8; 2];
                s.read_exact(&mut v).unwrap();
                let mut user = vec![0u8; v[1] as usize];
                s.read_exact(&mut user).unwrap();
                let mut plen = [0u8];
                s.read_exact(&mut plen).unwrap();
                let mut pass = vec![0u8; plen[0] as usize];
                s.read_exact(&mut pass).unwrap();
                heard.user = Some(String::from_utf8(user).unwrap());
                heard.pass = Some(String::from_utf8(pass).unwrap());
                s.write_all(&[1, 0]).unwrap();
            } else {
                s.write_all(&[5, 0]).unwrap();
            }
            let mut req = [0u8; 4];
            s.read_exact(&mut req).unwrap();
            let name = match req[3] {
                3 => {
                    let mut len = [0u8];
                    s.read_exact(&mut len).unwrap();
                    let mut name = vec![0u8; len[0] as usize];
                    s.read_exact(&mut name).unwrap();
                    String::from_utf8(name).unwrap()
                }
                1 => {
                    let mut ip = [0u8; 4];
                    s.read_exact(&mut ip).unwrap();
                    std::net::Ipv4Addr::from(ip).to_string()
                }
                _ => {
                    let mut ip = [0u8; 16];
                    s.read_exact(&mut ip).unwrap();
                    std::net::Ipv6Addr::from(ip).to_string()
                }
            };
            let mut port = [0u8; 2];
            s.read_exact(&mut port).unwrap();
            heard.target = format!("{name}:{}", u16::from_be_bytes(port));
            s.write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 0, 0]).unwrap();
            s.write_all(format!("* OK {}\r\n", heard.target).as_bytes())
                .unwrap();
            tx.send(heard).unwrap();
        }
    });
    (port, rx)
}

/// An HTTP proxy that takes `connections` CONNECT tunnels, then speaks for
/// the server: `* OK <target>`.
fn http_proxy(connections: usize) -> (u16, mpsc::Receiver<Heard>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    crate::sys::thread::spawn(move || {
        for _ in 0..connections {
            let Ok((s, _)) = listener.accept() else {
                return;
            };
            let mut reader = BufReader::new(s);
            let mut heard = Heard::default();
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            heard.target = line.split(' ').nth(1).unwrap_or_default().to_owned();
            loop {
                line.clear();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                if let Some(v) = line.strip_prefix("Proxy-Authorization: ") {
                    heard.authorization = Some(v.trim().to_owned());
                }
            }
            let s = reader.get_mut();
            s.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            s.write_all(format!("* OK {}\r\n", heard.target).as_bytes())
                .unwrap();
            tx.send(heard).unwrap();
        }
    });
    (port, rx)
}

/// The first line through the tunnel; the stream is handed over without
/// the handshake's time limits, as a direct one is.
fn greeting(stream: TcpStream) -> String {
    assert_eq!(stream.read_timeout().unwrap(), None);
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    line
}

fn manual(kind: Kind, port: u16) -> Settings {
    Settings {
        mode: Mode::Manual,
        kind,
        host: "127.0.0.1".into(),
        port,
        ..Settings::default()
    }
}

const QUICK: Patience = Patience {
    total: Duration::from_secs(10),
    each: Duration::from_secs(5),
};

#[test]
fn settings_are_checked() {
    assert_eq!(Settings::default().check(None), Ok(()));
    let ok = manual(Kind::Http, 3128);
    assert_eq!(ok.check(None), Ok(()));
    assert_eq!(
        Settings {
            host: "bad host".into(),
            ..ok.clone()
        }
        .check(None),
        Err(Problem::Host)
    );
    assert_eq!(
        Settings {
            host: "".into(),
            ..ok.clone()
        }
        .check(None),
        Err(Problem::Host)
    );
    assert_eq!(
        Settings {
            port: 0,
            ..ok.clone()
        }
        .check(None),
        Err(Problem::Port)
    );
    assert_eq!(
        Settings {
            username: "a:b".into(),
            ..ok.clone()
        }
        .check(None),
        Err(Problem::User)
    );
    // SOCKS5 user names may have colons; not control characters.
    let socks = Settings {
        kind: Kind::Socks5,
        username: "a:b".into(),
        ..ok.clone()
    };
    assert_eq!(socks.check(None), Ok(()));
    assert_eq!(
        Settings {
            username: "a\nb".into(),
            ..socks.clone()
        }
        .check(None),
        Err(Problem::User)
    );
    assert_eq!(ok.check(Some(&"p".repeat(256))), Err(Problem::Password));
    assert_eq!(ok.check(Some("pass\r\nX: y")), Err(Problem::Password));
    assert_eq!(
        Settings {
            bypass: "a\u{7}".into(),
            ..ok.clone()
        }
        .check(None),
        Err(Problem::Bypass)
    );
    let tor = Settings {
        mode: Mode::Tor,
        ..Settings::default()
    };
    assert_eq!(tor.check(None), Ok(()));
    assert_eq!(
        Settings {
            tor_port: 0,
            ..tor.clone()
        }
        .check(None),
        Err(Problem::TorPort)
    );
    let pac = Settings {
        mode: Mode::Pac,
        pac_url: "http://wpad.corp/wpad.dat".into(),
        ..Settings::default()
    };
    assert_eq!(pac.check(None), Ok(()));
    assert_eq!(
        Settings {
            pac_url: "file:///etc/proxy.pac".into(),
            ..pac.clone()
        }
        .check(None),
        Ok(())
    );
    for bad in [
        "",
        "wpad.dat",
        "javascript:alert(1)",
        "ftp://x/y.pac",
        "http://",
    ] {
        assert_eq!(
            Settings {
                pac_url: bad.into(),
                ..pac.clone()
            }
            .check(None),
            Err(Problem::PacUrl),
            "{bad}"
        );
    }
}

#[test]
fn settings_are_normalized_and_round_trip() {
    let s = Settings {
        host: "  Proxy.Bücher.example ".into(),
        tor_host: "[::1]".into(),
        bypass: " a.example ;b.example,\n<local> ".into(),
        username: " me ".into(),
        ..manual(Kind::Socks5, 1080)
    }
    .normalized();
    assert_eq!(s.host, "proxy.xn--bcher-kva.example");
    assert_eq!(s.tor_host, "::1");
    assert_eq!(s.bypass, "a.example, b.example, <local>");
    assert_eq!(s.username, "me");
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(parse(&json), s);
    // Unreadable or invalid saved settings fall back to the defaults.
    assert_eq!(parse("{not json"), Settings::default());
    assert_eq!(
        parse(r#"{"mode":"manual","host":"","port":1}"#),
        Settings::default()
    );
    // Fields missing from older saves take their defaults.
    let partial = parse(r#"{"mode":"tor"}"#);
    assert_eq!(
        (partial.mode, partial.tor_port, partial.mail),
        (Mode::Tor, DEFAULT_TOR_PORT, true)
    );
}

#[test]
fn this_computer_and_the_bypass_list_go_direct() {
    for host in [
        "localhost",
        "LOCALHOST.",
        "imap.localhost",
        "127.0.0.1",
        "127.8.9.1",
        "::1",
        "[::1]",
        "::ffff:127.0.0.1",
    ] {
        assert!(loopback(host), "{host}");
    }
    for host in ["localhost.example", "example.com", "10.0.0.1", "::2"] {
        assert!(!loopback(host), "{host}");
    }
    let bypass = Bypass::new("corp.example, 10.0.0.0/8, 2001:db8::/32, <local>");
    for host in [
        "corp.example",
        "mail.corp.example",
        "10.1.2.3",
        "2001:db8::5",
        "[2001:db8::5]",
        "intranet",
    ] {
        assert!(bypass.contains(host), "{host}");
    }
    for host in ["example.com", "notcorp.example", "11.0.0.1", "2001:db9::1"] {
        assert!(!bypass.contains(host), "{host}");
    }
    assert!(!Bypass::new("").contains("intranet"));
    let active = Active::new(
        Settings {
            bypass: "corp.example".into(),
            ..manual(Kind::Http, 3128)
        },
        Some(None),
    );
    assert!(matches!(
        active.ways("imap", "localhost", 143, true)[..],
        [Way::Direct]
    ));
    assert!(matches!(
        active.ways("imap", "imap.corp.example", 993, true)[..],
        [Way::Direct]
    ));
    assert!(matches!(
        active.ways("imap", "imap.example.com", 993, true)[..],
        [Way::Proxy(_)]
    ));
    // Tor ignores any bypass list: only this computer is reached directly.
    let tor = Active::new(
        Settings {
            mode: Mode::Tor,
            bypass: "corp.example".into(),
            ..Settings::default()
        },
        Some(None),
    );
    assert!(matches!(
        tor.ways("imap", "imap.corp.example", 993, true)[..],
        [Way::Proxy(_)]
    ));
    assert!(matches!(
        tor.ways("imap", "127.0.0.1", 1143, true)[..],
        [Way::Direct]
    ));
}

#[test]
fn mail_can_be_left_direct() {
    let active = Active::new(
        Settings {
            mail: false,
            ..manual(Kind::Socks5, 1080)
        },
        Some(None),
    );
    assert!(matches!(
        active.ways("imap", "imap.example.com", 993, true)[..],
        [Way::Direct]
    ));
    assert!(matches!(
        active.ways("https", "example.com", 443, false)[..],
        [Way::Proxy(_)]
    ));
    let direct = Active::new(
        Settings {
            mode: Mode::Direct,
            ..Settings::default()
        },
        Some(None),
    );
    assert!(matches!(
        direct.ways("https", "example.com", 443, false)[..],
        [Way::Direct]
    ));
}

#[test]
fn web_requests_get_proxy_urls_with_their_credentials() {
    let socks = Active::new(
        Settings {
            username: "me@corp".into(),
            has_password: true,
            ..manual(Kind::Socks5, 1080)
        },
        Some(Some(Zeroizing::new("p:ss w/rd".into()))),
    );
    let Way::Proxy(hop) = socks.ways("https", "example.com", 443, false).remove(0) else {
        panic!()
    };
    let url = socks.proxy_url(&hop, "example.com").unwrap();
    assert_eq!(url.scheme(), "socks5h");
    assert_eq!(url.username(), "me%40corp");
    assert_eq!(url.password(), Some("p%3Ass%20w%2Frd"));
    // What reqwest's matcher reads back from it.
    let intercept = Matcher::builder()
        .all(url.to_string())
        .build()
        .intercept(&"https://example.com/".parse().unwrap())
        .unwrap();
    assert_eq!(intercept.raw_auth(), Some(("me@corp", "p:ss w/rd")));
    let local_dns = Active::new(
        Settings {
            remote_dns: false,
            ..manual(Kind::Socks5, 1080)
        },
        Some(None),
    );
    let Way::Proxy(hop) = local_dns.ways("https", "example.com", 443, false).remove(0) else {
        panic!()
    };
    assert_eq!(
        local_dns.proxy_url(&hop, "example.com").unwrap().as_str(),
        "socks5://127.0.0.1:1080"
    );
    // Tor: a circuit per server, by credentials of its own.
    let tor = Active::new(
        Settings {
            mode: Mode::Tor,
            ..Settings::default()
        },
        Some(None),
    );
    let Way::Proxy(hop) = tor.ways("https", "a.example", 443, false).remove(0) else {
        panic!()
    };
    let a = tor.proxy_url(&hop, "a.example").unwrap();
    let b = tor.proxy_url(&hop, "b.example").unwrap();
    assert_eq!((a.scheme(), a.port()), ("socks5h", Some(9050)));
    assert_eq!(a.username(), b.username());
    assert_ne!(a.password(), b.password());
    // The system's proxy with Basic credentials keeps them.
    let matcher = Matcher::builder()
        .all("http://u:p%40ss@proxy.corp:3128")
        .build();
    let hop = hop_of(
        &matcher
            .intercept(&"https://x.example/".parse().unwrap())
            .unwrap(),
    )
    .unwrap();
    let system = Active::new(Settings::default(), Some(None));
    let url = system.proxy_url(&hop, "x.example").unwrap();
    assert_eq!(
        (url.host_str(), url.port(), url.username(), url.password()),
        (Some("proxy.corp"), Some(3128), "u", Some("p%40ss"))
    );
    // Credentials never show in debugging output.
    assert!(!format!("{hop:?}").contains("p@ss"), "{hop:?}");
    assert_eq!(
        basic_pair("Basic dTpwOnE="),
        Some(("u".into(), Zeroizing::new("p:q".into())))
    );
}

#[test]
fn mail_goes_through_a_socks5_proxy_by_name_with_its_password() {
    let (port, heard) = socks5_proxy(1, true);
    let settings = Settings {
        username: "alice".into(),
        has_password: true,
        ..manual(Kind::Socks5, port)
    };
    let active = Active::new(settings, Some(Some(Zeroizing::new("secret".into()))));
    let (stream, through) =
        connect_with(&active, Service::Imap, "imap.mail.test", 993, QUICK, false).unwrap();
    assert_eq!(
        through.as_deref(),
        Some(format!("socks5h://127.0.0.1:{port}").as_str())
    );
    assert_eq!(greeting(stream), "* OK imap.mail.test:993\r\n");
    let heard = heard.recv().unwrap();
    assert_eq!(heard.target, "imap.mail.test:993");
    assert_eq!(
        (heard.user.as_deref(), heard.pass.as_deref()),
        (Some("alice"), Some("secret"))
    );
}

#[test]
fn mail_goes_through_an_http_proxy_with_connect() {
    let (port, heard) = http_proxy(2);
    let settings = Settings {
        username: "bob".into(),
        has_password: true,
        ..manual(Kind::Http, port)
    };
    let active = Active::new(settings, Some(Some(Zeroizing::new("pw".into()))));
    let (stream, _) =
        connect_with(&active, Service::Smtp, "smtp.mail.test", 465, QUICK, false).unwrap();
    assert_eq!(greeting(stream), "* OK smtp.mail.test:465\r\n");
    let heard = heard.recv().unwrap();
    assert_eq!(heard.target, "smtp.mail.test:465");
    assert_eq!(heard.authorization.as_deref(), Some("Basic Ym9iOnB3"));
    // International names go in their ASCII form.
    let anonymous = Active::new(manual(Kind::Http, port), Some(None));
    let (stream, _) = connect_with(
        &anonymous,
        Service::Imap,
        "mail.bücher.test",
        993,
        QUICK,
        false,
    )
    .unwrap();
    assert_eq!(greeting(stream), "* OK mail.xn--bcher-kva.test:993\r\n");
}

#[test]
fn tor_isolates_each_server_and_never_goes_direct() {
    let (port, heard) = socks5_proxy(2, true);
    let settings = Settings {
        mode: Mode::Tor,
        tor_host: "127.0.0.1".into(),
        tor_port: port,
        ..Settings::default()
    };
    let active = Active::new(settings, Some(None));
    for host in ["imap.one.test", "imap.two.test"] {
        let (stream, _) = connect_with(&active, Service::Imap, host, 993, QUICK, false).unwrap();
        assert_eq!(greeting(stream), format!("* OK {host}:993\r\n"));
    }
    let (one, two) = (heard.recv().unwrap(), heard.recv().unwrap());
    assert_eq!(one.user, two.user);
    assert_eq!(one.pass.as_deref(), Some("imap.one.test"));
    assert_eq!(two.pass.as_deref(), Some("imap.two.test"));
    // Tor not running: the connection fails, rather than going around it.
    let closed = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let down = Active::new(
        Settings {
            mode: Mode::Tor,
            tor_port: closed,
            ..Settings::default()
        },
        Some(None),
    );
    let error = connect_with(&down, Service::Imap, "imap.one.test", 993, QUICK, false).unwrap_err();
    assert!(error.transient(), "{error}");
}

#[test]
fn a_pac_file_chooses_and_the_next_proxy_is_tried() {
    let (port, heard) = socks5_proxy(1, false);
    let closed = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let dir = crate::sys::temp_dir().join(format!("picacho-proxy-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("proxy.pac");
    crate::sys::fs::write(
        &path,
        format!(
            "function FindProxyForURL(url, host) {{
                if (shExpMatch(url, 'imap://*')) return 'PROXY 127.0.0.1:{closed}; SOCKS5 127.0.0.1:{port}';
                return 'DIRECT';
            }}"
        ),
    )
    .unwrap();
    let settings = Settings {
        mode: Mode::Pac,
        pac_url: url::Url::from_file_path(&path).unwrap().to_string(),
        ..Settings::default()
    };
    let active = Active::new(settings, Some(None));
    let (stream, through) =
        connect_with(&active, Service::Imap, "imap.pac.test", 993, QUICK, false).unwrap();
    assert_eq!(greeting(stream), "* OK imap.pac.test:993\r\n");
    assert_eq!(
        through.as_deref(),
        Some(format!("socks5h://127.0.0.1:{port}").as_str())
    );
    assert_eq!(heard.recv().unwrap().target, "imap.pac.test:993");
    // The proxies it named are known as proxies.
    assert!(active.known_hosts.lock().unwrap().contains("127.0.0.1"));
    assert!(matches!(
        active.ways("https", "web.pac.test", 443, false)[..],
        [Way::Direct]
    ));
    crate::sys::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn servers_strangers_name_are_not_reached_through_an_unfiltered_proxy() {
    let (port, _heard) = socks5_proxy(1, false);
    let active = Active::new(manual(Kind::Socks5, port), Some(None));
    let error =
        connect_with(&active, Service::Mtqp, "tracking.mail.test", 1, QUICK, true).unwrap_err();
    assert!(!error.transient());
    assert!(!error.not_found());
}

#[test]
fn https_proxies_are_refused_for_mail_and_failures_are_explained() {
    let active = Active::new(Settings::default(), Some(None));
    let hop = Hop {
        protocol: Protocol::Https,
        host: "p.example".into(),
        port: 443,
        auth: Auth::None,
    };
    assert!(matches!(
        through(
            &active,
            &hop,
            "a.example",
            1,
            Instant::now() + QUICK.total,
            QUICK.each
        ),
        Err(Failure::Unsupported(_))
    ));
    let error = ConnectError {
        host: "a.example".into(),
        port: 1,
        kind: Failure::Unresolved,
    };
    assert!(error.transient() && error.not_found());
    let anyhow = ConnectError {
        host: "a.example".into(),
        port: 1,
        kind: Failure::Unresolved,
    }
    .into_anyhow();
    assert!(
        anyhow
            .downcast_ref::<crate::sync::retry::Unreachable>()
            .is_some()
    );
    let rejected = ConnectError {
        host: "a.example".into(),
        port: 1,
        kind: Failure::Proxy("socks5h://p:1".into(), TunnelError::AuthRejected),
    };
    assert!(!rejected.transient());
    assert!(
        rejected
            .into_anyhow()
            .downcast_ref::<crate::sync::retry::Unreachable>()
            .is_none()
    );
}

#[test]
fn the_test_reports_where_it_went() {
    let (port, _heard) = http_proxy(1);
    let message = test(
        manual(Kind::Http, port),
        PasswordChange::Clear,
        Some(TestTarget {
            service: Service::Imap,
            host: "imap.test.test".into(),
            port: 993,
        }),
    )
    .unwrap();
    assert!(message.contains("imap.test.test:993"), "{message}");
    assert!(message.contains(&format!("127.0.0.1:{port}")), "{message}");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let reached = test(
        manual(Kind::Socks5, listener.local_addr().unwrap().port()),
        PasswordChange::Clear,
        None,
    )
    .unwrap();
    assert!(reached.contains("127.0.0.1"), "{reached}");
    let bad = test(
        Settings {
            host: "".into(),
            ..manual(Kind::Http, 1)
        },
        PasswordChange::Keep,
        None,
    );
    assert!(bad.is_err());
}

/// The settings in effect for a profile and accounts' own settings, with
/// each account's servers, as `refresh` builds them from a store.
fn state_of(profile: Settings, accounts: &[(&str, Settings)], hosts: &[(&str, &[&str])]) -> State {
    let saved = Saved {
        profile,
        accounts: accounts
            .iter()
            .map(|(id, s)| ((*id).to_owned(), s.clone().for_account()))
            .collect(),
        hosts: hosts
            .iter()
            .map(|(id, servers)| {
                (
                    (*id).to_owned(),
                    servers.iter().map(|h| claim_key(h)).collect(),
                )
            })
            .collect(),
    };
    build(&saved, None, None)
}

fn tor(port: u16) -> Settings {
    Settings {
        mode: Mode::Tor,
        tor_host: "127.0.0.1".into(),
        tor_port: port,
        ..Settings::default()
    }
}

fn direct() -> Settings {
    Settings {
        mode: Mode::Direct,
        ..Settings::default()
    }
}

#[test]
fn accounts_own_settings_are_read_one_by_one() {
    let json = serde_json::json!({
        "personal": tor(9050),
        "work": { "mode": "manual", "kind": "socks5", "host": " Proxy.Example ", "port": 1080, "mail": false },
        // Not valid settings: left out, not the others with it.
        "broken": { "mode": "manual", "host": "", "port": 0 },
        "garbled": "not settings",
        // Not an id Picacho makes: never a keychain entry of its own.
        "../../etc": direct(),
        "": direct(),
    })
    .to_string();
    let read = parse_accounts(&json);
    assert_eq!(
        read.keys().map(String::as_str).collect::<Vec<_>>(),
        ["personal", "work"]
    );
    assert_eq!(read["personal"].mode, Mode::Tor);
    let work = &read["work"];
    assert_eq!(work.host, "proxy.example");
    // An account's own settings cover its mail servers too.
    assert!(work.mail);
    assert!(parse_accounts("").is_empty());
    assert!(parse_accounts("[1, 2]").is_empty());
    assert!(parse_accounts(&" ".repeat(MAX_ACCOUNTS_JSON + 1)).is_empty());
    // At most so many accounts are taken.
    let many: BTreeMap<String, Settings> = (0..MAX_ACCOUNT_ROUTES + 10)
        .map(|i| (format!("a{i}"), direct()))
        .collect();
    assert_eq!(
        parse_accounts(&serde_json::to_string(&many).unwrap()).len(),
        MAX_ACCOUNT_ROUTES
    );
    assert!(valid_account_id("0f7c3a52-9d1e-4b5e-8a43-6f1e2d3c4b5a"));
    for bad in ["", "a/b", "a b", "a:b", "é", &"a".repeat(65)] {
        assert!(!valid_account_id(bad), "{bad:?}");
    }
}

#[test]
fn each_account_follows_its_own_settings_or_the_profiles() {
    let state = state_of(
        direct(),
        &[
            ("personal", tor(9050)),
            ("work", manual(Kind::Socks5, 1080)),
        ],
        &[
            ("personal", &["imap.personal.test", "imap.shared.test"]),
            ("work", &["outlook.work.test"]),
            ("other", &["imap.other.test", "IMAP.Shared.Test."]),
        ],
    );
    let mode = |route: &Route, host: Option<&str>| state.active_for(route, host).settings.mode;
    assert_eq!(mode(&Route::account("personal"), None), Mode::Tor);
    assert_eq!(mode(&Route::account("work"), None), Mode::Manual);
    // Without settings of its own: the profile's.
    assert_eq!(mode(&Route::account("other"), None), Mode::Direct);
    assert_eq!(mode(&Route::account(""), None), Mode::Direct);
    // Work said to be no account's follows the accounts whose servers it
    // reaches: only theirs, or the most private where they differ.
    let unscoped = Route::default();
    assert_eq!(mode(&unscoped, Some("imap.personal.test")), Mode::Tor);
    assert_eq!(mode(&unscoped, Some("outlook.work.test")), Mode::Manual);
    assert_eq!(mode(&unscoped, Some("[imap.shared.test]")), Mode::Tor);
    assert_eq!(mode(&unscoped, Some("imap.other.test")), Mode::Direct);
    assert_eq!(mode(&unscoped, Some("example.com")), Mode::Direct);
    assert_eq!(mode(&unscoped, None), Mode::Direct);
    // Names aren't looked up here for an account on Tor, nor for work of
    // no account in particular while one is.
    assert!(!state.local_dns_allowed(&Route::account("personal")));
    assert!(state.local_dns_allowed(&Route::account("work")));
    assert!(state.local_dns_allowed(&Route::account("other")));
    assert!(!state.local_dns_allowed(&unscoped));
    // With no account on Tor, they are.
    let calm = state_of(direct(), &[("work", manual(Kind::Http, 3128))], &[]);
    assert!(calm.local_dns_allowed(&unscoped));
    // Nothing claimed while no account has settings of its own.
    let plain = state_of(tor(9050), &[], &[("other", &["imap.other.test"])]);
    assert!(plain.claims.is_empty());
    assert!(!plain.local_dns_allowed(&Route::account("other")));
}

#[test]
fn accounts_connect_their_own_way_side_by_side() {
    let (socks, heard) = socks5_proxy(1, false);
    // A server this computer runs, for the account that goes straight.
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let server_port = server.local_addr().unwrap().port();
    crate::sys::thread::spawn(move || {
        if let Ok((mut s, _)) = server.accept() {
            s.write_all(b"* OK direct\r\n").unwrap();
        }
    });
    let state = state_of(
        tor(1),
        &[
            ("personal", manual(Kind::Socks5, socks)),
            ("work", direct()),
        ],
        &[],
    );
    let personal = state.active_for(&Route::account("personal"), Some("imap.personal.test"));
    let (stream, through) = connect_with(
        &personal,
        Service::Imap,
        "imap.personal.test",
        993,
        QUICK,
        false,
    )
    .unwrap();
    assert_eq!(greeting(stream), "* OK imap.personal.test:993\r\n");
    assert_eq!(through, Some(format!("socks5h://127.0.0.1:{socks}")));
    assert_eq!(heard.recv().unwrap().target, "imap.personal.test:993");
    // The profile's Tor isn't running; the work account doesn't use it.
    let work = state.active_for(&Route::account("work"), Some("127.0.0.2"));
    assert_eq!(work.ways("imap", "imap.work.test", 993, true).len(), 1);
    assert!(matches!(
        work.ways("imap", "imap.work.test", 993, true)[0],
        Way::Direct
    ));
    let (stream, through) =
        connect_with(&work, Service::Imap, "127.0.0.1", server_port, QUICK, false).unwrap();
    assert_eq!(through, None);
    assert_eq!(greeting(stream), "* OK direct\r\n");
}

#[test]
fn accounts_on_tor_have_circuits_of_their_own() {
    let state = state_of(direct(), &[("one", tor(9050)), ("two", tor(9050))], &[]);
    let credentials = |id: &str| {
        let active = state.active_for(&Route::account(id), None);
        let Way::Proxy(hop) = active.ways("imaps", "imap.same.test", 993, true).remove(0) else {
            panic!("Tor goes through Tor");
        };
        active.credentials(&hop, "imap.same.test").unwrap()
    };
    let (one, two) = (credentials("one"), credentials("two"));
    // The same server, but not the same circuit: an exit can't tie the
    // two accounts together.
    assert_eq!(*one.1, *two.1);
    assert_ne!(one.0, two.0);
}

#[test]
fn unchanged_settings_are_kept_and_pac_files_shared() {
    let pac = |url: &str| Settings {
        mode: Mode::Pac,
        pac_url: url.into(),
        ..Settings::default()
    };
    let missing = "file:///nonexistent/picacho-test.pac";
    let first = state_of(pac(missing), &[("a", pac(missing)), ("b", direct())], &[]);
    // One worker for one file.
    assert!(Arc::ptr_eq(
        first.profile.pac.as_ref().unwrap(),
        first.accounts["a"].pac.as_ref().unwrap()
    ));
    let saved = Saved {
        profile: pac(missing),
        accounts: [
            ("a".to_owned(), pac(missing).for_account()),
            ("b".to_owned(), tor(9050).for_account()),
            ("c".to_owned(), direct().for_account()),
        ]
        .into_iter()
        .collect(),
        hosts: Vec::new(),
    };
    let second = build(&saved, None, Some(&first));
    // What didn't change is what it was (its worker, password, circuits).
    assert!(Arc::ptr_eq(&first.profile, &second.profile));
    assert!(Arc::ptr_eq(&first.accounts["a"], &second.accounts["a"]));
    assert!(!Arc::ptr_eq(&first.accounts["b"], &second.accounts["b"]));
    assert_eq!(second.accounts["c"].settings.mode, Mode::Direct);
    assert_eq!(second.accounts["c"].secret, account_secret("c"));
    // Settings just saved are built anew, their PAC file fetched again,
    // with the password just typed.
    let third = build(
        &saved,
        Some(Fresh {
            target: Target::Account("a".into()),
            password: Some(Some(Zeroizing::new("typed".into()))),
        }),
        Some(&second),
    );
    assert!(!Arc::ptr_eq(&second.accounts["a"], &third.accounts["a"]));
    assert!(!Arc::ptr_eq(
        third.profile.pac.as_ref().unwrap(),
        third.accounts["a"].pac.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(&second.profile, &third.profile));
    assert_eq!(
        third.accounts["a"]
            .password
            .lock()
            .unwrap()
            .clone()
            .flatten()
            .as_deref()
            .map(String::as_str),
        Some("typed")
    );
}

#[test]
fn scopes_set_the_threads_route_until_dropped() {
    assert_eq!(Route::ambient(), Route::default());
    {
        let _outer = scope("outer");
        assert_eq!(Route::ambient(), Route::account("outer"));
        {
            let _inner = scope("inner");
            assert_eq!(Route::ambient(), Route::account("inner"));
            // Other threads keep their own.
            crate::sys::thread::spawn(|| assert_eq!(Route::ambient(), Route::default()))
                .join()
                .unwrap();
        }
        assert_eq!(Route::ambient(), Route::account("outer"));
        let _none = Route::default().enter();
        assert!(!Route::ambient().scoped());
    }
    assert_eq!(Route::ambient(), Route::default());
    assert_ne!(Route::account("a"), Route::account("b"));
    assert!(Route::account("a").is_account("a"));
    assert!(!Route::account("a").is_account("b"));
    assert!(Route::default().is_account(""));
    assert_eq!(format!("{:?}", Route::account("a")), "Route(a)");
}

#[test]
fn kept_clients_are_kept_per_route() {
    static SLOT: KeptClients = KeptClients::new();
    let built = std::sync::atomic::AtomicUsize::new(0);
    let build = || {
        built.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(reqwest::blocking::Client::new())
    };
    let _ = kept_client(&SLOT, build).unwrap();
    let _ = kept_client(&SLOT, build).unwrap();
    assert_eq!(built.load(std::sync::atomic::Ordering::Relaxed), 1);
    {
        let _route = scope("personal");
        let _ = kept_client(&SLOT, build).unwrap();
        let _ = kept_client(&SLOT, build).unwrap();
    }
    assert_eq!(built.load(std::sync::atomic::Ordering::Relaxed), 2);
    // Bounded: the least recently built go first.
    for i in 0..MAX_KEPT_CLIENTS + 4 {
        let _route = scope(&format!("account-{i}"));
        let _ = kept_client(&SLOT, build).unwrap();
    }
    assert!(SLOT.0.lock().unwrap().len() <= MAX_KEPT_CLIENTS);
}

#[test]
fn webviews_follow_the_route_or_arent_shown() {
    let page = url::Url::parse("https://verify.proton.me/?token=t").unwrap();
    let of = |settings: Settings| webview_proxy_of(&Active::new(settings, Some(None)), &page);
    assert_eq!(of(Settings::default()).unwrap(), None);
    assert_eq!(of(direct()).unwrap(), None);
    let socks = of(manual(Kind::Socks5, 1080));
    let tor_page = of(tor(9150));
    let with_password = of(Settings {
        username: "me".into(),
        ..manual(Kind::Http, 3128)
    });
    // A proxy that wants a password can never be given to a webview.
    assert!(with_password.is_err());
    if cfg!(any(target_os = "linux", target_os = "freebsd", windows)) {
        let socks = socks.unwrap().unwrap();
        assert!(socks.socks);
        assert_eq!((socks.host.as_str(), socks.port), ("127.0.0.1", 1080));
        assert_eq!(WebviewProxy::parse(&socks.line()), Some(socks));
        assert_eq!(tor_page.unwrap().unwrap().port, 9150);
        let http = of(manual(Kind::Http, 3128)).unwrap().unwrap();
        assert_eq!(http.line(), "http 127.0.0.1 3128");
    } else {
        // Elsewhere the webview can't take a proxy: not shown around it.
        assert!(socks.is_err());
        assert!(tor_page.is_err());
    }
    for bad in [
        "",
        "socks4 127.0.0.1 1080",
        "http 127.0.0.1",
        "http 127.0.0.1 0",
        "http not\u{7}host 80",
        "socks5 a.example 1080 extra",
    ] {
        assert_eq!(WebviewProxy::parse(bad), None, "{bad:?}");
    }
}

#[test]
fn accounts_settings_are_saved_and_forgotten_with_the_account() {
    let dir = crate::sys::temp_dir().join(format!("proxy-test-{}", uuid::Uuid::new_v4()));
    let store = crate::manage::store::Store::open(&dir).unwrap();
    // No password: nothing goes to the keychain in tests.
    save_account(&store, "work", Some(direct()), PasswordChange::Keep).unwrap();
    // (Neither uses a proxy: the settings in effect are the process's, which
    // tests running alongside share.)
    save_account(
        &store,
        "corp",
        Some(Settings::default()),
        PasswordChange::Keep,
    )
    .unwrap();
    assert_eq!(saved_account(&store, "work").unwrap().mode, Mode::Direct);
    assert!(saved_account(&store, "work").unwrap().mail);
    assert_eq!(saved_accounts(&store).len(), 2);
    // Settings that can't be used aren't saved.
    assert!(
        save_account(
            &store,
            "work",
            Some(manual(Kind::Http, 0)),
            PasswordChange::Keep
        )
        .is_err()
    );
    assert!(save_account(&store, "a/b", Some(direct()), PasswordChange::Keep).is_err());
    assert!(test_account("a b", direct(), PasswordChange::Keep, None).is_err());
    assert_eq!(saved_account(&store, "work").unwrap().mode, Mode::Direct);
    // Back to the profile's.
    save_account(&store, "work", None, PasswordChange::Clear).unwrap();
    assert_eq!(saved_account(&store, "work"), None);
    forget_account(&store, "corp").unwrap();
    forget_account(&store, "never-had-any").unwrap();
    assert!(saved_accounts(&store).is_empty());
    assert_eq!(store.preference(ACCOUNTS_PREFERENCE), None);
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn servers_an_account_uses_are_the_ones_it_claims() {
    let mut a = crate::manage::model::Account::new(crate::manage::model::Provider::Imap);
    a.incoming_host = "IMAP.Example.com.".into();
    a.smtp_host = "smtp.example.com".into();
    a.ews_url = "https://outlook.example.com/EWS/Exchange.asmx".into();
    a.identities.push(crate::manage::model::Identity {
        smtp: Some(crate::manage::model::OutgoingServer {
            host: "smtp.other.example".into(),
            port: 587,
            ..Default::default()
        }),
        ..Default::default()
    });
    let mut local = a.clone();
    local.incoming_host = "127.0.0.1".into();
    assert_eq!(
        servers_of(&a),
        [
            "imap.example.com",
            "outlook.example.com",
            "smtp.example.com",
            "smtp.other.example"
        ]
    );
    // This computer is never claimed: it's always reached directly.
    assert!(!servers_of(&local).contains(&"127.0.0.1".to_owned()));
}

/// An organization's settings are the profile's default until the person
/// saves their own; locked, they replace the profile's and accounts' own.
#[test]
fn an_organizations_settings_default_or_replace_the_persons() {
    let corporate = Managed {
        settings: Settings {
            mode: Mode::Pac,
            pac_url: "https://wpad.corp.example/proxy.pac".into(),
            ..Settings::default()
        },
        locked: false,
    };
    let own = serde_json::to_string(&Settings {
        mode: Mode::Direct,
        ..Settings::default()
    })
    .unwrap();
    let accounts = format!(r#"{{"acct-1": {own}}}"#);
    // Nothing set: the defaults.
    assert_eq!(effective_profile("", None), Settings::default());
    // A default: taken while nothing was saved, not over what was.
    assert_eq!(effective_profile("", Some(&corporate)).mode, Mode::Pac);
    assert_eq!(effective_profile(&own, Some(&corporate)).mode, Mode::Direct);
    assert_eq!(effective_accounts(&accounts, Some(&corporate)).len(), 1);
    // Locked: over what was saved, and accounts follow the profile.
    let locked = Managed {
        locked: true,
        ..corporate
    };
    assert_eq!(effective_profile(&own, Some(&locked)).mode, Mode::Pac);
    assert!(effective_accounts(&accounts, Some(&locked)).is_empty());
}

/// Every web client says it is `Picacho/<version> (<system>)`, built from
/// `http_client` alone, without asking for it.
#[test]
fn web_clients_name_picacho_and_its_version() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = crate::sys::thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(socket);
        let mut agent = String::new();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("user-agent")
            {
                agent = value.trim().to_owned();
            }
        }
        let _ = reader
            .get_mut()
            .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
        agent
    });
    let client = super::http_client_for(super::Route::default())
        .no_proxy()
        .build()
        .unwrap();
    client
        .get(format!("http://127.0.0.1:{port}/"))
        .send()
        .unwrap();
    let expected = format!(
        "Picacho/{} ({})",
        env!("CARGO_PKG_VERSION"),
        crate::sync::OS_NAME
    );
    assert_eq!(server.join().unwrap(), expected);
    assert_eq!(crate::sync::USER_AGENT, expected);
    #[cfg(target_os = "linux")]
    assert_eq!(crate::sync::OS_NAME, "Linux");
    // To hosts strangers chose, the name alone.
    assert_eq!(crate::sync::PUBLIC_USER_AGENT, "Picacho");
}
