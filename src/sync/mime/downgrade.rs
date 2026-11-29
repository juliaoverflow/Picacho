//! Reading mail that was downgraded on its way: an internationalized
//! message (RFC 6532, UTF-8 addresses) handed to a server or reader that
//! couldn't take it has its non-ASCII addresses rewritten as empty groups
//! named by the address in encoded words (`=?UTF-8?…?= :;`, RFC 6857
//! §3.1.7–§3.1.8; RFC 6858 for POP and IMAP servers), and fields it couldn't
//! rewrite moved into `Downgraded-` ones (§3.1.10). Read here, the original
//! addresses and fields come back. Also the Delivered-To field (RFC 9228):
//! which address a message was delivered to.

/// The address in a Delivered-To field (RFC 9228 §4: an addr-spec, maybe
/// in angle brackets or with a comment), lowercase.
pub fn delivered_address(value: &str) -> String {
    let v = value.trim();
    let v = match (v.find('<'), v.rfind('>')) {
        (Some(a), Some(b)) if b > a => &v[a + 1..b],
        _ => v.split(['(', ' ', '\t']).next().unwrap_or(v),
    };
    v.trim().to_lowercase()
}

/// An address field's value with RFC 6857's downgraded mailboxes and
/// groups (already decoded: `José josé@例え.jp :;`) made addresses again
/// (`José <josé@例え.jp>`). Values without them come back as they are.
pub fn restore_addresses(value: &str) -> String {
    if !value.contains(":;") {
        return value.to_owned();
    }
    entries(value)
        .into_iter()
        .map(|entry| {
            let e = entry.trim();
            let Some(name) = e
                .strip_suffix(":;")
                .map(str::trim)
                .filter(|n| n.contains('@'))
            else {
                return e.to_owned();
            };
            // §3.1.8: the display name (if any), then the address.
            match name.rsplit_once(char::is_whitespace) {
                Some((display, addr)) if addr.contains('@') && !display.contains('@') => {
                    format!(
                        "{} <{}>",
                        quoted(display.trim().trim_matches('"')),
                        strip(addr)
                    )
                }
                // §3.1.7: a group's name and its list, as written.
                Some(_) => name.to_owned(),
                None => strip(name).to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// An address list's entries, split at commas outside quotes, angle
/// brackets and groups (`name: a, b;`).
fn entries(value: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut quoted, mut angle, mut group) = (false, 0, false);
    let mut start = 0;
    let mut escaped = false;
    for (i, c) in value.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '<' if !quoted => angle += 1,
            '>' if !quoted && angle > 0 => angle -= 1,
            ':' if !quoted && angle == 0 => group = !value[i + 1..].trim_start().starts_with(';'),
            ';' if !quoted && angle == 0 => group = false,
            ',' if !quoted && angle == 0 && !group => {
                out.push(&value[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&value[start..]);
    out.into_iter().filter(|e| !e.trim().is_empty()).collect()
}

fn strip(addr: &str) -> &str {
    addr.trim().trim_start_matches('<').trim_end_matches('>')
}

fn quoted(name: &str) -> String {
    if name.contains([',', '<', '>', '"', '@', ':', ';']) {
        format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        name.to_owned()
    }
}

/// A field's value as the message had it before it was downgraded: its
/// `Downgraded-` field where there is one (RFC 6857 §3.1.10: Message-Id,
/// In-Reply-To, References, Original-Recipient, Final-Recipient), with
/// address fields' downgraded mailboxes restored.
pub fn undowngraded(headers: &[mailparse::MailHeader<'_>], name: &str) -> Option<String> {
    use mailparse::MailHeaderMap;
    if let Some(v) = headers.get_first_value(&format!("Downgraded-{name}")) {
        return Some(v.trim().to_owned());
    }
    let v = headers.get_first_value(name)?;
    Some(
        if matches!(
            name.to_ascii_lowercase().as_str(),
            "from" | "to" | "cc" | "bcc" | "reply-to" | "sender" | "resent-from" | "resent-to"
        ) {
            restore_addresses(&v)
        } else {
            v
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downgraded_addresses_come_back() {
        // RFC 6857 §3.1.8, as a reader decodes it.
        assert_eq!(
            restore_addresses("José josé@例え.jp :;"),
            "José <josé@例え.jp>"
        );
        assert_eq!(restore_addresses("josé@例え.jp :;"), "josé@例え.jp");
        assert_eq!(
            restore_addresses("Ana <ana@example.com>, josé@例え.jp :;"),
            "Ana <ana@example.com>, josé@例え.jp"
        );
        assert_eq!(
            restore_addresses("Ana <ana@example.com>"),
            "Ana <ana@example.com>"
        );
        let raw = b"From: =?UTF-8?B?Sm9zw6kgam9zw6lA5L6L44GILmpw?= :;\r\nDowngraded-Message-Id: =?UTF-8?Q?<id@=E4=BE=8B.jp>?=\r\nMessage-ID: <x@x>\r\nDelivered-To: Ana <ANA@example.com>\r\n\r\nbody\r\n";
        let (headers, _) = mailparse::parse_headers(raw).unwrap();
        assert_eq!(
            undowngraded(&headers, "From").as_deref(),
            Some("José <josé@例え.jp>")
        );
        assert_eq!(
            undowngraded(&headers, "Message-Id").as_deref(),
            Some("<id@例.jp>")
        );
        assert_eq!(
            delivered_address("Ana <ANA@example.com>"),
            "ana@example.com"
        );
        assert_eq!(
            delivered_address("ana@example.com (comment)"),
            "ana@example.com"
        );
    }
}
