use super::*;
use std::io::Write;
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener};

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap()
}

#[test]
fn addresses_are_told_apart_by_where_they_are() {
    assert_eq!(place(ip("127.0.0.1")), Some(Place::Loopback));
    assert_eq!(place(ip("::1")), Some(Place::Loopback));
    assert_eq!(place(ip("::ffff:127.0.0.1")), Some(Place::Loopback));
    for private in [
        "10.0.0.5",
        "172.16.3.4",
        "192.168.1.20",
        "169.254.1.1",
        "100.101.102.103",
        "fd7a:115c:a1e0::1",
        "fe80::1",
        "::ffff:192.168.0.2",
    ] {
        assert_eq!(place(ip(private)), Some(Place::Private), "{private}");
    }
    for public in [
        "8.8.8.8",
        "100.128.0.1",
        "172.32.0.1",
        "2606:4700::1111",
        "0.0.0.0",
        "::",
        "224.0.0.1",
        "::ffff:1.1.1.1",
    ] {
        assert_eq!(place(ip(public)), None, "{public}");
    }
}

#[test]
fn reach_decides_what_each_place_may_be_sent() {
    assert!(!reaches(Reach::Off, Place::Loopback));
    assert!(reaches(Reach::Loopback, Place::Loopback));
    assert!(!reaches(Reach::Loopback, Place::Private));
    assert!(reaches(Reach::Network, Place::Private));
}

#[test]
fn base_addresses_are_read_strictly() {
    assert_eq!(
        base_url("http://127.0.0.1:11434").unwrap().as_str(),
        "http://127.0.0.1:11434/v1/"
    );
    assert_eq!(
        base_url(" http://localhost:8080/v1 ").unwrap().as_str(),
        "http://localhost:8080/v1/"
    );
    assert_eq!(
        base_url("https://gpu.tail1234.ts.net/api/v1/")
            .unwrap()
            .as_str(),
        "https://gpu.tail1234.ts.net/api/v1/"
    );
    for bad in [
        "",
        "ftp://127.0.0.1/",
        "http://user:pw@127.0.0.1/",
        "http://127.0.0.1/v1?x=1",
        "http://127.0.0.1/v1#a",
        "127.0.0.1:11434",
        "file:///etc/passwd",
        "http://127.0.0.1/\nv1",
    ] {
        assert_eq!(base_url(bad), Err(Refused::BadAddress), "{bad:?}");
    }
}

fn found(addrs: &[&str]) -> impl FnOnce(&str, u16) -> std::io::Result<Vec<SocketAddr>> {
    let addrs: Vec<SocketAddr> = addrs.iter().map(|a| SocketAddr::new(ip(a), 443)).collect();
    move |_, _| Ok(addrs)
}

#[test]
fn a_server_is_asked_only_within_reach() {
    let local = base_url("http://127.0.0.1:11434").unwrap();
    let lan = base_url("http://192.168.1.9:1234").unwrap();
    let public = base_url("http://8.8.8.8").unwrap();
    let never = |_: &str, _: u16| -> std::io::Result<Vec<SocketAddr>> { panic!("no lookup") };
    assert!(resolve_with(&local, Reach::Loopback, never).is_ok());
    assert_eq!(resolve_with(&local, Reach::Off, never), Err(Refused::Off));
    assert_eq!(
        resolve_with(&lan, Reach::Loopback, never),
        Err(Refused::NotThisComputer)
    );
    assert!(resolve_with(&lan, Reach::Network, never).is_ok());
    assert_eq!(
        resolve_with(&public, Reach::Network, never),
        Err(Refused::Internet)
    );
    let named = base_url("https://gpu.example.test").unwrap();
    assert!(resolve_with(&named, Reach::Network, found(&["100.64.0.7"])).is_ok());
    // One public address among private ones: refused, whatever the order.
    assert_eq!(
        resolve_with(
            &named,
            Reach::Network,
            found(&["10.0.0.2", "93.184.216.34"])
        ),
        Err(Refused::Internet)
    );
    assert_eq!(
        resolve_with(&named, Reach::Network, found(&[])),
        Err(Refused::Unresolved)
    );
    assert_eq!(
        resolve_with(&named, Reach::Network, |_, _| Err(std::io::Error::other(
            "no"
        ))),
        Err(Refused::Unresolved)
    );
}

#[test]
fn model_lists_are_read_from_either_shape() {
    let openai = br#"{"object":"list","data":[{"id":"qwen3:14b"},{"id":"llama3.3:70b"},{"id":"qwen3:14b"}]}"#;
    assert_eq!(model_names(openai), vec!["qwen3:14b", "llama3.3:70b"]);
    let ollama = br#"{"models":[{"name":"gemma3:27b\u0007"}]}"#;
    assert_eq!(model_names(ollama), vec!["gemma3:27b"]);
    assert!(model_names(b"not json").is_empty());
}

#[test]
fn streamed_events_add_their_text_until_done() {
    assert_eq!(
        streamed(r#"data: {"choices":[{"delta":{"content":"Hi"}}]}"#).as_deref(),
        Some("Hi")
    );
    assert_eq!(streamed(": keep-alive").as_deref(), Some(""));
    assert_eq!(streamed("data: [DONE]"), None);
    let (tx, _rx) = mpsc::channel();
    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"The renewal \"}}]}\n\n\
                data: {\"choices\":[{\"delta\":{\"content\":\"is in May [S1].\"}}]}\n\n\
                data: [DONE]\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"after\"}}]}\n";
    assert_eq!(
        read_answer(body.as_bytes(), true, &tx).unwrap(),
        "The renewal is in May [S1]."
    );
    let whole = r#"{"choices":[{"message":{"role":"assistant","content":"Whole."}}]}"#;
    assert_eq!(read_answer(whole.as_bytes(), false, &tx).unwrap(), "Whole.");
}

#[test]
fn the_request_sends_instructions_as_the_systems_message() {
    let chat = Chat {
        system: "rules",
        user: "question",
        max_tokens: 100,
        temperature: 0.2,
    };
    let body = request_body("m", &chat);
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["messages"][0]["content"], "rules");
    assert_eq!(body["messages"][1]["content"], "question");
    assert_eq!(body["stream"], true);
    assert_eq!(body["max_tokens"], 100 + THINKING_TOKENS);
}

/// A server on loopback answering one request with `response`; what it
/// was sent comes back through the handle.
fn serve_once(response: &'static str) -> (u16, crate::sys::thread::JoinHandle<String>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = crate::sys::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut seen = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            seen.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&seen);
            if let Some(head_end) = text.find("\r\n\r\n") {
                let length = text[..head_end]
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0);
                if seen.len() >= head_end + 4 + length {
                    break;
                }
            }
        }
        stream.write_all(response.as_bytes()).unwrap();
        String::from_utf8_lossy(&seen).into_owned()
    });
    (port, handle)
}

#[test]
fn a_server_on_this_computer_answers_a_chat() {
    let (port, server) = serve_once(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n\
         data: {\"choices\":[{\"delta\":{\"content\":\"In May \"}}]}\n\n\
         data: {\"choices\":[{\"delta\":{\"content\":\"[S2].\"}}]}\n\n\
         data: [DONE]\n\n",
    );
    let endpoint = Endpoint {
        base: base_url(&format!("http://127.0.0.1:{port}")).unwrap(),
        model: "qwen3:14b".into(),
        key: Some("secret-key".into()),
    };
    let chat_request = Chat {
        system: "rules",
        user: "When?",
        max_tokens: 64,
        temperature: 0.1,
    };
    let answer = chat(
        &endpoint,
        Reach::Loopback,
        &chat_request,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(answer, "In May [S2].");
    let seen = server.join().unwrap();
    assert!(seen.starts_with("POST /v1/chat/completions "), "{seen}");
    assert!(
        seen.contains("authorization: Bearer secret-key")
            || seen.contains("Authorization: Bearer secret-key")
    );
    assert!(seen.contains("\"model\":\"qwen3:14b\""));
}

#[test]
fn a_redirect_is_not_followed() {
    let (port, server) = serve_once(
        "HTTP/1.1 302 Found\r\nLocation: http://8.8.8.8/v1/chat/completions\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    );
    let endpoint = Endpoint {
        base: base_url(&format!("http://127.0.0.1:{port}")).unwrap(),
        model: "m".into(),
        key: None,
    };
    let chat_request = Chat {
        system: "s",
        user: "u",
        max_tokens: 8,
        temperature: 0.,
    };
    let e = chat(
        &endpoint,
        Reach::Loopback,
        &chat_request,
        &AtomicBool::new(false),
    )
    .unwrap_err();
    assert!(format!("{e:#}").contains("302"), "{e:#}");
    server.join().unwrap();
}

#[test]
fn asking_stops_when_cancelled() {
    // A server that never answers.
    let listener = TcpListener::bind((Ipv6Addr::LOCALHOST, 0))
        .or_else(|_| TcpListener::bind((Ipv4Addr::LOCALHOST, 0)))
        .unwrap();
    let addr = listener.local_addr().unwrap();
    let base = match addr.ip() {
        IpAddr::V6(_) => format!("http://[::1]:{}", addr.port()),
        IpAddr::V4(_) => format!("http://127.0.0.1:{}", addr.port()),
    };
    let endpoint = Endpoint {
        base: base_url(&base).unwrap(),
        model: "m".into(),
        key: None,
    };
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let raise = cancel.clone();
    crate::sys::thread::spawn(move || {
        crate::sys::thread::sleep(Duration::from_millis(200));
        raise.store(true, Ordering::Relaxed);
    });
    let chat_request = Chat {
        system: "s",
        user: "u",
        max_tokens: 8,
        temperature: 0.,
    };
    let started = web_time::Instant::now();
    let e = chat(&endpoint, Reach::Loopback, &chat_request, &cancel).unwrap_err();
    assert!(e.is::<Cancelled>(), "{e:#}");
    assert!(started.elapsed() < Duration::from_secs(5));
    drop(listener);
}
