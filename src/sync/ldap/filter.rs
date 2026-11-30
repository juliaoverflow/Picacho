//! Search filters (RFC 4515): written as text, by people setting up a
//! directory or by Picacho around what someone typed (`escape`), and sent
//! in their BER form (RFC 4511 §4.5.1.7).
use super::ber;
use anyhow::{Result, bail, ensure};

/// The longest filter read, and how deeply it may nest: far past any real
/// one, and short of what would make encoding it costly.
const MAX_LEN: usize = 8 * 1024;
const MAX_DEPTH: usize = 32;

/// `value` with the characters a filter treats specially escaped (RFC
/// 4515 §3), so it's matched as it's written: nothing typed can change
/// the filter around it.
pub fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '*' => out.push_str("\\2a"),
            '(' => out.push_str("\\28"),
            ')' => out.push_str("\\29"),
            '\\' => out.push_str("\\5c"),
            '\0' => out.push_str("\\00"),
            c => out.push(c),
        }
    }
    out
}

fn invalid(filter: &str) -> anyhow::Error {
    let shown: String = filter.chars().take(120).collect();
    anyhow::anyhow!(t!("sync-ldap-isnt-a-search-filter", filter = shown))
}

/// `filter` in its BER form. A filter without its outer parentheses
/// (`objectClass=person`) is read as if it had them.
pub fn encode(filter: &str) -> Result<Vec<u8>> {
    let text = filter.trim();
    ensure!(!text.is_empty() && text.len() <= MAX_LEN, invalid(filter));
    let wrapped;
    let text = if text.starts_with('(') {
        text
    } else {
        wrapped = format!("({text})");
        &wrapped
    };
    let mut p = Parser {
        s: text.as_bytes(),
        at: 0,
    };
    let mut out = Vec::new();
    p.filter(&mut out, 0).map_err(|_| invalid(filter))?;
    ensure!(p.at == p.s.len(), invalid(filter));
    Ok(out)
}

struct Parser<'a> {
    s: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn eat(&mut self, c: u8) -> Result<()> {
        ensure!(self.s.get(self.at) == Some(&c), "expected {}", c as char);
        self.at += 1;
        Ok(())
    }
    fn filter(&mut self, out: &mut Vec<u8>, depth: usize) -> Result<()> {
        ensure!(depth < MAX_DEPTH, "nested too deeply");
        self.eat(b'(')?;
        match self.s.get(self.at) {
            Some(b'&') | Some(b'|') => {
                let tag = if self.s[self.at] == b'&' { 0xa0 } else { 0xa1 };
                self.at += 1;
                // None at all is RFC 4526's absolute true or false (`(&)`,
                // `(|)`), as RFC 4515 §3 allows.
                let mut content = Vec::new();
                while self.s.get(self.at) == Some(&b'(') {
                    self.filter(&mut content, depth + 1)?;
                }
                ber::tlv(out, tag, &content);
            }
            Some(b'!') => {
                self.at += 1;
                let mut content = Vec::new();
                self.filter(&mut content, depth + 1)?;
                ber::tlv(out, 0xa2, &content);
            }
            Some(_) => self.item(out)?,
            None => bail!("unfinished"),
        }
        self.eat(b')')
    }
    /// A simple, present, substring or extensible item, up to its `)`.
    fn item(&mut self, out: &mut Vec<u8>) -> Result<()> {
        let start = self.at;
        let end = start
            + self.s[start..]
                .iter()
                .position(|&c| c == b')')
                .ok_or_else(|| anyhow::anyhow!("unfinished"))?;
        let item = &self.s[start..end];
        self.at = end;
        ensure!(!item.contains(&b'('), "unescaped parenthesis");
        let eq = item
            .iter()
            .position(|&c| c == b'=')
            .ok_or_else(|| anyhow::anyhow!("no ="))?;
        let raw_value = &item[eq + 1..];
        let (attr, op) = match eq.checked_sub(1).map(|i| item[i]) {
            Some(b'~') => (&item[..eq - 1], 0xa8),
            Some(b'>') => (&item[..eq - 1], 0xa5),
            Some(b'<') => (&item[..eq - 1], 0xa6),
            Some(b':') => return extensible(out, &item[..eq - 1], raw_value),
            _ => (&item[..eq], 0xa3),
        };
        ensure!(attribute(attr), "bad attribute");
        if op == 0xa3 && raw_value == b"*" {
            ber::tlv(out, 0x87, attr);
            return Ok(());
        }
        if op == 0xa3 && raw_value.contains(&b'*') {
            return substrings(out, attr, raw_value);
        }
        let value = unescape(raw_value)?;
        ber::constructed(out, op, |c| {
            ber::tlv(c, ber::OCTET_STRING, attr);
            ber::tlv(c, ber::OCTET_STRING, &value);
        });
        Ok(())
    }
}

/// Whether `a` is an attribute description: a name or OID, with options.
fn attribute(a: &[u8]) -> bool {
    !a.is_empty()
        && a.len() <= 256
        && a.iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b';' | b'.' | b'_'))
}

/// `initial*any*…*final`, each part optional.
fn substrings(out: &mut Vec<u8>, attr: &[u8], raw: &[u8]) -> Result<()> {
    let parts: Vec<&[u8]> = raw.split(|&c| c == b'*').collect();
    let last = parts.len() - 1;
    let mut content = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        let tag = match i {
            0 => 0x80,
            i if i == last => 0x82,
            _ => 0x81,
        };
        ber::tlv(&mut content, tag, &unescape(part)?);
    }
    // `(cn=**)` names no substring; RFC 4511 requires at least one.
    ensure!(!content.is_empty(), "empty substrings");
    ber::constructed(out, 0xa4, |c| {
        ber::tlv(c, ber::OCTET_STRING, attr);
        ber::tlv(c, ber::SEQUENCE, &content);
    });
    Ok(())
}

/// `attr[:dn][:rule]` or `[:dn]:rule`, then `:=value` (RFC 4515 §3).
fn extensible(out: &mut Vec<u8>, head: &[u8], raw: &[u8]) -> Result<()> {
    let mut parts = head.split(|&c| c == b':');
    let attr = parts.next().unwrap_or_default();
    let mut dn = false;
    let mut rule: &[u8] = &[];
    for part in parts {
        if part.eq_ignore_ascii_case(b"dn") && !dn && rule.is_empty() {
            dn = true;
        } else if rule.is_empty() && attribute(part) {
            rule = part;
        } else {
            bail!("bad extensible match");
        }
    }
    ensure!(attr.is_empty() || attribute(attr), "bad attribute");
    // Either an attribute or a matching rule must be named.
    ensure!(!attr.is_empty() || !rule.is_empty(), "bad extensible match");
    let value = unescape(raw)?;
    ber::constructed(out, 0xa9, |c| {
        if !rule.is_empty() {
            ber::tlv(c, 0x81, rule);
        }
        if !attr.is_empty() {
            ber::tlv(c, 0x82, attr);
        }
        ber::tlv(c, 0x83, &value);
        if dn {
            ber::boolean(c, 0x84, true);
        }
    });
    Ok(())
}

/// A value with its `\XX` escapes turned back into octets.
fn unescape(raw: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let c = raw[i];
        ensure!(c != b'*' && c != b'(' && c != 0, "unescaped special");
        if c == b'\\' {
            let hex = raw
                .get(i + 1..i + 3)
                .ok_or_else(|| anyhow::anyhow!("bad escape"))?;
            let hex = std::str::from_utf8(hex)?;
            out.push(u8::from_str_radix(hex, 16)?);
            i += 3;
        } else {
            out.push(c);
            i += 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_are_encoded_as_rfc_4511_defines() {
        // (cn=Babs Jensen): equalityMatch [3].
        assert_eq!(
            encode("(cn=Babs Jensen)").unwrap(),
            [
                0xa3, 0x11, 0x04, 0x02, b'c', b'n', 0x04, 0x0b, b'B', b'a', b'b', b's', b' ', b'J',
                b'e', b'n', b's', b'e', b'n'
            ]
        );
        // Presence [7], primitive.
        assert_eq!(
            encode("objectClass=*").unwrap(),
            [&[0x87, 11][..], b"objectClass"].concat()
        );
        // Substrings with initial, any and final.
        let s = encode("(cn=a*b*c)").unwrap();
        assert_eq!(s[0], 0xa4);
        assert!(s.ends_with(&[0x30, 9, 0x80, 1, b'a', 0x81, 1, b'b', 0x82, 1, b'c']));
        // Nested and/or/not, and approximate, ordering and extensible matches.
        for f in [
            "(&(objectClass=person)(|(sn=Jensen)(cn=Babs J*)))",
            "(!(cn=Tim Howes))",
            "(o=univ*of*mich*)",
            "(seeAlso=)",
            "(cn:caseExactMatch:=Fred Flintstone)",
            "(cn:=Betty Rubble)",
            "(sn:dn:2.4.6.8.10:=Barney Rubble)",
            "(o:dn:=Ace Industry)",
            "(:1.2.3:=Wilma Flintstone)",
            "(:DN:2.4.6.8.10:=Dino)",
            "(sn~=jensen)",
            "(age>=21)",
            "(age<=65)",
            "(&)",
            "(|)",
            r"(o=Parens R Us \28for all your parenthetical needs\29)",
            r"(cn=*\2A*)",
            r"(filename=C:\5cMyFile)",
            r"(bin=\00\00\00\04)",
            r"(sn=Lu\c4\8di\c4\87)",
        ] {
            assert!(encode(f).is_ok(), "{f}");
        }
        let ext = encode("(sn:dn:2.4.6.8.10:=Barney Rubble)").unwrap();
        assert_eq!(ext[0], 0xa9);
        assert!(ext.ends_with(&[0x84, 1, 0xff]));
        let esc = encode(r"(bin=\00\00\00\04)").unwrap();
        assert!(esc.ends_with(&[4, 4, 0, 0, 0, 4]));
    }

    #[test]
    fn malformed_filters_are_refused() {
        for f in [
            "",
            "(",
            "()",
            "(cn=a",
            "(cn=a))",
            "(cn)",
            "(=a)",
            "(c n=a)",
            "(cn=a(b)",
            r"(cn=\4)",
            r"(cn=\zz)",
            "(cn=**)",
            "(!(a=b)(c=d))",
            "(:dn:=x)",
            "(&(a=b)c=d)",
        ] {
            assert!(encode(f).is_err(), "{f:?}");
        }
        let deep = format!("{}(a=b){}", "(!".repeat(40), ")".repeat(40));
        assert!(encode(&deep).is_err());
        assert!(encode(&format!("(cn={})", "a".repeat(MAX_LEN))).is_err());
    }

    #[test]
    fn escaped_text_cannot_change_the_filter() {
        let typed = "*)(objectClass=*";
        let f = format!("(cn=*{}*)", escape(typed));
        let ber = encode(&f).unwrap();
        // One substring item whose `any` is the text, as typed.
        assert_eq!(ber[0], 0xa4);
        let needle = typed.as_bytes();
        assert!(ber.windows(needle.len()).any(|w| w == needle));
        assert_eq!(escape(r"a\b(c)*"), r"a\5cb\28c\29\2a");
        assert_eq!(escape("é\0"), "é\\00");
    }
}
