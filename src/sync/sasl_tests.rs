//! Acting as another identity (`Exchange::acting_as`): which mechanisms
//! can, and what they send.
use super::*;

fn credentials(user: &str, secret: &str) -> Credentials {
    Credentials {
        user: user.into(),
        secret: secret.into(),
        host: "mail.example.com".into(),
        port: 993,
        binding: Vec::new(),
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
