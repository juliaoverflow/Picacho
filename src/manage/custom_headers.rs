//! Headers a message is sent with that the person wrote in the composer
//! (`X-…`, RFC 6648 §3's private headers): checked here, before any of it
//! reaches the message, so nothing typed can add headers of its own or
//! stand in for one Picacho writes.
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

/// How many a message may have.
pub const MAX_HEADERS: usize = 16;
/// The longest name: RFC 5322 §2.1.1's 78-character line, less ": ".
pub const MAX_NAME: usize = 76;
/// The longest value, in bytes (as written, before encoding).
pub const MAX_VALUE: usize = 900;
/// The longest text the composer's editor takes for them all.
pub const MAX_TEXT: usize = MAX_HEADERS * (MAX_NAME + 2 + MAX_VALUE + 1);

/// Names Picacho writes itself (or that mean something it sets elsewhere,
/// as X-Priority goes with the composer's priority), lowercase; a prefix
/// ends with `-`.
const RESERVED: [&str; 3] = ["x-picacho-", "x-priority", "x-auto-response-suppress"];

/// One header: its name and its value as written (unencoded).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomHeader {
    pub name: String,
    pub value: String,
}

/// Why a name can't be used, if it can't.
pub fn name_problem(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some(t!("manage-custom-headers-name-missing").to_owned());
    }
    // RFC 5322 §3.6.8: printable ASCII other than the colon.
    let printable = name.bytes().all(|b| (33..=126).contains(&b) && b != b':');
    if !printable || name.len() > MAX_NAME {
        return Some(t!("manage-custom-headers-name-invalid", name = name));
    }
    let lower = name.to_ascii_lowercase();
    if !lower.starts_with("x-") || lower.len() < 3 {
        return Some(t!("manage-custom-headers-name-not-x", name = name));
    }
    if RESERVED.iter().any(|r| {
        if r.ends_with('-') {
            lower.starts_with(r)
        } else {
            lower == *r
        }
    }) {
        return Some(t!("manage-custom-headers-name-reserved", name = name));
    }
    None
}

/// Why a value can't be used, if it can't: no line breaks or other
/// control characters (which would start a header of their own), and not
/// too long.
pub fn value_problem(name: &str, value: &str) -> Option<String> {
    if value.chars().any(char::is_control) {
        return Some(t!("manage-custom-headers-value-control", name = name));
    }
    if value.len() > MAX_VALUE {
        return Some(t!(
            "manage-custom-headers-value-too-long",
            name = name,
            limit = MAX_VALUE
        ));
    }
    None
}

/// Checks a message's headers: each name and value, how many, and no name
/// twice (compared without case, as names are).
pub fn check(headers: &[CustomHeader]) -> Result<()> {
    if headers.len() > MAX_HEADERS {
        bail!(t!("manage-custom-headers-too-many", limit = MAX_HEADERS));
    }
    for (i, h) in headers.iter().enumerate() {
        if let Some(problem) = name_problem(&h.name).or_else(|| value_problem(&h.name, &h.value)) {
            bail!(problem);
        }
        if headers[..i]
            .iter()
            .any(|o| o.name.eq_ignore_ascii_case(&h.name))
        {
            bail!(t!("manage-custom-headers-name-twice", name = h.name));
        }
    }
    Ok(())
}

/// Headers from the composer's editor: `Name: value`, one a line; blank
/// lines are skipped. Checked as `check` does.
pub fn parse_lines(text: &str) -> Result<Vec<CustomHeader>> {
    if text.len() > MAX_TEXT {
        bail!(t!("manage-custom-headers-too-many", limit = MAX_HEADERS));
    }
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            bail!(t!("manage-custom-headers-line-without-colon", line = line));
        };
        out.push(CustomHeader {
            name: name.trim().to_owned(),
            value: value.trim().to_owned(),
        });
        if out.len() > MAX_HEADERS {
            bail!(t!("manage-custom-headers-too-many", limit = MAX_HEADERS));
        }
    }
    check(&out)?;
    Ok(out)
}

/// The headers as the editor shows them, one a line.
pub fn to_lines(headers: &[CustomHeader]) -> String {
    headers
        .iter()
        .map(|h| format!("{}: {}", h.name, h.value))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Only the headers that pass `check` (read from a draft on a server,
/// which could say anything): bad ones and repeats are left out, and no
/// more than `MAX_HEADERS` are kept.
pub fn kept(headers: impl IntoIterator<Item = CustomHeader>) -> Vec<CustomHeader> {
    let mut out: Vec<CustomHeader> = Vec::new();
    for h in headers {
        if out.len() == MAX_HEADERS {
            break;
        }
        let h = CustomHeader {
            name: h.name.trim().to_owned(),
            value: h.value.trim().to_owned(),
        };
        if name_problem(&h.name).is_none()
            && value_problem(&h.name, &h.value).is_none()
            && !out.iter().any(|o| o.name.eq_ignore_ascii_case(&h.name))
        {
            out.push(h);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(name: &str, value: &str) -> CustomHeader {
        CustomHeader {
            name: name.into(),
            value: value.into(),
        }
    }

    #[test]
    fn lines_are_read_and_written_back() {
        let headers = parse_lines("X-Ticket: 42\n\n  X-Campaign :  spring sale \n").unwrap();
        assert_eq!(
            headers,
            vec![h("X-Ticket", "42"), h("X-Campaign", "spring sale")]
        );
        assert_eq!(to_lines(&headers), "X-Ticket: 42\nX-Campaign: spring sale");
        assert_eq!(parse_lines(&to_lines(&headers)).unwrap(), headers);
        // A value may itself hold colons (a URL).
        assert_eq!(
            parse_lines("X-Link: https://example.com:8080/a").unwrap(),
            vec![h("X-Link", "https://example.com:8080/a")]
        );
        assert!(parse_lines("").unwrap().is_empty());
    }

    #[test]
    fn only_private_names_go_through() {
        for bad in [
            "Subject",
            "From",
            "Bcc",
            "Content-Type",
            "X-",
            "X Ticket",
            "X-Tické",
            "",
            "X-Picacho-Draft",
            "x-picacho-format",
            "X-Priority",
            "X-Auto-Response-Suppress",
        ] {
            assert!(name_problem(bad).is_some(), "{bad:?} was let through");
        }
        assert!(name_problem(&format!("X-{}", "a".repeat(MAX_NAME))).is_some());
        for good in ["X-Ticket", "x-mailer", "X-Priority-Note", "X-My_Header.1"] {
            assert!(name_problem(good).is_none(), "{good:?} was refused");
        }
        assert!(parse_lines("Subject: hi").is_err());
        assert!(parse_lines("no colon here").is_err());
    }

    #[test]
    fn values_cant_start_headers_of_their_own() {
        assert!(check(&[h("X-A", "one\r\nBcc: someone@example.com")]).is_err());
        assert!(check(&[h("X-A", "tab\there")]).is_err());
        assert!(check(&[h("X-A", "\u{0}")]).is_err());
        assert!(check(&[h("X-A", &"a".repeat(MAX_VALUE + 1))]).is_err());
        assert!(check(&[h("X-A", "é ünïcode is fine")]).is_ok());
    }

    #[test]
    fn names_are_once_and_few() {
        assert!(check(&[h("X-A", "1"), h("x-a", "2")]).is_err());
        let many: Vec<_> = (0..=MAX_HEADERS)
            .map(|i| h(&format!("X-H{i}"), "v"))
            .collect();
        assert!(check(&many).is_err());
        assert!(check(&many[..MAX_HEADERS]).is_ok());
        let text = to_lines(&many);
        assert!(parse_lines(&text).is_err());
        assert!(parse_lines(&"x".repeat(MAX_TEXT + 1)).is_err());
    }

    #[test]
    fn kept_leaves_out_what_check_refuses() {
        let read = kept([
            h("X-Good", " yes "),
            h("Subject", "no"),
            h("X-Bad", "a\nb"),
            h("x-good", "again"),
            h("X-Picacho-Draft", "no"),
        ]);
        assert_eq!(read, vec![h("X-Good", "yes")]);
        let many = kept((0..40).map(|i| h(&format!("X-H{i}"), "v")));
        assert_eq!(many.len(), MAX_HEADERS);
    }
}
