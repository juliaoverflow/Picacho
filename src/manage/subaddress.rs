//! Plus addressing (subaddressing, RFC 5233's "detail"): `you+tag@domain`
//! reaches `you@domain`, and the tag tells whom the address was given to.
//!
//! A reply goes from the plus address its message was delivered to, so the
//! tag keeps working (and a sender filtering on it keeps recognizing you),
//! and the composer offers to make one (`suggest`) for a new message. The
//! tag is kept with the draft (`Draft::plus_tag`) apart from the sending
//! address, so the account or other address it is sent from (their
//! servers, passwords, signatures and keys) stays as it is: only From
//! names the plus address; the envelope (bounces, the server's checks of
//! who may send as whom, the keys that sign) keeps the mailbox's own.
//!
//! Only `+` is read as the separator, as Gmail, Outlook.com, iCloud,
//! Fastmail, Proton, Yahoo (for `+`) and most servers (Postfix's and
//! Dovecot's usual `recipient_delimiter`) read it.

/// What separates the mailbox from its tag.
pub const SEPARATOR: char = '+';

use crate::manage::model::{Account, Mail};

/// The longest tag made or taken. A local part may be 64 octets (RFC 5321
/// §4.5.3.1.1); this leaves the mailbox's own name room.
pub const MAX_TAG: usize = 40;

/// The longest address read here (RFC 5321 §4.5.3.1.3's path, less its
/// angle brackets); anything longer is no address of yours.
const MAX_ADDRESS: usize = 254;

/// Whether `tag` can be put after `+`: 1 to `MAX_TAG` letters, digits,
/// `-`, `_` or `.` (ASCII, so no server needs SMTPUTF8 for it), with no
/// dot first, last or doubled (RFC 5322 §3.4.1's dot-atom). Nothing else
/// (no `+`, no quotes, spaces, `@` or line breaks) gets into From.
pub fn valid_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.len() <= MAX_TAG
        && tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && !tag.starts_with('.')
        && !tag.ends_with('.')
        && !tag.contains("..")
}

/// `address` as (local part, domain), when it reads as a plain address:
/// one `@`, something on either side, nothing quoted, no spaces or angle
/// brackets, and not too long.
fn parts(address: &str) -> Option<(&str, &str)> {
    let address = address.trim();
    if address.len() > MAX_ADDRESS
        || address.contains(['"', '<', '>', ' ', '\t', '\r', '\n', '(', ')', ',', ';'])
    {
        return None;
    }
    let (local, domain) = address.rsplit_once('@')?;
    (!local.is_empty() && !domain.is_empty() && !local.contains('@')).then_some((local, domain))
}

/// Whether `address` is one plus addressing can be used with: a plain
/// address with no tag of its own (an address that already has a `+`
/// can't be told apart from its mailbox's tag).
pub fn taggable(address: &str) -> bool {
    parts(address).is_some_and(|(local, _)| !local.contains(SEPARATOR))
}

/// `own` with `tag`: `you+tag@domain`. `None` when `own` can't take a tag
/// (`taggable`) or the tag isn't one (`valid_tag`), or the local part
/// would be too long.
pub fn tagged(own: &str, tag: &str) -> Option<String> {
    let tag = tag.trim();
    if !valid_tag(tag) || !taggable(own) {
        return None;
    }
    let (local, domain) = parts(own)?;
    (local.len() + 1 + tag.len() <= 64).then(|| format!("{local}{SEPARATOR}{tag}@{domain}"))
}

/// The tag `address` puts on `own`: `Some("shop")` for `you+shop@domain`
/// and `you@domain` (letters' case aside, as mail servers compare them).
/// `None` for `own` itself, someone else's address, an empty or unusable
/// tag, or an `own` that has a `+` of its own.
pub fn tag_of<'a>(address: &'a str, own: &str) -> Option<&'a str> {
    let (local, domain) = parts(address)?;
    let (own_local, own_domain) = parts(own)?;
    if own_local.contains(SEPARATOR) || !same_domain(domain, own_domain) {
        return None;
    }
    let (base, tag) = local.split_once(SEPARATOR)?;
    (base.eq_ignore_ascii_case(own_local) && valid_tag(tag)).then_some(tag)
}

/// Domains compare without regard to case (RFC 5321 §2.4), and an
/// internationalized one as its ASCII form, however it was written.
fn same_domain(a: &str, b: &str) -> bool {
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    if a.is_ascii() && b.is_ascii() {
        return false;
    }
    match (idna::domain_to_ascii(a), idna::domain_to_ascii(b)) {
        (Ok(a), Ok(b)) => !a.is_empty() && a.eq_ignore_ascii_case(&b),
        _ => false,
    }
}

/// The account's addresses that plus addressing works for: (the other
/// address's `Identity::id`, or empty for the account's own, the address).
fn own_addresses(a: &Account) -> impl Iterator<Item = (&str, &str)> {
    std::iter::once(("", a.email.trim()))
        .chain(a.identities.iter().map(|i| (i.id.as_str(), i.email.trim())))
}

/// Whether `address` is exactly one of the account's addresses.
fn exact_own(address: &str, a: &Account) -> bool {
    let address = address.trim();
    own_addresses(a).any(|(_, own)| !own.is_empty() && own.eq_ignore_ascii_case(address))
}

/// Which of the account's addresses `address` is a plus address of, with
/// its tag: (`Identity::id`, or empty for the account's own, the tag).
pub fn sender_tag(address: &str, a: &Account) -> Option<(String, String)> {
    own_addresses(a)
        .find_map(|(id, own)| tag_of(address, own).map(|tag| (id.to_owned(), tag.to_owned())))
}

/// The plus address of the account's a reply to `m` goes from, as
/// (`Identity::id`, or empty for the account's own, the tag); `None` to
/// answer from an address without one.
///
/// - Your own message, sent from a plus address: from it again.
/// - Delivered to a plus address (Delivered-To, RFC 9228, which names it
///   also when it came by Bcc or through a list): from that one.
/// - Sent to one of your addresses as it is (To or Cc): from that, without
///   a tag, as before.
/// - Else sent to a plus address of yours (To or Cc), of the mailbox it
///   was delivered to where that is said: from the first.
pub fn reply_tag(m: &Mail, a: &Account) -> Option<(String, String)> {
    if let Some(found) = sender_tag(&m.from, a) {
        return Some(found);
    }
    let delivered = m.delivered_to().trim();
    if !delivered.is_empty()
        && let Some(found) = sender_tag(delivered, a)
    {
        return Some(found);
    }
    let addressed: Vec<String> = [m.to.as_str(), m.cc()]
        .into_iter()
        .flat_map(|list| crate::sync::smtp::recipients(list).unwrap_or_default())
        .map(|(_, email)| email)
        .collect();
    if addressed.iter().any(|x| exact_own(x, a)) {
        return None;
    }
    // Delivered to one of your addresses itself: only its plus addresses.
    let mailbox = (!delivered.is_empty() && exact_own(delivered, a)).then_some(delivered);
    addressed
        .iter()
        .filter(|x| mailbox.is_none_or(|own| tag_of(x, own).is_some()))
        .find_map(|x| sender_tag(x, a))
}

/// Mailbox providers whose domain says nothing of whom an address was
/// given to: writing to someone there, their name makes the tag instead.
const MAILBOX_PROVIDERS: &[&str] = &[
    "aol",
    "fastmail",
    "gmail",
    "gmx",
    "googlemail",
    "hey",
    "hotmail",
    "icloud",
    "live",
    "mac",
    "mail",
    "me",
    "msn",
    "outlook",
    "pm",
    "posteo",
    "proton",
    "protonmail",
    "tutanota",
    "web",
    "yahoo",
    "yandex",
    "zoho",
];

/// A tag made for a message to `recipients` (a To field's text) from
/// `own`: whom it is for, read from the first recipient's address — the
/// organization's name (`shop` for `orders@mail.shop.co.uk`), or, at a
/// mailbox provider or your own domain, their name (`ana` for
/// `ana.lima@gmail.com`). Without a recipient to name, a random one
/// (`random_tag`). `current`, the tag in use, is never given again: asked
/// once more, another (random) one comes.
pub fn suggest(recipients: &str, own: &str, current: &str) -> String {
    let first = crate::sync::smtp::recipients(recipients)
        .ok()
        .and_then(|list| list.into_iter().next())
        .map(|(_, email)| email);
    let named = first.as_deref().and_then(|email| named_tag(email, own));
    match named {
        Some(tag) if !tag.eq_ignore_ascii_case(current.trim()) => tag,
        _ => random_tag(),
    }
}

/// The tag `suggest` names `email` by, if any.
fn named_tag(email: &str, own: &str) -> Option<String> {
    let (local, domain) = parts(email)?;
    let domain = domain.trim_end_matches('.').to_lowercase();
    let organization = psl::domain_str(&domain)
        .and_then(|registrable| registrable.split('.').next())
        .unwrap_or(domain.split('.').next().unwrap_or_default());
    let own_domain = parts(own).map(|(_, d)| d.to_lowercase());
    let personal = MAILBOX_PROVIDERS.contains(&organization)
        || own_domain
            .as_deref()
            .is_some_and(|d| same_domain(d, &domain));
    let source = if personal {
        // Their own tag isn't their name.
        local.split(SEPARATOR).next().unwrap_or(local)
    } else {
        organization
    };
    let tag = clean_tag(source);
    valid_tag(&tag).then_some(tag)
}

/// `text` as a tag: lowercase ASCII letters and digits, anything else
/// (dots, spaces, accented letters) a single `-` between them, no longer
/// than `MAX_TAG`.
pub fn clean_tag(text: &str) -> String {
    let mut out = String::with_capacity(text.len().min(MAX_TAG));
    for c in text.chars() {
        if out.len() >= MAX_TAG {
            break;
        }
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

/// A random tag, nothing about anyone in it: eight lowercase letters and
/// digits (36⁸, about 2.8 × 10¹² of them), so one given to a sender can't
/// be guessed from another.
pub fn random_tag() -> String {
    use rand::RngExt;
    const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();
    (0..8)
        .map(|_| CHARS[rng.random_range(0..CHARS.len())] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_plain_atoms() {
        for good in ["shop", "a", "news-2024", "x_y", "a.b", &"t".repeat(MAX_TAG)] {
            assert!(valid_tag(good), "{good}");
        }
        for bad in [
            "",
            "a+b",
            "a b",
            "a@b",
            ".a",
            "a.",
            "a..b",
            "\"a\"",
            "a\r\nBcc: x@y",
            "café",
            "a<b",
            &"t".repeat(MAX_TAG + 1),
        ] {
            assert!(!valid_tag(bad), "{bad:?}");
        }
    }

    #[test]
    fn addresses_take_and_give_their_tags() {
        assert_eq!(
            tagged("me@example.com", "shop").as_deref(),
            Some("me+shop@example.com")
        );
        assert_eq!(
            tagged(" me@example.com ", " shop ").as_deref(),
            Some("me+shop@example.com")
        );
        assert_eq!(tagged("me+work@example.com", "shop"), None);
        assert_eq!(tagged("me@example.com", "a+b"), None);
        assert_eq!(tagged("not an address", "shop"), None);
        assert_eq!(tagged("\"m e\"@example.com", "shop"), None);
        // The local part stays within 64 octets.
        let long = format!("{}@example.com", "m".repeat(60));
        assert_eq!(tagged(&long, "shop"), None);

        assert_eq!(
            tag_of("me+shop@example.com", "me@example.com"),
            Some("shop")
        );
        assert_eq!(
            tag_of("ME+Shop@EXAMPLE.com", "me@example.com"),
            Some("Shop")
        );
        assert_eq!(tag_of("me@example.com", "me@example.com"), None);
        assert_eq!(tag_of("me+@example.com", "me@example.com"), None);
        assert_eq!(tag_of("me+shop@other.com", "me@example.com"), None);
        assert_eq!(tag_of("mee+shop@example.com", "me@example.com"), None);
        assert_eq!(tag_of("me+a+b@example.com", "me@example.com"), None);
        assert_eq!(tag_of("me+shop@example.com", "me+x@example.com"), None);
        assert_eq!(tag_of("\"me+shop\"@example.com", "me@example.com"), None);
        // An internationalized domain, however it is written.
        assert_eq!(
            tag_of("me+shop@xn--bcher-kva.example", "me@bücher.example"),
            Some("shop")
        );

        assert!(taggable("me@example.com"));
        assert!(!taggable("me+x@example.com"));
        assert!(!taggable(""));
    }

    #[test]
    fn suggested_tags_name_whom_a_message_is_for() {
        let own = "me@example.com";
        assert_eq!(suggest("Orders <orders@mail.shop.co.uk>", own, ""), "shop");
        assert_eq!(suggest("news@Bank.com, x@y.org", own, ""), "bank");
        assert_eq!(suggest("Ana <ana.lima@gmail.com>", own, ""), "ana-lima");
        assert_eq!(suggest("bo+lists@fastmail.com", own, ""), "bo");
        assert_eq!(suggest("cy@example.com", own, ""), "cy");
        // Nobody to name, or the same again: a random one.
        for (to, current) in [("", ""), ("not an address", ""), ("x@bank.com", "bank")] {
            let tag = suggest(to, own, current);
            assert_eq!(tag.len(), 8, "{to}");
            assert!(valid_tag(&tag), "{tag}");
            assert_ne!(tag, "bank");
        }
        assert_ne!(random_tag(), random_tag());
    }

    fn account() -> Account {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        a.identities = vec![crate::manage::model::Identity {
            id: "desk".into(),
            email: "desk@shop.example".into(),
            ..Default::default()
        }];
        a
    }

    fn mail(from: &str, to: &str, cc: &str, delivered: &str) -> Mail {
        let mut m = Mail {
            from: from.into(),
            to: to.into(),
            ..Mail::default()
        };
        m.set_cc(cc);
        m.set_delivered_to(delivered);
        m
    }

    #[test]
    fn senders_are_found_among_your_addresses() {
        let a = account();
        assert_eq!(
            sender_tag("me+news@example.com", &a),
            Some((String::new(), "news".into()))
        );
        assert_eq!(
            sender_tag("Desk+Help@shop.example", &a),
            Some(("desk".into(), "Help".into()))
        );
        assert_eq!(sender_tag("me@example.com", &a), None);
        assert_eq!(sender_tag("you+news@example.com", &a), None);
    }

    #[test]
    fn replies_go_from_the_plus_address_mail_came_to() {
        let a = account();
        let account_tag = |tag: &str| Some((String::new(), tag.to_owned()));
        // To, Cc, and Delivered-To for Bcc and lists.
        let m = mail("ana@x.org", "Me <me+shop@example.com>", "", "");
        assert_eq!(reply_tag(&m, &a), account_tag("shop"));
        let m = mail("ana@x.org", "bo@x.org", "me+cc@example.com", "");
        assert_eq!(reply_tag(&m, &a), account_tag("cc"));
        let m = mail("ana@x.org", "list@x.org", "", "me+list@example.com");
        assert_eq!(reply_tag(&m, &a), account_tag("list"));
        // One of the other addresses.
        let m = mail("ana@x.org", "desk+orders@shop.example", "", "");
        assert_eq!(reply_tag(&m, &a), Some(("desk".into(), "orders".into())));
        // Delivered-To says which, over To and Cc.
        let m = mail("ana@x.org", "me@example.com", "", "me+bcc@example.com");
        assert_eq!(reply_tag(&m, &a), account_tag("bcc"));
        // Your own mail from a plus address answers from it.
        let m = mail("me+shop@example.com", "ana@x.org", "", "");
        assert_eq!(reply_tag(&m, &a), account_tag("shop"));
        // Sent to your address itself as well: from that, as before.
        let m = mail("ana@x.org", "me@example.com", "me+shop@example.com", "");
        assert_eq!(reply_tag(&m, &a), None);
        let m = mail(
            "ana@x.org",
            "desk@shop.example, me+shop@example.com",
            "",
            "",
        );
        assert_eq!(reply_tag(&m, &a), None);
        // Delivered to the other address: not the account's plus address.
        let m = mail("ana@x.org", "me+shop@example.com", "", "desk@shop.example");
        assert_eq!(reply_tag(&m, &a), None);
        // A server that names the mailbox without its tag in Delivered-To.
        let m = mail("ana@x.org", "me+shop@example.com", "", "me@example.com");
        assert_eq!(reply_tag(&m, &a), account_tag("shop"));
        // Nobody's plus address of yours.
        let m = mail("ana@x.org", "you+shop@example.com", "", "");
        assert_eq!(reply_tag(&m, &a), None);
        let m = mail("ana@x.org", "me+@example.com", "", "");
        assert_eq!(reply_tag(&m, &a), None);
    }

    #[test]
    fn text_is_cleaned_into_a_tag() {
        assert_eq!(clean_tag("Ana Lima"), "ana-lima");
        assert_eq!(clean_tag("--a..b--"), "a-b");
        assert_eq!(clean_tag("José"), "jos");
        assert_eq!(clean_tag("日本"), "");
        assert_eq!(clean_tag(&"x".repeat(100)).len(), MAX_TAG);
        assert!(valid_tag(&clean_tag(&"ab ".repeat(30))));
    }
}
