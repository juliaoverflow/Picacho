//! Messages made from their parts (RFC 8621 §4.6: Email/set `create` with
//! `bodyStructure` and `bodyValues`) rather than uploaded whole and
//! imported: the server writes the MIME, its text parts' encodings and
//! boundaries, from the headers, texts and attachments (uploaded as blobs
//! of their own) read out of the message Picacho built.
//!
//! Only what can be said that way exactly goes so. A signed or encrypted
//! message (whose bytes must arrive as they were signed), a part whose
//! Content-Type has parameters the properties can't carry (an invitation's
//! `method`, `multipart/related`'s `type`), headers that aren't UTF-8, and
//! messages nested deeper or with more parts than the bounds below go up
//! whole (`plan` gives `None`).
use super::*;

/// The most parts a message is made from part by part.
const MAX_PARTS: usize = 64;
/// The deepest multipart nesting made part by part.
const MAX_DEPTH: usize = 8;
/// The most header fields of one part or the message carried over.
const MAX_HEADERS: usize = 200;

/// Content types whose bytes must reach the server as they are.
const KEPT_WHOLE: &[&str] = &[
    "multipart/signed",
    "multipart/encrypted",
    "multipart/report",
    "application/pkcs7-mime",
    "application/x-pkcs7-mime",
    "application/pkcs7-signature",
    "application/x-pkcs7-signature",
    "application/pgp-encrypted",
    "application/pgp-signature",
];

/// What a part's own properties say of its headers (RFC 8621 §4.1.4):
/// these aren't also given as `header:` properties.
const PART_FIELDS: &[&str] = &[
    "content-type",
    "content-disposition",
    "content-id",
    "content-language",
    "content-location",
    "content-transfer-encoding",
];

/// A message as parts, ready to be made on the server.
#[derive(Debug, PartialEq)]
pub(super) struct Planned {
    /// The message's header fields, by name as first written: their raw
    /// values (RFC 8621 §4.1.2.1), each occurrence in order.
    headers: Vec<(String, Vec<String>)>,
    root: Part,
}

#[derive(Debug, PartialEq)]
struct Part {
    kind: String,
    headers: Vec<(String, Vec<String>)>,
    name: Option<String>,
    disposition: Option<String>,
    cid: Option<String>,
    language: Option<Vec<String>>,
    location: Option<String>,
    body: Body,
}

#[derive(Debug, PartialEq)]
enum Body {
    /// Text the server encodes (`partId` and `bodyValues`).
    Text(String),
    /// Bytes uploaded as a blob, with their charset where text.
    Blob(Vec<u8>, Option<String>),
    Multi(Vec<Part>),
}

/// The message `raw` as parts, where it can be made from them exactly.
pub(super) fn plan(raw: &[u8]) -> Option<Planned> {
    let parsed = mailparse::parse_mail(raw).ok()?;
    let mut count = 0;
    let headers = fields(&parsed.headers, Whose::Message)?;
    let root = part(&parsed, 0, &mut count)?;
    Some(Planned { headers, root })
}

/// Whose header fields are read (RFC 8621 §4.6): the message's own (no
/// Content-*), the outermost part's (only Content-*: the rest are the
/// message's), or an inner part's.
#[derive(Clone, Copy, PartialEq)]
enum Whose {
    Message,
    Root,
    Inner,
}

/// Header fields as `header:` properties take them, grouped by name
/// case-insensitively; none a part's own property says.
fn fields(headers: &[mailparse::MailHeader], whose: Whose) -> Option<Vec<(String, Vec<String>)>> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    if headers.len() > MAX_HEADERS {
        return None;
    }
    for h in headers {
        let key = h.get_key();
        let lower = key.to_ascii_lowercase();
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic() && b != b':') {
            return None;
        }
        if lower == "mime-version" || PART_FIELDS.contains(&lower.as_str()) {
            continue;
        }
        let content = lower.starts_with("content-");
        if (whose == Whose::Message && content) || (whose == Whose::Root && !content) {
            continue;
        }
        let value = std::str::from_utf8(h.get_value_raw()).ok()?;
        if value.contains('\0') {
            return None;
        }
        // Folded lines keep their CRLF and leading white space.
        let value = format!(" {}", value.replace("\r\n", "\n").replace('\n', "\r\n"));
        match out.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(&key)) {
            Some((_, values)) => values.push(value),
            None => out.push((key, vec![value])),
        }
    }
    Some(out)
}

/// One part (and those inside it), or `None` where it can't be made from
/// parts exactly.
fn part(p: &mailparse::ParsedMail, depth: usize, count: &mut usize) -> Option<Part> {
    use mailparse::MailHeaderMap;
    *count += 1;
    if depth > MAX_DEPTH || *count > MAX_PARTS {
        return None;
    }
    let kind = p.ctype.mimetype.to_ascii_lowercase();
    if KEPT_WHOLE.contains(&kind.as_str()) || !kind.contains('/') {
        return None;
    }
    let multipart = kind.starts_with("multipart/");
    // Parameters the part's properties can't carry: kept only whole.
    let allowed: &[&str] = if multipart {
        &["boundary", "charset"]
    } else if kind.starts_with("text/") {
        &["charset", "name", "format", "delsp"]
    } else {
        &["name", "charset"]
    };
    if p.ctype
        .params
        .keys()
        .any(|k| !allowed.contains(&k.as_str()))
    {
        return None;
    }
    let has = |name: &str| p.headers.get_first_header(name).is_some();
    let disposition =
        has("Content-Disposition").then(|| match p.get_content_disposition().disposition {
            mailparse::DispositionType::Attachment => "attachment".to_owned(),
            mailparse::DispositionType::Inline => "inline".to_owned(),
            mailparse::DispositionType::FormData => "form-data".to_owned(),
            mailparse::DispositionType::Extension(e) => e,
        });
    let name = p
        .get_content_disposition()
        .params
        .get("filename")
        .or(p.ctype.params.get("name"))
        .cloned();
    let value = |name: &str| {
        p.headers
            .get_first_value(name)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    };
    let body = if multipart {
        if p.subparts.is_empty() {
            return None;
        }
        Body::Multi(
            p.subparts
                .iter()
                .map(|s| part(s, depth + 1, count))
                .collect::<Option<Vec<_>>>()?,
        )
    } else if (kind == "text/plain" || kind == "text/html")
        && disposition.as_deref() != Some("attachment")
    {
        let text = p.get_body().ok()?;
        let flowed = p
            .ctype
            .params
            .get("format")
            .is_some_and(|f| f.eq_ignore_ascii_case("flowed"));
        let delsp = p
            .ctype
            .params
            .get("delsp")
            .is_some_and(|d| d.eq_ignore_ascii_case("yes"));
        Body::Text(if flowed && kind == "text/plain" {
            unflow(&text, delsp)
        } else {
            text
        })
    } else {
        if p.ctype.params.contains_key("format") || p.ctype.params.contains_key("delsp") {
            return None;
        }
        let charset = kind
            .starts_with("text/")
            .then(|| p.ctype.params.get("charset").cloned())
            .flatten();
        Body::Blob(p.get_body_raw().ok()?, charset)
    };
    Some(Part {
        kind,
        headers: fields(
            &p.headers,
            if depth == 0 {
                Whose::Root
            } else {
                Whose::Inner
            },
        )?,
        name,
        disposition,
        cid: value("Content-ID").map(|c| c.trim_matches(['<', '>']).to_owned()),
        language: value("Content-Language").map(|l| {
            l.split(',')
                .map(|t| t.trim().to_owned())
                .filter(|t| !t.is_empty())
                .collect()
        }),
        location: value("Content-Location"),
        body,
    })
}

/// Text sent as format=flowed (RFC 3676) as the paragraphs it says: soft
/// line breaks joined, space-stuffing taken off, quoted lines kept at
/// their depth. The server writes it out again in lines of its own.
pub(super) fn unflow(text: &str, delsp: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut paragraph = String::new();
    let mut at: Option<usize> = None;
    let finish = |out: &mut String, paragraph: &mut String, depth: usize| {
        if depth > 0 {
            out.push_str(&">".repeat(depth));
            out.push(' ');
        }
        out.push_str(paragraph);
        out.push('\n');
        paragraph.clear();
    };
    let text = text.strip_suffix('\n').unwrap_or(text);
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let depth = line.bytes().take_while(|b| *b == b'>').count();
        let content = &line[depth..];
        let content = content.strip_prefix(' ').unwrap_or(content);
        // A line at another depth ends the paragraph before it.
        if let Some(d) = at.filter(|d| *d != depth) {
            finish(&mut out, &mut paragraph, d);
        }
        at = Some(depth);
        let soft = content.ends_with(' ') && content != "-- ";
        if soft {
            paragraph.push_str(if delsp {
                &content[..content.len() - 1]
            } else {
                content
            });
        } else {
            paragraph.push_str(content);
            finish(&mut out, &mut paragraph, depth);
            at = None;
        }
    }
    if let Some(d) = at {
        finish(&mut out, &mut paragraph, d);
    }
    out
}

impl Planned {
    /// The Email/set `create` object (without `mailboxIds` and
    /// `keywords`), attachments uploaded with `upload` (their bytes and
    /// type: the blob id).
    pub(super) fn into_email(
        self,
        upload: &mut dyn FnMut(&[u8], &str) -> Result<String>,
    ) -> Result<Map<String, Value>> {
        let mut email = Map::new();
        put_headers(&mut email, self.headers);
        let mut values = Map::new();
        let root = part_json(self.root, upload, &mut values)?;
        email.insert("bodyStructure".into(), root);
        email.insert("bodyValues".into(), Value::Object(values));
        Ok(email)
    }
}

fn put_headers(into: &mut Map<String, Value>, headers: Vec<(String, Vec<String>)>) {
    for (name, mut values) in headers {
        if values.len() == 1 {
            into.insert(format!("header:{name}:asRaw"), json!(values.remove(0)));
        } else {
            into.insert(format!("header:{name}:asRaw:all"), json!(values));
        }
    }
}

fn part_json(
    p: Part,
    upload: &mut dyn FnMut(&[u8], &str) -> Result<String>,
    values: &mut Map<String, Value>,
) -> Result<Value> {
    let mut out = Map::new();
    out.insert("type".into(), json!(p.kind));
    put_headers(&mut out, p.headers);
    for (key, value) in [
        ("name", p.name),
        ("disposition", p.disposition),
        ("cid", p.cid),
        ("location", p.location),
    ] {
        if let Some(v) = value {
            out.insert(key.into(), json!(v));
        }
    }
    if let Some(l) = p.language.filter(|l| !l.is_empty()) {
        out.insert("language".into(), json!(l));
    }
    match p.body {
        Body::Text(text) => {
            let id = (values.len() + 1).to_string();
            values.insert(id.clone(), json!({ "value": text }));
            out.insert("partId".into(), json!(id));
        }
        Body::Blob(bytes, charset) => {
            let blob = upload(&bytes, &p.kind)?;
            out.insert("blobId".into(), json!(blob));
            if let Some(c) = charset {
                out.insert("charset".into(), json!(c));
            }
        }
        Body::Multi(parts) => {
            let parts = parts
                .into_iter()
                .map(|s| part_json(s, upload, values))
                .collect::<Result<Vec<_>>>()?;
            out.insert("subParts".into(), Value::Array(parts));
        }
    }
    Ok(Value::Object(out))
}

/// Whether a refused creation from parts may go up whole instead: the
/// server took the parts' description amiss, not the message.
pub(super) fn retry_whole(e: &Value) -> bool {
    matches!(
        e["type"].as_str(),
        Some("invalidProperties" | "blobNotFound" | "invalidEmail")
    )
}

#[cfg(test)]
#[path = "structured_tests.rs"]
mod tests;
