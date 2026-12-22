//! Acting as another identity (`Exchange::acting_as`): which mechanisms
//! can, and what they send.
use super::*;

fn credentials(user: &str, secret: &str) -> Credentials {
    Credentials {
        user: user.into(),
        secret: secret.into(),
        host: "mail.example.com".into(),
        port: 993,
        binding: Binding::default(),
        service: "imap",
    }
}

/// Mechanisms with nowhere to put an authorization identity would sign
/// in to the user's own mailbox: never chosen when acting as another.
#[test]
fn only_mechanisms_that_carry_an_authzid_act_as_one() {
    for m in [
        Mechanism::Login,
        Mechanism::CramMd5,
        Mechanism::XOAuth2,
        Mechanism::Ntlm,
        Mechanism::Anonymous,
    ] {
        assert!(!m.carries_authzid(), "{}", m.name());
    }
    for m in [
        Mechanism::ScramSha256,
        Mechanism::ScramSha256Plus,
        Mechanism::Plain,
        Mechanism::External,
        Mechanism::OAuthBearer,
        Mechanism::Gssapi,
        Mechanism::Gs2Krb5Plus,
    ] {
        assert!(m.carries_authzid(), "{}", m.name());
    }
    assert_eq!(
        Mechanism::acting_order(&PASSWORD_ORDER, false),
        PASSWORD_ORDER
    );
    let acting = Mechanism::acting_order(&PASSWORD_ORDER, true);
    assert!(acting.contains(&Mechanism::Plain));
    assert!(!acting.contains(&Mechanism::Login) && !acting.contains(&Mechanism::CramMd5));
    assert_eq!(
        Mechanism::choose(&acting, ["LOGIN", "CRAM-MD5"]),
        None,
        "nothing that can act as another"
    );
    assert_eq!(
        Mechanism::acting_order(&TOKEN_ORDER, true),
        [Mechanism::OAuthBearer]
    );
    assert_eq!(
        Mechanism::acting_order(&KERBEROS_ORDER, true),
        KERBEROS_ORDER
    );
}

/// RFC 7628 §3.1: OAUTHBEARER's GS2 header names the identity acted as
/// (escaped), else the user's own.
#[test]
fn oauthbearer_names_the_identity_acted_as() -> Result<()> {
    let mut x = Exchange::new(Mechanism::OAuthBearer, credentials("ana", "token"));
    let first = String::from_utf8(x.initial()?.unwrap())?;
    assert!(first.starts_with("n,a=ana,\x01host="), "{first:?}");
    let mut x =
        Exchange::new(Mechanism::OAuthBearer, credentials("ana", "token")).acting_as(" team,desk ");
    let first = String::from_utf8(x.initial()?.unwrap())?;
    assert!(first.starts_with("n,a=team=2Cdesk,\x01host="), "{first:?}");
    assert!(first.ends_with("auth=Bearer token\x01\x01"), "{first:?}");
    Ok(())
}

/// A control character can't reach a message: PLAIN would read a NUL as
/// the end of its first field.
#[test]
fn an_authzid_with_control_characters_is_refused() {
    for bad in ["shared\0ana", "shared\r\nA1 LOGOUT", "a\tb"] {
        let mut x = Exchange::new(Mechanism::Plain, credentials("ana", "secret")).acting_as(bad);
        assert!(x.initial().is_err(), "{bad:?}");
        assert!(x.finish(None).is_err(), "never accepted");
    }
}

/// RFC 9266 §3: `tls-exporter` in the GS2 header and the binding data,
/// where a sign-in may be tried with the other after (`signing_in`);
/// `tls-server-end-point` alone where it may not, or where there is no
/// exporter (TLS 1.2).
#[test]
fn the_exporter_comes_first_and_the_certificates_hash_second() -> Result<()> {
    let start = |host: &str, binding: Binding| {
        let mut c = credentials("user", "pencil");
        c.host = host.into();
        c.binding = binding;
        let mut x = Exchange::new(Mechanism::ScramSha256Plus, c);
        let first = String::from_utf8(x.initial()?.unwrap())?;
        anyhow::Ok(first.split(",,").next().unwrap().to_owned())
    };
    let both = Binding::for_tests(&[1; 32], &[2; 32]);
    let old = Binding::for_tests(&[], &[2; 32]);
    assert_eq!(start("a.test", both.clone())?, "p=tls-server-end-point");
    signing_in(|| {
        assert_eq!(start("a.test", both.clone())?, "p=tls-exporter");
        assert_eq!(start("a.test", old.clone())?, "p=tls-server-end-point");
        // §4.1: one sign-in a connection.
        assert_eq!(
            start("a.test", both.clone().for_another_sign_in())?,
            "p=tls-server-end-point"
        );
        assert!(start("a.test", Binding::default()).is_err());
        Ok(())
    })?;
    Ok(())
}

/// A server for `signing_in`: takes the bindings in `takes`, says `e=` where
/// `explains`, and else only that the sign-in failed.
struct BoundServer {
    host: &'static str,
    takes: &'static [&'static str],
    explains: bool,
    password: &'static str,
    /// What the person typed.
    typed: &'static str,
    given: std::cell::RefCell<Vec<String>>,
}

impl BoundServer {
    fn new(host: &'static str, takes: &'static [&'static str]) -> Self {
        Self {
            host,
            takes,
            explains: false,
            password: "pencil",
            typed: "pencil",
            given: Default::default(),
        }
    }
    /// One connection's sign-in with `mechanism`.
    fn sign_in(&self, mechanism: Mechanism) -> Result<()> {
        let mut c = credentials("user", self.typed);
        c.host = self.host.into();
        c.binding = Binding::for_tests(&[1; 32], &[2; 32]);
        let mut x = Exchange::new(mechanism, c);
        let first = String::from_utf8(x.initial()?.unwrap())?;
        let (header, bare) = first.split_once(",,").unwrap();
        self.given.borrow_mut().push(header.to_owned());
        let kind = header.strip_prefix("p=").unwrap_or(header);
        if !self.takes.contains(&kind) {
            if self.explains {
                x.step(b"e=unsupported-channel-binding-type")?;
            }
            bail!("refused {kind}");
        }
        let mut server = ScramServer::new(self.password);
        let challenge = server.first(format!("n,,{bare}").as_bytes());
        let last = x.step(&challenge)?;
        let data: &[u8] = match kind {
            "tls-exporter" => &[1; 32],
            "tls-server-end-point" => &[2; 32],
            _ => &[],
        };
        let bound = STANDARD.encode([header.as_bytes(), b",,", data].concat());
        assert!(last.starts_with(format!("c={bound},r=").as_bytes()));
        match server.last(&last) {
            Some(proof) => x.finish(Some(&proof)),
            None if self.explains => x.step(b"e=invalid-proof").map(drop),
            None => bail!("wrong password"),
        }
    }
    fn connect(&self, mechanism: Mechanism) -> Result<()> {
        signing_in(|| self.sign_in(mechanism))
    }
    fn given(&self) -> Vec<String> {
        std::mem::take(&mut self.given.borrow_mut())
    }
}

#[test]
fn a_server_that_knows_one_binding_gets_it() {
    const PLUS: Mechanism = Mechanism::ScramSha256Plus;
    let (exporter, end_point) = ("p=tls-exporter", "p=tls-server-end-point");
    let new = BoundServer::new("new.test", &["tls-exporter"]);
    new.connect(PLUS).unwrap();
    assert_eq!(new.given(), [exporter]);
    for explains in [false, true] {
        let host = if explains { "old-e.test" } else { "old.test" };
        let old = BoundServer {
            explains,
            ..BoundServer::new(host, &["tls-server-end-point"])
        };
        // The other is tried on a connection of its own, and then known.
        old.connect(PLUS).unwrap();
        old.connect(PLUS).unwrap();
        assert_eq!(old.given(), [exporter, end_point, end_point]);
    }
}

/// Whatever a server refuses, the sign-in stays bound.
#[test]
fn a_refused_binding_never_becomes_none() {
    let neither = BoundServer::new("neither.test", &["n", "y"]);
    let error = neither.connect(Mechanism::ScramSha256Plus).unwrap_err();
    assert_eq!(error.to_string(), "refused tls-exporter");
    assert_eq!(
        neither.given(),
        ["p=tls-exporter", "p=tls-server-end-point"]
    );
}

/// RFC 5802 §6: a server that took a -PLUS mechanism and no longer lists
/// any is told the client could, which one that still offers them refuses.
#[test]
fn hidden_plus_mechanisms_are_given_away() {
    let server = BoundServer::new("hidden.test", &["tls-exporter", "n"]);
    server.connect(Mechanism::ScramSha256).unwrap();
    server.connect(Mechanism::ScramSha256Plus).unwrap();
    assert!(server.connect(Mechanism::ScramSha256).is_err());
    assert_eq!(server.given(), ["n", "p=tls-exporter", "y"]);
}

#[test]
fn a_wrong_password_is_tried_twice_only_with_a_new_server() {
    const PLUS: Mechanism = Mechanism::ScramSha256Plus;
    let wrong = |host, explains| BoundServer {
        password: "other",
        explains,
        ..BoundServer::new(host, &["tls-exporter", "tls-server-end-point"])
    };
    let silent = wrong("silent.test", false);
    assert!(silent.connect(PLUS).is_err());
    assert_eq!(silent.given().len(), 2);
    // It said the proof was wrong: the binding wasn't.
    let clear = wrong("clear.test", true);
    assert!(clear.connect(PLUS).is_err());
    assert_eq!(clear.given().len(), 1);
    // One signed in to before: the password changed.
    BoundServer::new("seen.test", &["tls-exporter"])
        .connect(PLUS)
        .unwrap();
    let seen = wrong("seen.test", false);
    assert!(seen.connect(PLUS).is_err());
    assert_eq!(seen.given().len(), 1);
    // Without a binding, a failure is a failure.
    assert!(silent.connect(Mechanism::ScramSha256).is_err());
    assert_eq!(silent.given(), ["n"]);
}

/// A password RFC 8265's OpaqueString keeps as typed and SASLprep folds, and
/// a server that stored `password`, taking every binding.
fn stored(host: &'static str, password: &'static str) -> BoundServer {
    BoundServer {
        password,
        typed: "p½ﬁ",
        ..BoundServer::new(host, &["tls-exporter", "tls-server-end-point", "n"])
    }
}
const FOLDED: &str = "p1\u{2044}2fi";

/// Servers that stored the password as RFC 8265 has it take the first
/// attempt; those that used SASLprep the second, and the first from then on.
#[test]
fn a_password_with_two_forms_is_tried_in_both() {
    const PLAIN: Mechanism = Mechanism::ScramSha256;
    let new = stored("opaque.test", "p½ﬁ");
    new.connect(PLAIN).unwrap();
    new.connect(PLAIN).unwrap();
    assert_eq!(new.given().len(), 2);
    for explains in [false, true] {
        let host = if explains {
            "folded-e.test"
        } else {
            "folded.test"
        };
        let old = BoundServer {
            explains,
            ..stored(host, FOLDED)
        };
        old.connect(PLAIN).unwrap();
        assert_eq!(old.given().len(), 2);
        old.connect(PLAIN).unwrap();
        assert_eq!(old.given().len(), 1, "remembered");
    }
    // Where nobody would try again (one connection's second sign-in), the
    // form servers were always sent.
    let old = stored("folded-once.test", FOLDED);
    old.sign_in(PLAIN).unwrap();
    assert!(stored("opaque-once.test", "p½ﬁ").sign_in(PLAIN).is_err());
}

/// Failed sign-ins can lock an account: no more than the forms need.
#[test]
fn a_wrong_password_costs_no_attempt_more_than_its_forms() {
    const PLAIN: Mechanism = Mechanism::ScramSha256;
    const PLUS: Mechanism = Mechanism::ScramSha256Plus;
    // One form: once, as ever.
    let same = BoundServer {
        password: "other",
        ..BoundServer::new("one-form.test", &["n"])
    };
    assert!(same.connect(PLAIN).is_err());
    assert_eq!(same.given().len(), 1);
    // Two: twice, with or without a reason.
    for (host, explains) in [("two.test", false), ("two-e.test", true)] {
        let wrong = BoundServer {
            explains,
            ..stored(host, "other")
        };
        assert!(wrong.connect(PLAIN).is_err());
        assert_eq!(wrong.given().len(), 2);
    }
    // The binding unknown too: three times at most.
    let silent = stored("two-silent.test", "other");
    assert!(silent.connect(PLUS).is_err());
    assert_eq!(
        silent.given(),
        ["p=tls-exporter", "p=tls-exporter", "p=tls-server-end-point"]
    );
    // A server signed in to before in one form: the password changed.
    stored("two-seen.test", FOLDED).connect(PLAIN).unwrap();
    let seen = stored("two-seen.test", "other");
    assert!(seen.connect(PLAIN).is_err());
    assert_eq!(seen.given().len(), 1);
}

/// Every password a server took before still signs in, whichever binding it
/// knows and whether or not it says why it refuses.
#[test]
fn passwords_that_worked_with_saslprep_still_do() {
    for (host, binding, explains) in [
        ("still-1.test", "tls-exporter", false),
        ("still-2.test", "tls-exporter", true),
        ("still-3.test", "tls-server-end-point", false),
        ("still-4.test", "tls-server-end-point", true),
    ] {
        let takes: &'static [&'static str] = if binding == "tls-exporter" {
            &["tls-exporter"]
        } else {
            &["tls-server-end-point"]
        };
        let server = BoundServer {
            takes,
            explains,
            ..stored(host, FOLDED)
        };
        server.connect(Mechanism::ScramSha256Plus).unwrap();
        assert!(server.given().len() <= 3);
        server.connect(Mechanism::ScramSha256Plus).unwrap();
        assert_eq!(server.given(), [format!("p={binding}")]);
    }
}

/// A server that took the proof and then can't prove itself isn't given
/// the password's other form.
#[test]
fn a_server_that_cant_prove_itself_gets_one_attempt() {
    let tries = std::cell::Cell::new(0);
    let result = signing_in(|| {
        tries.set(tries.get() + 1);
        let mut c = credentials("user", "p½ﬁ");
        c.host = "forged.test".into();
        let mut x = Exchange::new(Mechanism::ScramSha256, c);
        let first = x.initial()?.unwrap();
        let challenge = ScramServer::new("p½ﬁ").first(&first);
        x.step(&challenge)?;
        x.step(b"v=Zm9yZ2Vk").map(drop)
    });
    assert!(result.is_err());
    assert_eq!(tries.get(), 1);
}
