//! What a push sender's request says of its message (RFC 8030 §5): how
//! long it may wait (TTL), how urgent it is, the topic that replaces an
//! earlier one still waiting, and how its body is encoded (RFC 8291's
//! `aes128gcm`, encrypted to the device: the relay reads none of it).

/// RFC 8030 §7.2: a push service must accept bodies of at least 4096 bytes.
pub const MAX_BODY: usize = 4096;
/// How long a message without a TTL may wait, and the longest any may.
pub const DEFAULT_TTL: u32 = 24 * 3600;
pub const MAX_TTL: u32 = 28 * 24 * 3600;

/// RFC 8030 §5.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Urgency {
    VeryLow,
    Low,
    Normal,
    High,
}

/// A push request's message, as its headers describe it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Seconds it may wait for the device, capped at `MAX_TTL`.
    pub ttl: u32,
    pub urgency: Urgency,
    /// RFC 8030 §5.4: a later message with the topic replaces this one.
    pub topic: Option<String>,
}

/// Reads a push request's headers; `body_len` is its body's length. An
/// error is the reason for 400 (or 415 for an encoding).
pub fn read(
    ttl: Option<&str>,
    urgency: Option<&str>,
    topic: Option<&str>,
    encoding: Option<&str>,
    body_len: usize,
) -> Result<Message, (u16, &'static str)> {
    let ttl = match ttl.map(str::trim) {
        // RFC 8030 §5.2 asks senders for it; one that leaves it out still
        // has its message delivered, with a day to wait.
        None | Some("") => DEFAULT_TTL,
        Some(t) if t.len() <= 10 && t.bytes().all(|b| b.is_ascii_digit()) => t
            .parse::<u64>()
            .map_or(MAX_TTL, |t| t.min(u64::from(MAX_TTL)) as u32),
        Some(_) => return Err((400, "TTL must be a number of seconds")),
    };
    let urgency = match urgency.map(|u| u.trim().to_ascii_lowercase()).as_deref() {
        None | Some("") | Some("normal") => Urgency::Normal,
        Some("very-low") => Urgency::VeryLow,
        Some("low") => Urgency::Low,
        Some("high") => Urgency::High,
        Some(_) => return Err((400, "Urgency must be very-low, low, normal or high")),
    };
    let topic = match topic.map(str::trim) {
        None | Some("") => None,
        // RFC 8030 §5.4: at most 32 characters of base64url.
        Some(t)
            if t.len() <= 32
                && t.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') =>
        {
            Some(t.to_owned())
        }
        Some(_) => return Err((400, "Topic must be at most 32 base64url characters")),
    };
    if body_len > 0 {
        // RFC 8291: the only encoding a subscription with keys takes.
        match encoding.map(|e| e.trim().to_ascii_lowercase()).as_deref() {
            Some("aes128gcm") => {}
            _ => return Err((415, "the body must be encrypted with aes128gcm (RFC 8291)")),
        }
        // A record header (RFC 8188 §2.1: salt, record size, key id length)
        // and a tag at least.
        if body_len < 16 + 4 + 1 + 16 {
            return Err((400, "the body is too short to be an aes128gcm message"));
        }
    }
    Ok(Message {
        ttl,
        urgency,
        topic,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_are_read() {
        let m = read(
            Some("60"),
            Some("high"),
            Some("mail"),
            Some("aes128gcm"),
            100,
        )
        .unwrap();
        assert_eq!(
            m,
            Message {
                ttl: 60,
                urgency: Urgency::High,
                topic: Some("mail".into())
            }
        );
        let m = read(None, None, None, None, 0).unwrap();
        assert_eq!(m.ttl, DEFAULT_TTL);
        assert_eq!(m.urgency, Urgency::Normal);
        assert_eq!(
            read(Some("9999999999"), None, None, None, 0).unwrap().ttl,
            MAX_TTL
        );
        assert_eq!(
            read(Some("0"), Some("VERY-LOW"), None, None, 0)
                .unwrap()
                .urgency,
            Urgency::VeryLow
        );
    }

    #[test]
    fn bad_headers_are_refused() {
        assert_eq!(read(Some("-1"), None, None, None, 0).unwrap_err().0, 400);
        assert_eq!(
            read(Some("12345678901"), None, None, None, 0)
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(
            read(None, Some("urgent"), None, None, 0).unwrap_err().0,
            400
        );
        assert_eq!(
            read(None, None, Some(&"a".repeat(33)), None, 0)
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(read(None, None, Some("a b"), None, 0).unwrap_err().0, 400);
        assert_eq!(read(None, None, None, None, 100).unwrap_err().0, 415);
        assert_eq!(
            read(None, None, None, Some("aesgcm"), 100).unwrap_err().0,
            415
        );
        assert_eq!(
            read(None, None, None, Some("aes128gcm"), 10).unwrap_err().0,
            400
        );
    }
}
