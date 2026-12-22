//! The headers a listing asks for (`LIST_PROPERTIES`), read by name.
use super::Email;
use serde::Deserialize;

/// What a listing asks beside `LIST_PROPERTIES`: what the sender says of
/// the message, and the list it came through, by which Author is shown.
/// Raw (RFC 8621 §4.1.2.1), as every header may be asked for, and every
/// instance of those that are ignored or noted where repeated.
pub(super) const SENDER_PROPERTIES: &[&str] = &[
    // As UTC (`asDate`, §4.1.2.6).
    "header:Expires:asDate",
    "header:List-Id:asRaw",
    "header:Author:asRaw:all",
    "header:SIO-Label:asRaw:all",
    "header:Message-Context:asRaw:all",
];

/// `SENDER_PROPERTIES` as they come.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct SenderFields {
    #[serde(default, rename = "header:Expires:asDate")]
    pub expires: Option<String>,
    #[serde(default, rename = "header:List-Id:asRaw")]
    pub list_id: Option<String>,
    #[serde(default, rename = "header:Author:asRaw:all")]
    pub author: Option<Vec<String>>,
    #[serde(default, rename = "header:SIO-Label:asRaw:all")]
    pub security_label: Option<Vec<String>>,
    #[serde(default, rename = "header:Message-Context:asRaw:all")]
    pub context: Option<Vec<String>>,
}

impl Email {
    /// A priority header asked for in a listing, by name; empty where the
    /// message has none.
    pub fn priority_header(&self, name: &str) -> String {
        let value = match name.to_ascii_lowercase().as_str() {
            "x-priority" => &self.x_priority,
            "importance" => &self.importance,
            "priority" => &self.priority,
            "x-msmail-priority" => &self.x_msmail_priority,
            "mt-priority" => &self.mt_priority,
            _ => &None,
        };
        value.clone().unwrap_or_default()
    }
    /// The first (topmost) instance of a spam filter's header asked for
    /// in a listing, by name.
    pub fn spam_header(&self, name: &str) -> Option<String> {
        let all = match name.to_ascii_lowercase().as_str() {
            "x-spam-status" => &self.x_spam_status,
            "x-spam-flag" => &self.x_spam_flag,
            "x-spam-score" => &self.x_spam_score,
            "x-spamd-result" => &self.x_spamd_result,
            "x-rspamd-score" => &self.x_rspamd_score,
            "x-spam" => &self.x_spam,
            _ => return None,
        };
        all.as_ref()?.first().cloned()
    }
    /// When it loses its validity (Expires, RFC 10080), in Unix seconds;
    /// 0 where it doesn't say, or the server couldn't read the date.
    pub fn expires_at(&self) -> i64 {
        self.sender_fields
            .expires
            .as_deref()
            .and_then(super::timestamp)
            .unwrap_or(0)
            .max(0)
    }
    /// Sets on `mail` what its sender says of it (`mime::sender_fields`),
    /// and the list it came through.
    pub fn set_sender_fields(&self, mail: &mut crate::manage::model::Mail) {
        let said = &self.sender_fields;
        mail.set_expires(self.expires_at());
        mail.set_list_id(crate::manage::list_headers::list_id(
            said.list_id.as_deref().unwrap_or_default(),
        ));
        crate::sync::mime::sender_fields::set(mail, &|name| {
            let values = match name {
                crate::manage::author::HEADER => &said.author,
                crate::manage::security_label::HEADER => &said.security_label,
                crate::manage::message_context::HEADER => &said.context,
                _ => &None,
            };
            values
                .iter()
                .flatten()
                .map(|v| v.clone().into_bytes())
                .collect()
        });
    }
}
