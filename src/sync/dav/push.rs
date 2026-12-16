//! WebDAV Push (draft-bitfire-webdav-push): a collection that offers Web
//! Push (`P:transports`) is subscribed to with a push resource (a push
//! distributor's endpoint) and this installation's Web Push keys (RFC
//! 8291) by a POST of `P:push-register`; the server answers with the
//! registration's URL (`Location`), removed with DELETE, and pushes a
//! `P:push-message` naming the collection's `P:topic` when it changes.
use super::{Client, DAV, parse, same_site, xml_escape};
use anyhow::{Context, Result, bail, ensure};

/// The draft's namespace.
pub const PUSH: &str = "https://bitfire.at/webdav-push";

/// The longest topic or VAPID key kept.
const MOST_TOPIC: usize = 256;
const MOST_KEY: usize = 512;
/// The largest answer to a registration read.
const MOST_ANSWER: u64 = 64 * 1024;

/// What a collection offers for push: its topic, and the server's VAPID
/// key (RFC 8292) where it signs its pushes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PushSupport {
    pub topic: String,
    pub vapid: Option<String>,
}

/// A subscription made on the server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registration {
    /// Where it is (removed with DELETE).
    pub url: String,
    /// When the server lets it expire (Unix seconds); 0 where it didn't
    /// say.
    pub expires: i64,
}

/// A push resource to subscribe, with the keys pushes are encrypted to.
pub struct Subscriber<'a> {
    pub endpoint: &'a str,
    /// The P-256 public key and the auth secret, base64url (RFC 8291).
    pub p256dh: &'a str,
    pub auth: &'a str,
}

/// What a push said: the topic of the collection that changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushMessage {
    pub topic: String,
    /// The collection's new sync token, where the server sent it.
    pub sync_token: Option<String>,
}

fn in_ns(node: &roxmltree::Node, ns: &str, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name && node.tag_name().namespace() == Some(ns)
}

/// Whether `text` is base64url only, as topics and keys are.
fn base64url(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'='))
}

/// A collection's push support in a PROPFIND answer: Web Push among its
/// transports and a topic; `None` otherwise.
pub(crate) fn parse_support(text: &str) -> Result<Option<PushSupport>> {
    let doc = parse(text)?;
    let ok = |n: &roxmltree::Node| !super::failed_propstat(*n);
    let Some(topic) = doc
        .descendants()
        .find(|n| in_ns(n, PUSH, "topic") && ok(n))
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|t| t.len() <= MOST_TOPIC && !t.is_empty() && !t.chars().any(char::is_control))
    else {
        return Ok(None);
    };
    let Some(web_push) = doc
        .descendants()
        .filter(|n| in_ns(n, PUSH, "transports") && ok(n))
        .flat_map(|t| t.children())
        .find(|c| in_ns(c, PUSH, "web-push"))
    else {
        return Ok(None);
    };
    let vapid = web_push
        .children()
        .filter(|c| in_ns(c, PUSH, "vapid-public-key"))
        .filter(|c| c.attribute("type").is_none_or(|t| t == "p256ecdsa"))
        .filter_map(|c| c.text())
        .map(str::trim)
        .find(|k| k.len() <= MOST_KEY && base64url(k))
        .map(str::to_owned);
    Ok(Some(PushSupport {
        topic: topic.to_owned(),
        vapid,
    }))
}

/// The registration request (§4): Web Push to `s`, pushed for changes to
/// members (depth 1) and to the collection's own properties, until
/// `expires`.
pub(crate) fn register_body(s: &Subscriber, expires: i64) -> String {
    let until = chrono::DateTime::from_timestamp(expires, 0)
        .unwrap_or_default()
        .format("%a, %d %b %Y %H:%M:%S GMT");
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><P:push-register xmlns:D=\"DAV:\" xmlns:P=\"{PUSH}\"><P:subscription><P:web-push-subscription><P:push-resource>{}</P:push-resource><P:content-encoding>aes128gcm</P:content-encoding><P:subscription-public-key type=\"p256dh\">{}</P:subscription-public-key><P:auth-secret>{}</P:auth-secret></P:web-push-subscription></P:subscription><P:trigger><P:content-update><D:depth>1</D:depth></P:content-update><P:property-update><D:depth>0</D:depth></P:property-update></P:trigger><P:expires>{until}</P:expires></P:push-register>",
        xml_escape(s.endpoint),
        xml_escape(s.p256dh),
        xml_escape(s.auth)
    )
}

/// A push's message (decrypted): the collection's topic.
pub fn read_message(plain: &[u8]) -> Result<PushMessage> {
    let text = std::str::from_utf8(plain).context(t!("sync-dav-push-the-push-couldnt-be-read"))?;
    let doc = roxmltree::Document::parse_with_options(
        text,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 1000,
            ..Default::default()
        },
    )
    .context(t!("sync-dav-push-the-push-couldnt-be-read"))?;
    let root = doc.root_element();
    ensure!(
        in_ns(&root, PUSH, "push-message"),
        t!("sync-dav-push-the-push-couldnt-be-read")
    );
    let topic = root
        .children()
        .find(|c| in_ns(c, PUSH, "topic"))
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|t| !t.is_empty() && t.len() <= MOST_TOPIC)
        .context(t!("sync-dav-push-the-push-couldnt-be-read"))?;
    let sync_token = root
        .descendants()
        .find(|n| in_ns(n, DAV, "sync-token"))
        .and_then(|n| n.text())
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty() && t.len() <= 1024);
    Ok(PushMessage {
        topic: topic.to_owned(),
        sync_token,
    })
}

impl Client {
    /// Whether collection `url` offers Web Push, and its topic.
    pub fn push_support(&self, url: &url::Url) -> Result<Option<PushSupport>> {
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><D:propfind xmlns:D=\"DAV:\" xmlns:P=\"{PUSH}\"><D:prop><P:transports/><P:topic/></D:prop></D:propfind>"
        );
        parse_support(&self.xml("PROPFIND", url, "0", &body)?)
    }

    /// Subscribes `s` to changes in collection `url` until `expires` (the
    /// server may say another time). Registering the same push resource
    /// again renews it (§4.2).
    pub fn push_register(
        &self,
        url: &url::Url,
        s: &Subscriber,
        expires: i64,
    ) -> Result<Registration> {
        let response = self.send(
            "POST",
            url,
            &[("Content-Type", "application/xml; charset=utf-8")],
            register_body(s, expires),
        )?;
        let headers = response.headers().clone();
        // The body only says why it failed; a success's is read and let go.
        let _ = super::body_text_within(response, MOST_ANSWER);
        let Some(location) = headers
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
        else {
            bail!(t!("sync-dav-push-the-server-didnt-subscribe"));
        };
        let at = url
            .join(location.trim())
            .context(t!("sync-dav-push-the-server-didnt-subscribe"))?;
        // Removing it signs in there: on the collection's own site alone.
        ensure!(
            same_site(&at, url),
            t!("sync-dav-push-the-server-didnt-subscribe")
        );
        let expires = headers
            .get(reqwest::header::EXPIRES)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| chrono::DateTime::parse_from_rfc2822(v.trim()).ok())
            .map(|t| t.timestamp())
            .unwrap_or(0);
        Ok(Registration {
            url: at.to_string(),
            expires,
        })
    }

    /// Removes a registration (`Registration::url`) made on collection
    /// `collection`'s server. One the server forgot already is gone.
    pub fn push_unregister(&self, registration: &str, collection: &url::Url) -> Result<()> {
        let at = url::Url::parse(registration)?;
        ensure!(
            same_site(&at, collection),
            t!("sync-dav-push-the-server-didnt-subscribe")
        );
        match self.send("DELETE", &at, &[], String::new()) {
            Ok(_) => Ok(()),
            Err(e) if e.is::<super::NotFound>() => Ok(()),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
#[path = "push_tests.rs"]
mod tests;
