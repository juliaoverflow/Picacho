//! Encrypted ClientHello, against OpenSSL's own server (`openssl s_server`,
//! 4.0 or later; the tests pass without checking anything where it or the
//! library has no ECH). Its connections go through `Front`, which keeps what
//! clients send, so a test can say the real name was never among it.
use super::super::tests::{Made, active, make};
use super::super::{Active, Settings, Tls, connector_for, http, probe};
use super::*;
use crate::sync::dns::svcb::testing::publish;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener};
use std::path::PathBuf;
use std::prelude::v1::test;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

const PUBLIC: &str = "public.example.test";

/// The authority, the servers' certificates, and a folder for the files
/// OpenSSL's commands take.
struct Pki {
    dir: PathBuf,
    root: Made,
}

impl Drop for Pki {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

impl Pki {
    /// `None` where ECH can't be tested here.
    fn new() -> Option<Self> {
        let has = Command::new("openssl")
            .args(["ech", "-help"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !has || !native_tls::ech_supported() {
            eprintln!("skipped: no Encrypted ClientHello in this OpenSSL");
            return None;
        }
        let dir = crate::sys::temp_dir().join(format!("picacho-ech-{:x}", rand::random::<u64>()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let root = make("Corp Root", &[], true, None, -1, 365);
        let pki = Self { dir, root };
        pki.leaf("public", PUBLIC);
        Some(pki)
    }
    fn write(&self, file: &str, made: &Made) {
        let key = made.key.private_key_to_pem_pkcs8().unwrap();
        crate::sys::fs::write(self.dir.join(file), [made.pem(), key].concat()).unwrap();
    }
    fn leaf(&self, file: &str, name: &str) {
        self.write(file, &make(name, &[name], false, Some(&self.root), -1, 30));
    }
    /// A new ECH key for `PUBLIC` in `file`, and its ECHConfigList.
    fn ech_key(&self, file: &str) -> Vec<u8> {
        use base64::Engine as _;
        let made = Command::new("openssl")
            .args(["ech", "-public_name", PUBLIC, "-out", file])
            .current_dir(&self.dir)
            .output()
            .unwrap();
        assert!(made.status.success());
        let pem = crate::sys::fs::read_to_string(self.dir.join(file)).unwrap();
        let config = pem.split("-----BEGIN ECHCONFIG-----").nth(1).unwrap();
        let text = config.split("-----END").next().unwrap().replace('\n', "");
        base64::engine::general_purpose::STANDARD
            .decode(text)
            .unwrap()
    }
    fn trusted(&self) -> Settings {
        let mut settings = Settings::default();
        settings
            .add_authorities(&self.root.pem(), true, false)
            .unwrap();
        settings
    }
    /// `openssl s_server` with `file`'s certificate, and `name`'s own (in
    /// `secret`) for those who ask for it.
    fn server(&self, file: &str, name: &str, more: &[&str]) -> Backend {
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let mut child = Command::new("openssl")
            .args(["s_server", "-accept", &format!("127.0.0.1:{port}"), "-www"])
            .args(["-cert", file, "-key", file])
            .args(["-cert2", "secret", "-key2", "secret", "-servername", name])
            .args(more)
            .current_dir(&self.dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut out = child.stdout.take().unwrap();
        let (mut seen, mut byte) = (Vec::new(), [0]);
        while !seen.ends_with(b"ACCEPT") {
            assert_eq!(out.read(&mut byte).unwrap(), 1, "s_server ended");
            seen.push(byte[0]);
        }
        crate::sys::thread::spawn(move || std::io::copy(&mut out, &mut std::io::sink()));
        Backend { child, port }
    }
}

struct Backend {
    child: Child,
    port: u16,
}

impl Drop for Backend {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What clients connect to: each connection is handed to the next of `to`
/// (the last one from then on; 0 hangs up after the first bytes).
struct Front {
    port: u16,
    sent: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Front {
    fn at(ip: Ipv4Addr, port: u16, to: Vec<u16>) -> Self {
        let listener = TcpListener::bind((ip, port)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let sent: Arc<Mutex<Vec<Vec<u8>>>> = Arc::default();
        let kept = sent.clone();
        crate::sys::thread::spawn(move || {
            for client in listener.incoming() {
                let Ok(mut client) = client else { return };
                let n = {
                    let mut kept = kept.lock().unwrap();
                    kept.push(Vec::new());
                    kept.len() - 1
                };
                let to = to[n.min(to.len() - 1)];
                let kept = kept.clone();
                crate::sys::thread::spawn(move || {
                    let mut buf = [0; 16 * 1024];
                    if to == 0 {
                        let n_read = client.read(&mut buf).unwrap_or(0);
                        kept.lock().unwrap()[n].extend_from_slice(&buf[..n_read]);
                        return;
                    }
                    let mut server = TcpStream::connect(("127.0.0.1", to)).unwrap();
                    let (mut back, mut answers) =
                        (client.try_clone().unwrap(), server.try_clone().unwrap());
                    crate::sys::thread::spawn(move || {
                        let _ = std::io::copy(&mut answers, &mut back);
                        let _ = back.shutdown(Shutdown::Both);
                    });
                    while let Ok(read @ 1..) = client.read(&mut buf) {
                        kept.lock().unwrap()[n].extend_from_slice(&buf[..read]);
                        if server.write_all(&buf[..read]).is_err() {
                            break;
                        }
                    }
                    let _ = server.shutdown(Shutdown::Both);
                });
            }
        });
        Self { port, sent }
    }
    fn new(to: &[&Backend]) -> Self {
        Self::at(Ipv4Addr::LOCALHOST, 0, to.iter().map(|b| b.port).collect())
    }
    /// For each connection so far, whether it showed `name`.
    fn showed(&self, name: &str) -> Vec<bool> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .map(|sent| sent.windows(name.len()).any(|w| w == name.as_bytes()))
            .collect()
    }
}

const HERE: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

fn get(settings: &Arc<Active>, name: &str, port: u16) -> Result<u16, String> {
    let tls = connector_for(settings, true).unwrap();
    http::client_with(tls, settings.clone())
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap()
        .get(format!("https://{name}:{port}/"))
        .send()
        .map(|r| r.status().as_u16())
        .map_err(|e| http::chain_text_for_tests(&e))
}

#[test]
fn a_published_configuration_hides_the_name() {
    let Some(pki) = Pki::new() else { return };
    let name = "taken.example.test";
    pki.leaf("secret", name);
    let configs = pki.ech_key("ech");
    let server = pki.server("public", name, &["-ech_key", "ech"]);
    let front = Front::new(&[&server]);
    publish(name, front.port, &[(HERE, Some(configs))]);
    assert_eq!(get(&active(pki.trusted()), name, front.port), Ok(200));
    assert_eq!(front.showed(name), [false]);
    assert_eq!(front.showed(PUBLIC), [true]);
}

/// §6.2.1: without a configuration, a dummy extension.
#[test]
fn without_a_configuration_the_connection_only_looks_alike() {
    let Some(pki) = Pki::new() else { return };
    let name = "plain.example.test";
    pki.leaf("secret", name);
    let server = pki.server("public", name, &[]);
    let front = Front::new(&[&server]);
    publish(name, front.port, &[(HERE, None)]);
    assert_eq!(get(&active(pki.trusted()), name, front.port), Ok(200));
    assert_eq!(front.showed(name), [true]);
    let sent = front.sent.lock().unwrap();
    assert!(sent[0].windows(2).any(|w| w == [0xfe, 0x0d]));
}

#[test]
fn a_stale_configuration_is_replaced_by_the_servers() {
    let Some(pki) = Pki::new() else { return };
    let name = "stale.example.test";
    pki.leaf("secret", name);
    let old = pki.ech_key("old");
    pki.ech_key("new");
    let server = pki.server("public", name, &["-ech_key", "new"]);
    let front = Front::new(&[&server]);
    publish(name, front.port, &[(HERE, Some(old))]);
    assert_eq!(get(&active(pki.trusted()), name, front.port), Ok(200));
    assert_eq!(front.showed(name), [false, false]);
}

/// §6.1.6: once only, and what the second refusal says isn't acted on,
/// whether it brings configurations or says ECH is off.
#[test]
fn new_configurations_refused_too_are_an_error() {
    let Some(pki) = Pki::new() else { return };
    let name = "inconsistent.example.test";
    pki.leaf("secret", name);
    let old = pki.ech_key("old");
    pki.ech_key("a");
    pki.ech_key("b");
    let first = pki.server("public", name, &["-ech_key", "a"]);
    for more in [&["-ech_key", "b"][..], &[]] {
        let second = pki.server("public", name, more);
        let front = Front::new(&[&first, &second]);
        publish(name, front.port, &[(HERE, Some(old.clone()))]);
        let error = get(&active(pki.trusted()), name, front.port).unwrap_err();
        assert!(
            error.contains(t!("trust-encrypted-hello-refused", host = name).as_str()),
            "{error}"
        );
        assert_eq!(front.showed(name), [false, false]);
    }
}

/// §6.1.6: a server that is the public name's and has no configuration has
/// turned ECH off; for that connection only.
#[test]
fn ech_turned_off_by_the_public_name_is_gone_without_once() {
    let Some(pki) = Pki::new() else { return };
    let name = "off.example.test";
    pki.leaf("secret", name);
    let configs = pki.ech_key("ech");
    let server = pki.server("public", name, &[]);
    let front = Front::new(&[&server]);
    publish(name, front.port, &[(HERE, Some(configs))]);
    let settings = active(pki.trusted());
    for _ in 0..2 {
        assert_eq!(get(&settings, name, front.port), Ok(200));
    }
    assert_eq!(front.showed(name), [false, true, false, true]);
}

/// §6.1.6: only no configurations, or none of a version we know, say ECH is
/// off. A list that can't be read doesn't, and the name isn't shown.
#[test]
fn unreadable_new_configurations_never_show_the_name() {
    let unknown = [0, 5, 0xfe, 0x0c, 0, 1, 0];
    assert_eq!(Said::of(None), Some(Said::Off));
    assert_eq!(Said::of(Some(&unknown)), Some(Said::Off));
    let trailing = [&unknown[..], &[0]].concat();
    for bad in [&[][..], &[0], &[0, 0], &unknown[..6], &trailing] {
        assert_eq!(Said::of(Some(bad)), None, "{bad:02x?}");
    }

    let after = |list: Option<&[u8]>| {
        let attempt = Attempt::new("a.example", vec![], EncryptedHello::Configs(vec![]));
        attempt.began.store(true, Ordering::Release);
        let mut plan = Plan::new("a.example", vec![]);
        plan.failed(&attempt, Said::of(list));
        plan.steps.len()
    };
    assert_eq!(after(None), 1);
    assert_eq!(after(Some(&trailing)), 0);
}

#[test]
fn an_unverified_refusal_never_shows_the_name() {
    let Some(pki) = Pki::new() else { return };
    let name = "forged.example.test";
    pki.leaf("secret", name);
    let old = pki.ech_key("old");
    pki.ech_key("new");
    let own = make(PUBLIC, &[PUBLIC], false, None, -1, 30);
    pki.write("selfsigned", &own);
    pki.leaf("elsewhere", "elsewhere.example.test");
    for file in ["selfsigned", "elsewhere"] {
        for more in [&["-ech_key", "new"][..], &[]] {
            let server = pki.server(file, name, more);
            let front = Front::new(&[&server]);
            publish(name, front.port, &[(HERE, Some(old.clone()))]);
            assert!(get(&active(pki.trusted()), name, front.port).is_err());
            assert_eq!(front.showed(name), [false]);

            // An exception for that very certificate, at the public name and
            // at this server, vouches for nothing: every connection hides
            // the name still.
            let mut settings = pki.trusted();
            settings
                .add_exception(PUBLIC, front.port, &own.der())
                .unwrap();
            assert!(get(&active(settings.clone()), name, front.port).is_err());
            settings
                .add_exception(name, front.port, &own.der())
                .unwrap();
            assert!(get(&active(settings), name, front.port).is_err());
            let showed = front.showed(name);
            assert!(showed.len() > 2 && !showed.contains(&true), "{showed:?}");
        }
    }
}

/// A server that hangs up, or speaks only TLS 1.2, is an error; an endpoint
/// without ECH beside it isn't tried.
#[test]
fn a_broken_handshake_never_falls_back() {
    let Some(pki) = Pki::new() else { return };
    let name = "broken.example.test";
    pki.leaf("secret", name);
    let configs = pki.ech_key("ech");
    let plain = pki.server("public", name, &[]);
    let old = pki.server("public", name, &["-tls1_2"]);
    for to in [0, old.port] {
        let hidden = Front::at(Ipv4Addr::new(127, 0, 0, 2), 0, vec![to]);
        let shown = Front::at(Ipv4Addr::LOCALHOST, hidden.port, vec![plain.port]);
        let there = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2));
        publish(
            name,
            hidden.port,
            &[(there, Some(configs.clone())), (HERE, None)],
        );
        assert!(get(&active(pki.trusted()), name, hidden.port).is_err());
        assert_eq!(hidden.showed(name), [false]);
        assert!(shown.showed(name).is_empty());
    }
}

/// RFC 9848 §5.1: where every endpoint has a configuration, the name's own
/// addresses aren't fallen back to; where one has none, they are, as long as
/// nothing answered.
#[test]
fn unreachable_endpoints_fall_back_only_where_the_records_allow() {
    let Some(pki) = Pki::new() else { return };
    let name = "unreachable.example.test";
    pki.leaf("secret", name);
    let configs = pki.ech_key("ech");
    let server = pki.server("public", name, &["-ech_key", "ech"]);
    let front = Front::new(&[&server]);
    let nobody = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2));
    publish(name, front.port, &[(nobody, Some(configs.clone()))]);
    assert!(get(&active(pki.trusted()), name, front.port).is_err());
    assert!(front.showed(name).is_empty());
    // The next endpoint with a configuration is.
    publish(
        name,
        front.port,
        &[
            (nobody, Some(configs.clone())),
            (HERE, Some(configs.clone())),
        ],
    );
    assert_eq!(get(&active(pki.trusted()), name, front.port), Ok(200));
    assert_eq!(front.showed(name), [false]);
    publish(name, front.port, &[(nobody, Some(configs)), (HERE, None)]);
    assert_eq!(get(&active(pki.trusted()), name, front.port), Ok(200));
    assert_eq!(front.showed(name), [false, true]);
}

/// With exceptions in Settings, the connector verifies nothing and a second
/// handshake does (`http::Verifier`): it hides the name as well.
#[test]
fn exceptions_keep_working_and_hide_the_name() {
    let Some(pki) = Pki::new() else { return };
    let name = "excepted.example.test";
    pki.leaf("secret", name);
    let old = pki.ech_key("old");
    let new = pki.ech_key("new");
    // `s_server` takes one connection at a time, and the first waits for the
    // second handshake.
    let serve = || pki.server("public", name, &["-ech_key", "new"]);
    let (server, verifying) = (serve(), serve());
    let elsewhere = make("x", &["x.example.test"], false, None, -1, 30);
    let mut settings = pki.trusted();
    settings
        .add_exception("x.example.test", 443, &elsewhere.der())
        .unwrap();

    let front = Front::new(&[&server, &verifying]);
    publish(name, front.port, &[(HERE, Some(new.clone()))]);
    assert_eq!(get(&active(settings.clone()), name, front.port), Ok(200));
    assert_eq!(front.showed(name), [false, false]);
    // Refused, refused again where it counts, taken, and verified.
    let front = Front::new(&[&server, &server, &server, &verifying]);
    publish(name, front.port, &[(HERE, Some(old))]);
    assert_eq!(get(&active(settings.clone()), name, front.port), Ok(200));
    assert_eq!(front.showed(name), [false; 4]);

    // The server's own certificate excepted: exactly that one is taken.
    let own = make(name, &[name], false, None, -1, 30);
    pki.write("secret", &own);
    let (server, verifying) = (serve(), serve());
    let front = Front::new(&[&server, &verifying, &server]);
    publish(name, front.port, &[(HERE, Some(new))]);
    assert!(get(&active(settings.clone()), name, front.port).is_err());
    settings
        .add_exception(name, front.port, &own.der())
        .unwrap();
    assert_eq!(get(&active(settings), name, front.port), Ok(200));
    assert!(!front.showed(name).contains(&true));
}

/// A WebSocket's own connection, and Settings' look at a certificate.
#[test]
fn connections_without_reqwest_hide_the_name_too() {
    let Some(pki) = Pki::new() else { return };
    let name = "direct.example.test";
    pki.leaf("secret", name);
    let old = pki.ech_key("old");
    pki.ech_key("new");
    let server = pki.server("public", name, &["-ech_key", "new"]);
    let front = Front::new(&[&server]);
    publish(name, front.port, &[(HERE, Some(old.clone()))]);
    let settings = active(pki.trusted());
    let tls = connector_for(&settings, false).unwrap();
    let stream = Tls::new(tls.clone())
        .connect_hidden(name, front.port)
        .unwrap()
        .unwrap();
    assert!(stream.ech_accepted());
    drop(stream);
    let seen = probe::probe_with(&settings, &tls, name, front.port, probe::Upgrade::None).unwrap();
    assert_eq!(seen.leaf().1.dns_names, [name]);
    assert_eq!(seen.acceptance, Ok(probe::Acceptance::Verified));
    assert_eq!(seen.version.as_deref(), Some("TLS 1.3"));
    assert!(!front.showed(name).contains(&true));

    publish(name, front.port, &[(HERE, None)]);
    assert!(Tls::new(tls).connect_hidden(name, front.port).is_none());
}

/// A client certificate goes to the server that took the ClientHello, and
/// not to one that refused it.
#[test]
fn a_refusing_server_never_gets_the_client_certificate() {
    let Some(pki) = Pki::new() else { return };
    let name = "client.example.test";
    pki.leaf("secret", name);
    let old = pki.ech_key("old");
    pki.ech_key("new");
    let log = |file: &str| {
        crate::sys::fs::read_to_string(pki.dir.join(file))
            .unwrap_or_default()
            .lines()
            .filter(|l| l.starts_with("<<<") && l.ends_with("Certificate"))
            .count()
    };
    let asks = ["-verify", "1", "-ech_key", "new", "-msg", "-msgfile"];
    let refuses = pki.server("public", name, &[&asks[..], &["refused"]].concat());
    let takes = pki.server("public", name, &[&asks[..], &["taken"]].concat());
    let front = Front::new(&[&refuses, &takes]);
    publish(name, front.port, &[(HERE, Some(old))]);
    let me = make("me", &[], false, Some(&pki.root), -1, 30);
    let identity =
        native_tls::Identity::from_pkcs8(&me.pem(), &me.key.private_key_to_pem_pkcs8().unwrap())
            .unwrap();
    let root = native_tls::Certificate::from_der(&pki.root.der()).unwrap();
    let client = super::super::ClientCert::trusting(identity, vec![root]);
    let settings = active(pki.trusted());
    let tls = Tls::new(connector_for(&settings, true).unwrap()).with_client(Some(Arc::new(client)));
    let answer = http::client_with(tls, settings)
        .build()
        .unwrap()
        .get(format!("https://{name}:{}/", front.port))
        .send()
        .unwrap();
    assert_eq!(answer.status(), 200);
    drop((refuses, takes));
    assert_eq!((log("refused"), log("taken")), (0, 1));
    assert_eq!(front.showed(name), [false, false]);
}

/// RFC 9849 §6.1: configurations none of which can be used are as none, but
/// the records still rule the name's own addresses out.
#[test]
fn unusable_configurations_only_look_alike() {
    let Some(pki) = Pki::new() else { return };
    let name = "unusable.example.test";
    pki.leaf("secret", name);
    let server = pki.server("public", name, &[]);
    let front = Front::new(&[&server]);
    let unknown = vec![0, 5, 0xfe, 0x0c, 0, 1, 0];
    publish(name, front.port, &[(HERE, Some(unknown.clone()))]);
    assert_eq!(get(&active(pki.trusted()), name, front.port), Ok(200));
    assert_eq!(front.showed(name), [true]);
    let nobody = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2));
    publish(name, front.port, &[(nobody, Some(unknown))]);
    assert!(get(&active(pki.trusted()), name, front.port).is_err());
    assert_eq!(front.showed(name).len(), 1);
}

/// RFC 9460 §3.2: through a proxy, which is told the name, the records are
/// left alone, and the connection is as it was.
#[test]
fn a_proxys_connections_arent_planned() {
    let Some(pki) = Pki::new() else { return };
    let name = "proxied.example.test";
    pki.leaf("secret", name);
    let configs = pki.ech_key("ech");
    let server = pki.server("public", name, &[]);
    let proxied = TcpListener::bind("127.0.0.1:0").unwrap();
    let settings = proxy::Settings {
        mode: proxy::Mode::Manual,
        host: "127.0.0.1".into(),
        port: proxied.local_addr().unwrap().port(),
        ..proxy::Settings::default()
    };
    let to = server.port;
    let asked = crate::sys::thread::spawn(move || {
        let (mut client, _) = proxied.accept().unwrap();
        let (mut asked, mut byte) = (Vec::new(), [0]);
        while !asked.ends_with(b"\r\n\r\n") {
            client.read_exact(&mut byte).unwrap();
            asked.push(byte[0]);
        }
        client.write_all(b"HTTP/1.1 200 OK\r\n\r\n").unwrap();
        let mut server = TcpStream::connect(("127.0.0.1", to)).unwrap();
        let (mut back, mut answers) = (client.try_clone().unwrap(), server.try_clone().unwrap());
        crate::sys::thread::spawn(move || {
            let _ = std::io::copy(&mut answers, &mut back);
            let _ = back.shutdown(Shutdown::Both);
        });
        let _ = std::io::copy(&mut client, &mut server);
        String::from_utf8(asked).unwrap()
    });
    // Nothing listens where the records lead.
    publish(name, 443, &[(HERE, Some(configs))]);
    let trust = active(pki.trusted());
    let route = proxy::Route::with_settings(settings);
    assert!(!plans(&route, name, 443));
    let tls = Tls::new(connector_for(&trust, true).unwrap()).with_route(route);
    let answer = http::client_with(tls, trust)
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap()
        .get(format!("https://{name}/"))
        .send()
        .unwrap();
    assert_eq!(answer.status(), 200);
    drop(answer);
    drop(server);
    assert!(
        asked
            .join()
            .unwrap()
            .starts_with(&format!("CONNECT {name}:443 "))
    );
}

#[test]
fn only_names_are_planned() {
    let route = proxy::Route::default();
    assert!(!plans(&route, "192.0.2.1", 443));
    assert!(!plans(&route, "[2001:db8::1]", 443));
    assert_eq!(
        plans(&route, "a.example.test", 443),
        native_tls::ech_supported()
    );
    assert_eq!(hello("a.example.test"), EncryptedHello::Off);
    assert_eq!(planned("a.example.test"), None);
}

/// Cloudflare's own test page, over the real network and its real records.
#[test]
#[ignore = "asks a public server"]
fn a_public_server_takes_it() {
    let answer = crate::sync::proxy::http_client()
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap()
        .get("https://crypto.cloudflare.com/cdn-cgi/trace")
        .send()
        .unwrap()
        .text()
        .unwrap();
    assert!(answer.contains("sni=encrypted"), "{answer}");
}
