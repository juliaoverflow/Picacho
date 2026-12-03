//! Firebase Cloud Messaging's connection protocol (MCS: protocol buffers,
//! each a tag and a length, over TLS to `mtalk.google.com:5228`), as the
//! relay speaks it for Proton (`proton`): it logs in as a device with the
//! Android ID and security token the device's own FCM registration got, and
//! receives the data messages sent to that registration's token.
//!
//! Only what that needs: the login, heartbeats, data messages and their
//! acknowledgements (Chromium's `mcs_client.cc`; the same as the
//! `fcm_receiver_rs` crate the app uses, without its web-push decryption:
//! Proton's registrations are Android ones, whose data comes as fields).
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const HOST: &str = "mtalk.google.com";
pub const PORT: u16 = 5228;
const VERSION: u8 = 41;
pub const TAG_HEARTBEAT_PING: u8 = 0;
pub const TAG_HEARTBEAT_ACK: u8 = 1;
const TAG_LOGIN_REQUEST: u8 = 2;
pub const TAG_LOGIN_RESPONSE: u8 = 3;
pub const TAG_CLOSE: u8 = 4;
const TAG_IQ_STANZA: u8 = 7;
pub const TAG_DATA_MESSAGE: u8 = 8;
const SELECTIVE_ACK_EXTENSION: i64 = 12;
const STREAM_ACK_EXTENSION: i64 = 13;
/// The largest stanza read (data messages are at most 4 KiB of data).
const MAX_STANZA: usize = 64 * 1024;

/// A device's FCM credentials (from its check-in).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Credentials {
    pub android_id: u64,
    pub security_token: u64,
}

fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn put_key(out: &mut Vec<u8>, field: u32, wire: u8) {
    put_varint(out, (u64::from(field) << 3) | u64::from(wire));
}

fn put_bytes(out: &mut Vec<u8>, field: u32, bytes: &[u8]) {
    put_key(out, field, 2);
    put_varint(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

fn put_int(out: &mut Vec<u8>, field: u32, v: i64) {
    put_key(out, field, 0);
    put_varint(out, v as u64);
}

/// One field of a message: its number, and its value (a varint, or bytes).
#[derive(Debug, PartialEq, Eq)]
pub enum Value<'a> {
    Int(u64),
    Bytes(&'a [u8]),
}

fn varint(data: &[u8], at: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let b = *data.get(*at)?;
        *at += 1;
        v |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

/// A message's fields, in order; `None` if it's malformed.
pub fn fields(data: &[u8]) -> Option<Vec<(u32, Value<'_>)>> {
    let mut at = 0;
    let mut out = Vec::new();
    while at < data.len() {
        let key = varint(data, &mut at)?;
        let field = u32::try_from(key >> 3).ok()?;
        let value = match key & 7 {
            0 => Value::Int(varint(data, &mut at)?),
            1 => {
                let end = at.checked_add(8)?;
                let bytes = data.get(at..end)?;
                at = end;
                Value::Int(u64::from_le_bytes(bytes.try_into().ok()?))
            }
            2 => {
                let len = usize::try_from(varint(data, &mut at)?).ok()?;
                let end = at.checked_add(len)?;
                let bytes = data.get(at..end)?;
                at = end;
                Value::Bytes(bytes)
            }
            5 => {
                at = at.checked_add(4)?;
                if at > data.len() {
                    return None;
                }
                Value::Int(0)
            }
            _ => return None,
        };
        out.push((field, value));
    }
    Some(out)
}

fn frame(tag: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    put_varint(&mut out, payload.len() as u64);
    out.extend_from_slice(payload);
    out
}

/// The login: the protocol's version, then the login request, naming the
/// messages received but not yet confirmed (`received`).
pub fn login(credentials: Credentials, received: &[String]) -> Vec<u8> {
    let id = credentials.android_id.to_string();
    let mut m = Vec::new();
    put_bytes(&mut m, 1, b"chrome-63.0.3234.0");
    put_bytes(&mut m, 2, b"mcs.android.com");
    put_bytes(&mut m, 3, id.as_bytes());
    put_bytes(&mut m, 4, id.as_bytes());
    put_bytes(&mut m, 5, credentials.security_token.to_string().as_bytes());
    put_bytes(
        &mut m,
        6,
        format!("android-{:x}", credentials.android_id).as_bytes(),
    );
    let mut setting = Vec::new();
    put_bytes(&mut setting, 1, b"new_vc");
    put_bytes(&mut setting, 2, b"1");
    put_bytes(&mut m, 8, &setting);
    for r in received {
        put_bytes(&mut m, 10, r.as_bytes());
    }
    put_int(&mut m, 12, 0); // adaptive heartbeat: off
    put_int(&mut m, 14, 1); // use_rmq2
    put_int(&mut m, 16, 2); // auth service: Android ID
    put_int(&mut m, 17, 1); // network type
    let mut out = vec![VERSION];
    out.extend_from_slice(&frame(TAG_LOGIN_REQUEST, &m));
    out
}

/// A heartbeat ping or its answer, acknowledging what was received.
pub fn heartbeat(tag: u8, last_received: i32) -> Vec<u8> {
    let mut m = Vec::new();
    put_int(&mut m, 2, i64::from(last_received));
    frame(tag, &m)
}

fn ack(extension: i64, data: &[u8], last_received: i32) -> Vec<u8> {
    let mut ext = Vec::new();
    put_int(&mut ext, 1, extension);
    put_bytes(&mut ext, 2, data);
    let mut m = Vec::new();
    put_int(&mut m, 2, 1); // type: set
    put_bytes(&mut m, 3, b"");
    put_bytes(&mut m, 7, &ext);
    put_int(&mut m, 10, i64::from(last_received));
    frame(TAG_IQ_STANZA, &m)
}

/// Everything received so far, acknowledged.
pub fn stream_ack(last_received: i32) -> Vec<u8> {
    ack(STREAM_ACK_EXTENSION, &[], last_received)
}

/// These messages acknowledged by name.
pub fn selective_ack(ids: &[String], last_received: i32) -> Vec<u8> {
    let mut m = Vec::new();
    for id in ids {
        put_bytes(&mut m, 1, id.as_bytes());
    }
    ack(SELECTIVE_ACK_EXTENSION, &m, last_received)
}

/// Why a login was refused, if it was.
pub fn login_refusal(response: &[u8]) -> Option<String> {
    let fields = fields(response)?;
    let error = fields.iter().find_map(|(f, v)| match (f, v) {
        (3, Value::Bytes(b)) => Some(*b),
        _ => None,
    })?;
    let error = self::fields(error)?;
    let code = error.iter().find_map(|(f, v)| match (f, v) {
        (1, Value::Int(c)) => Some(*c),
        _ => None,
    });
    let message = error.iter().find_map(|(f, v)| match (f, v) {
        (2, Value::Bytes(m)) => std::str::from_utf8(m).ok(),
        _ => None,
    });
    Some(format!(
        "{} {}",
        code.unwrap_or_default(),
        message.unwrap_or_default()
    ))
}

/// A data message.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DataMessage {
    pub persistent_id: Option<String>,
    /// Its data, as fields.
    pub data: Vec<(String, String)>,
    pub immediate_ack: bool,
}

pub fn data_message(payload: &[u8]) -> Option<DataMessage> {
    let mut m = DataMessage::default();
    for (field, value) in fields(payload)? {
        match (field, value) {
            (7, Value::Bytes(app_data)) => {
                let (mut key, mut val) = (None, None);
                for (f, v) in fields(app_data)? {
                    match (f, v) {
                        (1, Value::Bytes(k)) => key = Some(String::from_utf8(k.to_vec()).ok()?),
                        (2, Value::Bytes(v)) => val = Some(String::from_utf8(v.to_vec()).ok()?),
                        _ => {}
                    }
                }
                m.data.push((key?, val.unwrap_or_default()));
            }
            (9, Value::Bytes(id)) => m.persistent_id = Some(String::from_utf8(id.to_vec()).ok()?),
            (24, Value::Int(v)) => m.immediate_ack = v != 0,
            _ => {}
        }
    }
    Some(m)
}

/// A connection: the stanzas read from it, counted (each acknowledgement
/// names how many were received).
pub struct Connection<S> {
    stream: S,
    pub received: i32,
    versioned: bool,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Connection<S> {
    /// Logs in on `stream` (already connected, TLS and all).
    pub async fn login(
        mut stream: S,
        credentials: Credentials,
        received: &[String],
    ) -> std::io::Result<Self> {
        stream.write_all(&login(credentials, received)).await?;
        stream.flush().await?;
        Ok(Self {
            stream,
            received: 0,
            versioned: false,
        })
    }

    pub async fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.stream.write_all(bytes).await?;
        self.stream.flush().await
    }

    async fn byte(&mut self) -> std::io::Result<u8> {
        let mut b = [0u8; 1];
        self.stream.read_exact(&mut b).await?;
        Ok(b[0])
    }

    /// The next stanza (its tag and bytes), waiting at most `wait`
    /// (`Ok(None)` when nothing came). A heartbeat ping is answered here.
    pub async fn next(&mut self, wait: Duration) -> std::io::Result<Option<(u8, Vec<u8>)>> {
        let read = async {
            if !self.versioned {
                let version = self.byte().await?;
                if version < VERSION && version != 38 {
                    return Err(std::io::Error::other(format!("MCS version {version}")));
                }
                self.versioned = true;
            }
            let tag = self.byte().await?;
            let mut len = 0usize;
            for shift in (0..35).step_by(7) {
                let b = self.byte().await?;
                len |= usize::from(b & 0x7f) << shift;
                if b & 0x80 == 0 {
                    break;
                }
            }
            if len > MAX_STANZA {
                return Err(std::io::Error::other("an MCS stanza too large"));
            }
            let mut payload = vec![0u8; len];
            self.stream.read_exact(&mut payload).await?;
            Ok((tag, payload))
        };
        let Ok(stanza) = tokio::time::timeout(wait, read).await else {
            return Ok(None);
        };
        let (tag, payload) = stanza?;
        self.received = self.received.wrapping_add(1);
        if tag == TAG_HEARTBEAT_PING {
            let answer = heartbeat(TAG_HEARTBEAT_ACK, self.received);
            self.send(&answer).await?;
        }
        Ok(Some((tag, payload)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_login_names_the_device() {
        let bytes = login(
            Credentials {
                android_id: 0x1234,
                security_token: 99,
            },
            &["p1".into()],
        );
        assert_eq!(bytes[0], VERSION);
        assert_eq!(bytes[1], TAG_LOGIN_REQUEST);
        let mut at = 2;
        let len = varint(&bytes, &mut at).unwrap() as usize;
        let fields = fields(&bytes[at..at + len]).unwrap();
        let text = |n: u32| {
            fields
                .iter()
                .find_map(|(f, v)| match (f, v) {
                    (f, Value::Bytes(b)) if *f == n => Some(String::from_utf8(b.to_vec()).unwrap()),
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(text(3), "4660");
        assert_eq!(text(5), "99");
        assert_eq!(text(6), "android-1234");
        assert_eq!(text(10), "p1");
    }

    #[test]
    fn data_messages_and_refusals_are_read() {
        let mut app = Vec::new();
        put_bytes(&mut app, 1, b"UID");
        put_bytes(&mut app, 2, b"session");
        let mut m = Vec::new();
        put_bytes(&mut m, 3, b"from");
        put_bytes(&mut m, 7, &app);
        put_bytes(&mut m, 9, b"0:pid");
        put_int(&mut m, 24, 1);
        let read = data_message(&m).unwrap();
        assert_eq!(read.persistent_id.as_deref(), Some("0:pid"));
        assert_eq!(read.data, vec![("UID".to_owned(), "session".to_owned())]);
        assert!(read.immediate_ack);
        assert_eq!(data_message(&[0xff]), None);
        let mut error = Vec::new();
        put_int(&mut error, 1, 401);
        put_bytes(&mut error, 2, b"bad token");
        let mut response = Vec::new();
        put_bytes(&mut response, 1, b"id");
        put_bytes(&mut response, 3, &error);
        assert_eq!(login_refusal(&response).as_deref(), Some("401 bad token"));
        let mut fine = Vec::new();
        put_bytes(&mut fine, 1, b"id");
        assert_eq!(login_refusal(&fine), None);
    }

    #[tokio::test]
    async fn stanzas_are_read_and_pings_answered() {
        let (client, mut server) = tokio::io::duplex(4096);
        let mut c = Connection::login(
            client,
            Credentials {
                android_id: 1,
                security_token: 2,
            },
            &[],
        )
        .await
        .unwrap();
        let expected = login(
            Credentials {
                android_id: 1,
                security_token: 2,
            },
            &[],
        );
        let mut sent_login = vec![0u8; expected.len()];
        server.read_exact(&mut sent_login).await.unwrap();
        assert_eq!(sent_login, expected);
        let mut sent = vec![VERSION];
        sent.extend_from_slice(&frame(TAG_LOGIN_RESPONSE, b""));
        sent.extend_from_slice(&frame(TAG_HEARTBEAT_PING, b""));
        server.write_all(&sent).await.unwrap();
        let wait = Duration::from_secs(5);
        assert_eq!(c.next(wait).await.unwrap().unwrap().0, TAG_LOGIN_RESPONSE);
        assert_eq!(c.next(wait).await.unwrap().unwrap().0, TAG_HEARTBEAT_PING);
        // The ping's answer, acknowledging both.
        let mut answer = [0u8; 16];
        let n = server.read(&mut answer).await.unwrap();
        assert_eq!(&answer[..n], &heartbeat(TAG_HEARTBEAT_ACK, 2)[..]);
        assert_eq!(
            c.next(Duration::from_millis(10)).await.unwrap(),
            None,
            "nothing came"
        );
    }
}
