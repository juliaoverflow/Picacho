//! The headers a listing asks for (`LIST_PROPERTIES`), read by name.
use super::Email;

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
        self.expires
            .as_deref()
            .and_then(super::timestamp)
            .unwrap_or(0)
            .max(0)
    }
}
