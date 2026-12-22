//! A draft's choices kept in its copy on the server (`OPTIONS_HEADER`),
//! and the sender's own headers it is sent with.
use crate::manage::model::Draft;
use lettre::message::header;

/// One of the sender's own headers (checked by `custom_headers`): the
/// value is encoded (RFC 2047) and folded as lettre does for any header.
pub(super) fn custom_header(
    h: &crate::manage::custom_headers::CustomHeader,
) -> anyhow::Result<header::HeaderValue> {
    let name = header::HeaderName::new_from_ascii(h.name.clone())
        .map_err(|_| anyhow::anyhow!(t!("manage-custom-headers-name-invalid", name = h.name)))?;
    Ok(header::HeaderValue::new(name, h.value.clone()))
}

/// A draft's `OPTIONS_HEADER`: `read-receipt=yes; delivery-receipt=no;
/// headers=X-A, X-B; spelling=en_GB`, only what was chosen.
pub(super) fn draft_options(
    d: &Draft,
    headers: &[crate::manage::custom_headers::CustomHeader],
) -> String {
    let yes = |on: bool| if on { "yes" } else { "no" };
    let mut parts = Vec::new();
    if let Some(on) = d.read_receipt {
        parts.push(format!("read-receipt={}", yes(on)));
    }
    if let Some(on) = d.delivery_receipt {
        parts.push(format!("delivery-receipt={}", yes(on)));
    }
    if !headers.is_empty() {
        let names: Vec<&str> = headers.iter().map(|h| h.name.as_str()).collect();
        parts.push(format!("headers={}", names.join(", ")));
    }
    // Only a language tag (letters, digits, `_`, `-`) goes in the header.
    if crate::manage::spelling::valid_tag(&d.spell_language) {
        parts.push(format!("spelling={}", d.spell_language));
    }
    // The recipient rules' state (`compose_rules::DraftRules`).
    if let Some(rules) = d.rules {
        parts.push(format!("rules={}", rules.to_option()));
    }
    parts.join("; ")
}

/// The recipient rules' state a draft's `OPTIONS_HEADER` keeps, if any.
pub(crate) fn read_draft_rules(value: &str) -> Option<crate::manage::compose_rules::DraftRules> {
    value
        .split(';')
        .filter_map(|part| part.split_once('='))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case("rules"))
        .and_then(|(_, words)| crate::manage::compose_rules::DraftRules::from_option(words))
}

/// The spelling language a draft's `OPTIONS_HEADER` names, if one that
/// reads as a language tag; empty otherwise.
pub(crate) fn read_draft_spelling(value: &str) -> String {
    value
        .split(';')
        .filter_map(|part| part.split_once('='))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case("spelling"))
        .map(|(_, tag)| tag.trim())
        .filter(|tag| crate::manage::spelling::valid_tag(tag))
        .unwrap_or_default()
        .to_owned()
}

/// What a draft's `OPTIONS_HEADER` says: its read and delivery receipt
/// choices and the names of its own headers. Anything else is ignored.
pub(crate) fn read_draft_options(value: &str) -> (Option<bool>, Option<bool>, Vec<String>) {
    let (mut read, mut delivery, mut names) = (None, None, Vec::new());
    for part in value.split(';') {
        let Some((key, v)) = part.split_once('=') else {
            continue;
        };
        let v = v.trim();
        let choice = match v.to_ascii_lowercase().as_str() {
            "yes" => Some(true),
            "no" => Some(false),
            _ => None,
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "read-receipt" => read = choice,
            "delivery-receipt" => delivery = choice,
            "headers" => {
                names = v
                    .split(',')
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .take(crate::manage::custom_headers::MAX_HEADERS)
                    .map(str::to_owned)
                    .collect()
            }
            _ => {}
        }
    }
    (read, delivery, names)
}
