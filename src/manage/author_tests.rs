use super::*;
use crate::manage::list_headers::{ListLink, ListLinkKind};
use crate::manage::model::{Folder, Identity, Provider};
use std::prelude::v1::test;

fn account() -> Account {
    let mut a = Account::new(Provider::Imap);
    a.id = "a".into();
    a.name = "José Müller, Example".into();
    a.email = "me@example.com".into();
    a
}

fn mail(raw: &str) -> Mail {
    crate::sync::mime::parse_message(raw.as_bytes(), &account(), "a:1", Folder::Inbox, "INBOX", 1)
        .unwrap()
}

fn read(value: &str) -> Vec<String> {
    parse(&[value]).iter().map(Author::full).collect()
}

#[test]
fn mailbox_lists_are_read_as_froms_are() {
    assert_eq!(
        read("Example User <user@example.com>"),
        ["Example User <user@example.com>"]
    );
    assert_eq!(read("user@example.com"), ["user@example.com"]);
    assert_eq!(
        read("=?utf-8?q?Ana_L=C3=B3pez?= <ana@example.org>,\r\n \"Bo, Jr.\" <bo@example.org>"),
        ["Ana López <ana@example.org>", "Bo, Jr. <bo@example.org>"]
    );
}

#[test]
fn repeated_malformed_and_oversized_fields_are_ignored() {
    assert!(parse(&["a@example.com", "b@example.com"]).is_empty());
    assert!(parse::<&str>(&[]).is_empty());
    for bad in [
        "",
        "Ana",
        "Ana <ana>",
        "Friends: a@example.com, b@example.com;",
        "a@example.com, Ana",
        "Ana <ana@example.com",
        "<@example.com>",
    ] {
        assert_eq!(read(bad), Vec::<String>::new(), "{bad:?}");
    }
    let many = ["a@example.com"; MAX_AUTHORS + 1].join(", ");
    assert!(read(&many).is_empty());
    assert!(read(&format!("{} <a@example.com>", "x".repeat(MAX_VALUE))).is_empty());
    // Nothing in a name reorders the text around it.
    assert_eq!(
        read("=?utf-8?q?Bo=E2=80=AEss?= <a@example.com>"),
        ["Boss <a@example.com>"]
    );
}

/// The sender stays From's, whatever Author says: the row's sender and
/// address, initials, and the server's verdict.
#[test]
fn author_never_becomes_the_sender() {
    let raw = "From: Eve <eve@evil.example>\r\nAuthor: The Boss <boss@example.com>\r\nTo: me@example.com\r\nAuthentication-Results: mx.example.com; dmarc=pass header.from=evil.example\r\nSubject: Pay\r\n\r\nNow.\r\n";
    let m = mail(raw);
    let without = mail(&raw.replace("Author: The Boss <boss@example.com>\r\n", ""));
    assert_eq!((&*m.sender, &*m.from), ("Eve", "eve@evil.example"));
    assert_eq!(m.reply_to, without.reply_to);
    assert_eq!(m.sender_auth(), without.sender_auth());
    assert_eq!(m.initials(), without.initials());
    assert_eq!(m.other_authors().len(), 1);
    assert!(!m.sent_by_its_list());
    // Verdicts on it for mail authentication read From alone.
    let forged = mail(&raw.replace("header.from=evil.example", "header.from=example.com"));
    assert_ne!(forged.sender_auth(), Some(true));
    // Naming who it's from adds nothing.
    let same = mail("From: Ana <ana@example.org>\r\nAuthor: A. L. <ANA@example.org>\r\n\r\nHi\r\n");
    assert!(same.other_authors().is_empty());
}

#[test]
fn lists_are_told_by_their_own_address_in_from() {
    let listed = |from: &str, more: &str| {
        mail(&format!(
            "From: Ana via Users <{from}>\r\nAuthor: Ana <ana@example.org>\r\n{more}\r\nHi\r\n"
        ))
        .sent_by_its_list()
    };
    let id = "List-Id: Users <users.lists.example.net>\r\n";
    assert!(listed("users@lists.example.net", id));
    assert!(listed("bounce=40x@dmarc.example.net", id));
    assert!(!listed("users@lists.example.net", ""));
    // A list's name on mail from elsewhere isn't the list speaking.
    assert!(!listed("eve@evil.example", id));
    assert!(listed(
        "users@post.example.com",
        "List-Id: <users.lists.example.net>\r\nList-Post: <mailto:users@post.example.com>\r\n"
    ));
}

fn sent(a: &Account, d: &Draft, draft: bool) -> String {
    String::from_utf8(
        crate::sync::smtp::build(a, d, draft)
            .unwrap()
            .formatted()
            .unwrap(),
    )
    .unwrap()
}

/// The value of field `name` in `raw`, as written.
fn field<'a>(raw: &'a str, name: &str) -> Option<&'a str> {
    let head = raw.split("\r\n\r\n").next()?;
    let at = format!("\r\n{head}").find(&format!("\r\n{name}: "))?;
    let value = &head[at + name.len() + 2..];
    let end = value
        .match_indices("\r\n")
        .find(|(i, _)| !value[i + 2..].starts_with([' ', '\t']))
        .map_or(value.len(), |(i, _)| i);
    Some(&value[..end])
}

/// RFC 9057 §3: an author's MUA may add Author, identical to From. Only
/// mail to a mailing list gets it.
#[test]
fn author_is_sent_to_lists_identical_to_from() {
    let mut a = account();
    a.identities = vec![Identity {
        id: "work".into(),
        name: "J. Müller".into(),
        email: "work@example.net".into(),
        ..Identity::default()
    }];
    let d = Draft {
        account: "a".into(),
        to: "users@lists.example.net".into(),
        subject: "Hi".into(),
        body: "Hi".into(),
        to_list: true,
        ..Draft::default()
    };
    for d in [
        d.clone(),
        Draft {
            identity: "work".into(),
            ..d.clone()
        },
        Draft {
            plus_tag: "lists".into(),
            ..d.clone()
        },
    ] {
        let raw = sent(&a, &d, false);
        let from = field(&raw, "From").expect("a From");
        assert_eq!(field(&raw, "Author"), Some(from), "{raw}");
        assert_eq!(raw.matches("\r\nAuthor: ").count(), 1);
    }
    // Not to people, not in a draft's copy, and never from an alias, whose
    // service would be the only one to rewrite From.
    let alias = Draft {
        send_as: "shop@alias.example".into(),
        ..d.clone()
    };
    let person = Draft {
        to_list: false,
        ..d.clone()
    };
    assert_eq!(field(&sent(&a, &person, false), "Author"), None);
    assert_eq!(field(&sent(&a, &alias, false), "Author"), None);
    assert_eq!(field(&sent(&a, &d, true), "Author"), None);
}

/// Which addresses are lists' is known from the mail they sent.
#[test]
fn lists_written_to_are_known_from_their_mail() {
    let path = crate::sys::temp_dir().join(format!("picacho-lists-{}", uuid::Uuid::new_v4()));
    let store = crate::manage::store::Store::open(&path).unwrap();
    let mut post = mail(
        "From: ana@example.org\r\nList-Unsubscribe: <https://lists.example.net/u>\r\nDate: Mon, 23 Nov 2026 10:00:00 +0000\r\n\r\nHi\r\n",
    );
    post.set_list_links(vec![ListLink {
        kind: ListLinkKind::Post,
        uri: "mailto:Users@lists.example.net".into(),
    }]);
    let mut news =
        mail("From: news@shop.example\r\nList-Unsubscribe: <https://shop.example/u>\r\n\r\nHi\r\n");
    news.id = "a:2".into();
    store.save_messages(&[post, news]).unwrap();
    let known = |account: &str, to: &[&str]| {
        let to: Vec<String> = to.iter().map(|t| t.to_string()).collect();
        store.has_list_among(account, &to).unwrap()
    };
    assert!(known("a", &["bo@example.org", "users@lists.example.net"]));
    assert!(!known("a", &["news@shop.example", "ana@example.org"]));
    assert!(!known("b", &["users@lists.example.net"]));
    assert!(!known("a", &[]));
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(path);
}
