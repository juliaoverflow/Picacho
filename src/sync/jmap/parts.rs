//! A message's text and attachments read apart (`Session::parts`), for
//! mail too large to download whole or read ahead of time without its
//! attachments (`Prefetch::Text`).
use super::{Session, multilingual, usize_of};
use anyhow::{Context, Result};
use serde_json::json;

/// The body of a message too large to download whole.
#[derive(Debug, Default)]
pub struct Parts {
    pub text: String,
    pub html: String,
    /// (blob id, name, size, type).
    pub attachments: Vec<(String, String, usize, String)>,
    /// A multilingual message's languages (RFC 8255), each part's first
    /// tag, in its order; empty for any other message.
    pub languages: Vec<String>,
}

/// The strings of a list a server sent, or `None` where it sent none.
pub(super) fn strings(list: &serde_json::Value) -> Option<Vec<String>> {
    Some(
        list.as_array()?
            .iter()
            .take(64)
            .filter_map(|s| s.as_str().map(str::to_owned))
            .collect(),
    )
}

impl Session {
    /// The bodies of a message too large to download whole: its text and
    /// HTML parts' values, and its attachments' blobs.
    pub fn parts(&self, id: &str) -> Result<Parts> {
        let v = self.one(
            "Email/get",
            json!({
                "accountId": self.account_id,
                "ids": [id],
                "properties": ["id", "textBody", "htmlBody", "attachments", "bodyValues", "bodyStructure"],
                "fetchTextBodyValues": true,
                "fetchHTMLBodyValues": true,
                "maxBodyValueBytes": 4 * 1024 * 1024,
            }),
        )?;
        let e = v["list"]
            .get(0)
            .with_context(|| t!("sync-jmap-message-no-longer-exists-on-the"))?;
        let values = &e["bodyValues"];
        let joined = |key: &str, kind: &str| -> String {
            e[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| {
                    p["type"]
                        .as_str()
                        .is_some_and(|t| t.eq_ignore_ascii_case(kind))
                })
                .filter_map(|p| p["partId"].as_str())
                .filter_map(|part| values[part]["value"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        };
        Ok(Parts {
            languages: multilingual::languages(&e["bodyStructure"]),
            text: joined("textBody", "text/plain"),
            html: joined("htmlBody", "text/html"),
            attachments: e["attachments"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| {
                    Some((
                        p["blobId"].as_str()?.to_owned(),
                        p["name"].as_str().unwrap_or("attachment").to_owned(),
                        usize_of(&p["size"], 0),
                        p["type"]
                            .as_str()
                            .unwrap_or("application/octet-stream")
                            .to_owned(),
                    ))
                })
                .collect(),
        })
    }
}
