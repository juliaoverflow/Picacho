//! Lists kept outside a Sieve script (`extlists`, RFC 6134) that a filter
//! compares addresses against with `:list`: the address book the mail
//! server keeps, or another list by its URI.

/// The person's default address book, which every server with `extlists`
/// knows (§2.5).
pub(crate) const DEFAULT_BOOK: &str = ":addrbook:default";
/// Proton's name for the account's contacts, the only book it has.
pub(crate) const PROTON_BOOK: &str = ":addrbook:personal";
/// What a leading `:` stands for.
const URN: &str = "urn:ietf:params:sieve:";

/// Whether `name` is the default address book, in any of its spellings
/// (`:ADDRBOOK:%44efault`, the whole URN).
pub(crate) fn is_default_book(name: &str) -> bool {
    let name = name.trim();
    let parameter = match name.strip_prefix(':') {
        Some(rest) => rest,
        None => match name.get(..URN.len()) {
            Some(start) if start.eq_ignore_ascii_case(URN) => &name[URN.len()..],
            _ => return false,
        },
    };
    parameter.split_once(':').is_some_and(|(kind, book)| {
        kind.eq_ignore_ascii_case("addrbook")
            && percent_encoding::percent_decode_str(book)
                .decode_utf8()
                .is_ok_and(|b| b.eq_ignore_ascii_case("default"))
    })
}

/// Whether `name` can name a list: an absolute URI, or `:` in place of
/// `URN` (§2.5).
pub(crate) fn is_name(name: &str) -> bool {
    if name.contains(|c: char| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let name = name.strip_prefix(':').unwrap_or(name);
    name.split_once(':').is_some_and(|(scheme, rest)| {
        !rest.is_empty()
            && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::sieve::{Field, Filters, Match, Rule, Test, read_script, script};

    /// §2.5's equivalent names.
    #[test]
    fn the_default_book_has_many_spellings() {
        for name in [
            ":addrbook:default",
            ":ADDRBOOK:DEFAULT",
            ":aDdRbOOk:DeFauLt",
            ":AddrBook:%44%65%66ault",
            "urn:ietf:params:sieve:addrbook:default",
        ] {
            assert!(is_default_book(name) && is_name(name), "{name}");
        }
        for name in [
            ":addrbook:personal",
            ":addrbook:default?x=1",
            "tag:example.com,2011-01-01:default",
            "default",
        ] {
            assert!(!is_default_book(name), "{name}");
        }
        assert!(is_name("tag:example.com,2010-05-28:mylist"));
        for bad in ["", ":", "mylist", ":addrbook:", "a b:c", "1x:y"] {
            assert!(!is_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn filters_look_in_the_address_book() {
        let known = Rule {
            field: Field::From,
            value: DEFAULT_BOOK.into(),
            matching: Match::List,
            negate: true,
            act: crate::sync::sieve::Act::Star,
            more: vec![
                Test {
                    field: Field::DeliveredTo,
                    value: "tag:example.com,2010-05-28:mylist".into(),
                    matching: Match::List,
                    ..Test::default()
                },
                Test {
                    field: Field::Header,
                    header: "sender".into(),
                    value: DEFAULT_BOOK.into(),
                    matching: Match::List,
                    ..Test::default()
                },
            ],
            ..Rule::default()
        };
        let filters = Filters {
            rules: vec![known],
            ..Filters::default()
        };
        let ext = ["extlists", "envelope", "imap4flags"].map(String::from);
        let text = script(&filters, &ext, &[]).unwrap();
        assert!(
            text.contains(
                "allof (not address :list \"from\" \":addrbook:default\", envelope :list \"to\" \"tag:example.com,2010-05-28:mylist\", header :list \"sender\" \":addrbook:default\")"
            ),
            "{text}"
        );
        assert!(text.contains("\"extlists\""), "{text}");
        assert_eq!(read_script(&text), Some(filters.clone()));
        let read = crate::sync::sieve_parse::read(&text).unwrap();
        assert_eq!(
            (read.filters.rules, read.left_out),
            (filters.rules.clone(), 0)
        );
        // Not without the extension, on text, or by something not a URI.
        assert!(script(&filters, &ext[1..], &[]).is_err());
        for (field, value) in [(Field::Body, DEFAULT_BOOK), (Field::From, "friends")] {
            let mut bad = filters.clone();
            bad.rules[0].field = field;
            bad.rules[0].value = value.into();
            let ext = ["extlists", "envelope", "imap4flags", "body"].map(String::from);
            assert!(script(&bad, &ext, &[]).is_err(), "{value}");
        }
    }

    /// Other apps' uses that say more than a rule: left out, not misread.
    #[test]
    fn sending_on_to_a_list_isnt_a_rule() {
        let read = crate::sync::sieve_parse::read(
            "require \"extlists\";\nif header :list \"from\" \"tag:example.com,2010-05-28:l\" { redirect :list \"tag:example.com,2010-05-28:l\"; }\nif header :list \"from\" [\":addrbook:default\", \"tag:a,2011:b\"] { discard; }\nif body :list \"tag:a,2011:words\" { discard; }\n",
        )
        .unwrap();
        assert!(read.filters.rules.is_empty(), "{:?}", read.filters.rules);
        assert_eq!(read.left_out, 3);
    }
}
