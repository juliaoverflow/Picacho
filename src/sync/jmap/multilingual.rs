//! Multilingual mail (RFC 8255) as a JMAP server describes it
//! (`bodyStructure`, RFC 8621 §4.1.4): read apart from its attachments
//! ahead of time, it's noticed here and read whole instead, to be shown in
//! the person's language (`text_only_row`).
use serde_json::Value;

/// The languages of the multipart/multilingual (RFC 8255) in a message's
/// `bodyStructure`, a few levels in at most: each tagged part's first
/// language, in order. Empty where it has none.
pub(super) fn languages(structure: &Value) -> Vec<String> {
    /// The most levels and parts looked through.
    const MOST_DEPTH: usize = 4;
    const MOST_PARTS: usize = 64;
    fn walk(part: &Value, depth: usize) -> Option<Vec<String>> {
        let parts = part["subParts"].as_array()?;
        if part["type"]
            .as_str()
            .is_some_and(|t| t.eq_ignore_ascii_case("multipart/multilingual"))
        {
            return Some(
                parts
                    .iter()
                    .take(MOST_PARTS)
                    .filter_map(|p| p["language"].as_array()?.first()?.as_str())
                    .filter(|t| !t.is_empty() && t.len() <= 64)
                    .map(str::to_owned)
                    .collect(),
            );
        }
        if depth >= MOST_DEPTH {
            return None;
        }
        parts
            .iter()
            .take(MOST_PARTS)
            .find_map(|p| walk(p, depth + 1))
    }
    walk(structure, 0).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_multilingual_structure_gives_its_languages() {
        let part = |language: Option<&str>| json!({"type": "message/rfc822", "language": language.map(|l| vec![l])});
        let multilingual = json!({"type": "multipart/multilingual", "subParts": [
            {"type": "text/plain", "language": null},
            part(Some("en-GB")),
            part(Some("es")),
            part(Some("zxx")),
        ]});
        assert_eq!(languages(&multilingual), ["en-GB", "es", "zxx"]);
        // Under a list's footer.
        let mixed = json!({"type": "multipart/mixed", "subParts": [
            multilingual,
            {"type": "text/plain"},
        ]});
        assert_eq!(languages(&mixed), ["en-GB", "es", "zxx"]);
        let plain = json!({"type": "multipart/mixed", "subParts": [part(Some("en"))]});
        assert!(languages(&plain).is_empty());
        assert!(languages(&json!({"type": "text/plain"})).is_empty());
    }
}
