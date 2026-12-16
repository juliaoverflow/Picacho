//! Writing resources beyond a plain PUT: asking for the stored version
//! back (RFC 7240 `Prefer: return=representation`, RFC 8144 §3.2), letting
//! the server name a new member (RFC 5995 `add-member`), and the bindings
//! of RFC 5842 (BIND, UNBIND, REBIND), which move a resource between
//! collections without copying it.
use super::{Client, Forbidden, body_text, is, parse, responses, same_site, xml_escape};
use anyhow::{Context, Result, bail, ensure};

/// What a write left on the server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// Its ETag, and Schedule-Tag (RFC 6638 §3.2.10), where the server says.
    pub etag: String,
    pub schedule_tag: String,
    /// The resource as the server stored it, where it sent it back (RFC
    /// 7240 §4.2, `Preference-Applied: return=representation`): servers
    /// change what they store (a UID added, scheduling parameters, the
    /// attachments they keep), and this saves reading it again.
    pub stored: Option<String>,
    /// Where it is, where the server chose (RFC 5995: `Location`).
    pub href: Option<url::Url>,
}

/// Whether a response's `Preference-Applied` says the body is the
/// resource as stored (RFC 7240 §3).
fn representation_applied(response: &reqwest::blocking::Response) -> bool {
    response
        .headers()
        .get_all("Preference-Applied")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .any(|p| {
            p.trim()
                .split(';')
                .next()
                .is_some_and(|p| p.trim().eq_ignore_ascii_case("return=representation"))
        })
}

/// A response's media type, lowercase, without parameters.
fn media_type(response: &reqwest::blocking::Response) -> String {
    response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

impl Client {
    /// Writes a resource as `put_scheduled` does, asking for the stored
    /// version back (RFC 8144 §3.2): servers that honour it answer with
    /// the resource as kept, which `Written::stored` holds.
    pub fn put_written(
        &self,
        href: &url::Url,
        content_type: &str,
        etag: &str,
        schedule_tag: &str,
        data: String,
    ) -> Result<Written> {
        let mut headers = vec![
            ("Content-Type", content_type),
            ("Prefer", "return=representation"),
        ];
        if !schedule_tag.is_empty() {
            headers.push(("If-Schedule-Tag-Match", schedule_tag));
        } else if etag.is_empty() {
            headers.push(("If-None-Match", "*"));
        } else if !etag.starts_with("W/") {
            // A weak ETag never matches If-Match's strong comparison (RFC
            // 9110 §13.1.1): with one, the write goes without a condition.
            headers.push(("If-Match", etag));
        }
        let response = self.send("PUT", href, &headers, data)?;
        self.written(href, content_type, response)
    }

    /// What a PUT or POST answered: its tags, and the stored version where
    /// the server sent it.
    fn written(
        &self,
        href: &url::Url,
        content_type: &str,
        response: reqwest::blocking::Response,
    ) -> Result<Written> {
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_owned()
        };
        let (mut etag, mut tag) = (header("ETag"), header("Schedule-Tag"));
        let location = Some(header("Location"))
            .filter(|l| !l.is_empty())
            .and_then(|l| href.join(&l).ok())
            .filter(|l| same_site(l, href));
        let want = content_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let stored = if representation_applied(&response) && media_type(&response) == want {
            Some(body_text(response)?).filter(|b| !b.trim().is_empty())
        } else {
            None
        };
        let at = location.clone().unwrap_or_else(|| href.clone());
        // A strong ETag only (RFC 4918 §8.6 lets a server change the data
        // as it stores it, then sending none or a weak one): the stored
        // version's own is asked for, so the next edit isn't taken for a
        // new resource (If-None-Match: *) and refused.
        if (etag.is_empty() || etag.starts_with("W/"))
            && let Ok((fresh, fresh_tag)) = self.etag_of(&at)
        {
            etag = fresh;
            if tag.is_empty() {
                tag = fresh_tag;
            }
        }
        Ok(Written {
            etag,
            schedule_tag: tag,
            stored,
            href: location,
        })
    }

    /// A collection's `add-member` URL (RFC 5995 §3.2), where it has one
    /// (discovery reads it with the rest, `Collection::add_member`).
    #[cfg(test)]
    pub fn add_member(&self, collection: &url::Url) -> Result<Option<url::Url>> {
        let body = "<?xml version=\"1.0\"?><d:propfind xmlns:d=\"DAV:\"><d:prop><d:add-member/></d:prop></d:propfind>";
        let text = self.xml("PROPFIND", collection, "0", body)?;
        let doc = parse(&text)?;
        Ok(doc
            .descendants()
            .find(|n| is(n, "add-member"))
            .and_then(|n| n.descendants().find(|h| is(h, "href")))
            .and_then(|h| h.text())
            .and_then(|h| collection.join(h.trim()).ok())
            .filter(|u| same_site(u, collection)))
    }

    /// Adds a new member by POSTing it to the collection's `add-member`
    /// URL (RFC 5995 §3.3): the server names it, and says where
    /// (`Location`), which `Written::href` holds.
    pub fn post_member(
        &self,
        add_member: &url::Url,
        content_type: &str,
        data: String,
    ) -> Result<Written> {
        let response = self.send(
            "POST",
            add_member,
            &[
                ("Content-Type", content_type),
                ("Prefer", "return=representation"),
            ],
            data,
        )?;
        ensure!(
            response.status() == reqwest::StatusCode::CREATED || response.status().is_success(),
            t!("sync-dav-the-server-didnt-add-it")
        );
        let written = self.written(add_member, content_type, response)?;
        ensure!(
            written.href.is_some(),
            t!("sync-dav-the-server-didnt-say-where-it")
        );
        Ok(written)
    }

    /// Adds a binding named `segment` in `collection` to the resource at
    /// `target` (BIND, RFC 5842 §4): the same resource, reachable at a
    /// second address (one event in two calendars). Never over a binding
    /// already there. Returns its address there.
    pub fn bind(
        &self,
        collection: &url::Url,
        segment: &str,
        target: &url::Url,
    ) -> Result<url::Url> {
        ensure!(
            target.origin() == collection.origin(),
            t!("sync-dav-a-copy-or-move-stays-on")
        );
        self.binding("BIND", collection, segment, Some(target))?;
        member_url(collection, segment)
    }

    /// The resource at `href`'s `resource-id` (RFC 5842 §3.1): the same in
    /// every binding of one resource, and only in those. `None` where the
    /// server doesn't say.
    pub fn resource_id(&self, href: &url::Url) -> Result<Option<String>> {
        let body = "<?xml version=\"1.0\"?><d:propfind xmlns:d=\"DAV:\"><d:prop><d:resource-id/></d:prop></d:propfind>";
        let text = self.xml("PROPFIND", href, "0", body)?;
        let doc = parse(&text)?;
        Ok(doc
            .descendants()
            .find(|n| is(n, "resource-id"))
            .and_then(|n| n.descendants().find(|h| is(h, "href")))
            .and_then(|h| h.text())
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty() && t.len() <= 1024))
    }

    /// Removes the binding `segment` from `collection` (UNBIND, RFC 5842
    /// §5); the resource goes when its last binding does.
    pub fn unbind(&self, collection: &url::Url, segment: &str) -> Result<()> {
        self.binding("UNBIND", collection, segment, None)
    }

    /// Moves the binding at `from` into `collection` as `segment` (REBIND,
    /// RFC 5842 §6): one step, the resource itself unchanged (its ETag,
    /// its locks and its properties stay), where MOVE may copy and delete.
    /// Returns its address there.
    pub fn rebind(
        &self,
        collection: &url::Url,
        segment: &str,
        from: &url::Url,
    ) -> Result<url::Url> {
        ensure!(
            from.origin() == collection.origin(),
            t!("sync-dav-a-copy-or-move-stays-on")
        );
        self.binding("REBIND", collection, segment, Some(from))?;
        member_url(collection, segment)
    }

    fn binding(
        &self,
        method: &str,
        collection: &url::Url,
        segment: &str,
        href: Option<&url::Url>,
    ) -> Result<()> {
        ensure!(
            !segment.is_empty() && !segment.contains('/') && segment != "." && segment != "..",
            t!("sync-dav-that-name-cant-be-used")
        );
        let element = method.to_ascii_lowercase();
        let href = href.map_or(String::new(), |h| {
            format!("<d:href>{}</d:href>", xml_escape(h.as_str()))
        });
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:{element} xmlns:d=\"DAV:\"><d:segment>{}</d:segment>{href}</d:{element}>",
            xml_escape(segment)
        );
        let response = self.send(
            method,
            collection,
            &[
                ("Content-Type", "application/xml; charset=utf-8"),
                ("Overwrite", "F"),
            ],
            body,
        );
        match response {
            Ok(r) if r.status().as_u16() == 207 => {
                let text = body_text(r)?;
                let doc = parse(&text)?;
                let failed = responses(&doc).any(|(_, r)| {
                    r.children()
                        .find(|c| is(c, "status"))
                        .and_then(|s| s.text())
                        .is_some_and(|s| {
                            !s.split_whitespace()
                                .nth(1)
                                .is_some_and(|c| c.starts_with('2'))
                        })
                });
                ensure!(!failed, t!("sync-dav-the-server-didnt-change-the-binding"));
                Ok(())
            }
            Ok(_) => Ok(()),
            Err(e) => {
                // RFC 5842 §4.1, §6.1: preconditions say why.
                if let Some(Forbidden(body)) = e.downcast_ref::<Forbidden>() {
                    if body.contains("cycle-allowed") {
                        bail!(t!("sync-dav-that-would-put-a-collection-inside"));
                    }
                    if body.contains("can-overwrite") {
                        bail!(t!("sync-dav-something-already-has-that-name"));
                    }
                    if body.contains("cross-server-binding") {
                        bail!(t!("sync-dav-a-copy-or-move-stays-on"));
                    }
                }
                Err(e).context(t!("sync-dav-the-server-didnt-change-the-binding"))
            }
        }
    }
}

/// The address of the member named `segment` (one path segment, as
/// decoded) of `collection`.
pub(super) fn member_url(collection: &url::Url, segment: &str) -> Result<url::Url> {
    ensure!(
        !segment.is_empty() && !segment.contains('/') && segment != "." && segment != "..",
        t!("sync-dav-that-name-cant-be-used")
    );
    let mut base = collection.clone();
    base.set_query(None);
    base.set_fragment(None);
    if !base.path().ends_with('/') {
        base.set_path(&format!("{}/", base.path()));
    }
    Ok(base.join(&segment_path(segment))?)
}

/// The last path segment of `href`, decoded: the name it is bound by in its
/// collection (RFC 5842 §2.1), for binding it elsewhere by that name.
pub fn last_segment(href: &url::Url) -> Result<String> {
    let name = href
        .path_segments()
        .and_then(|mut s| s.next_back())
        .filter(|n| !n.is_empty())
        .with_context(|| t!("sync-dav-that-name-cant-be-used"))?;
    let decoded = percent_encoding::percent_decode_str(name)
        .decode_utf8()
        .ok()
        .filter(|d| !d.is_empty() && !d.contains('/') && d != "." && d != "..")
        .with_context(|| t!("sync-dav-that-name-cant-be-used"))?;
    Ok(decoded.into_owned())
}

/// What a path segment can't hold as it is (RFC 3986 §3.3: beyond
/// `pchar`), percent-encoded; non-ASCII is always encoded.
const NOT_IN_SEGMENT: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'/')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

/// A segment as a relative URL path: percent-encoded, so `#` or `?` in a
/// name doesn't end it, and otherwise as servers write it (`@`, `:`).
fn segment_path(segment: &str) -> String {
    percent_encoding::utf8_percent_encode(segment, NOT_IN_SEGMENT).to_string()
}

#[cfg(test)]
mod tests {
    use super::super::test_server;
    use super::*;

    #[test]
    fn bindings_and_members() -> Result<()> {
        let (port, server) = test_server(5, |method, path, body| {
            match (method, path) {
            ("REBIND", "/cal/work/") => {
                assert!(body.contains("<d:segment>e.ics</d:segment>"), "{body}");
                assert!(body.contains("/cal/home/e.ics</d:href>"), "{body}");
                assert!(body.to_ascii_lowercase().contains("overwrite: f"), "{body}");
                ("201 Created", String::new())
            }
            ("UNBIND", "/cal/work/") => ("200 OK", String::new()),
            ("PROPFIND", "/cal/work/e.ics") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/cal/work/e.ics</d:href><d:propstat><d:prop><d:resource-id><d:href>urn:uuid:r-1</d:href></d:resource-id></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/cal/work/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/cal/work/</d:href><d:propstat><d:prop><d:add-member><d:href>/cal/work/;add-member</d:href></d:add-member></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("BIND", "/cal/work/") => (
                "403 Forbidden",
                "<d:error xmlns:d=\"DAV:\"><d:can-overwrite/></d:error>".into(),
            ),
            _ => ("404 Not Found", String::new()),
        }
        });
        let c = Client::new(
            "ana",
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
        )?;
        let base = url::Url::parse(&format!("http://127.0.0.1:{port}"))?;
        let work = base.join("/cal/work/")?;
        let moved = c.rebind(&work, "e.ics", &base.join("/cal/home/e.ics")?)?;
        assert_eq!(moved.path(), "/cal/work/e.ics");
        c.unbind(&work, "e.ics")?;
        assert_eq!(
            c.resource_id(&base.join("/cal/work/e.ics")?)?.as_deref(),
            Some("urn:uuid:r-1")
        );
        assert_eq!(
            c.add_member(&work)?.map(|u| u.path().to_owned()).as_deref(),
            Some("/cal/work/;add-member")
        );
        let refused = c.bind(&work, "x.ics", &base.join("/cal/home/x.ics")?);
        assert!(refused.is_err());
        server.join().unwrap();
        assert!(c.unbind(&work, "../up").is_err(), "segments stay one name");
        Ok(())
    }

    #[test]
    fn segments_are_encoded() {
        assert_eq!(segment_path("a b#c.ics"), "a%20b%23c.ics");
        assert_eq!(segment_path("e-1_x.ics"), "e-1_x.ics");
        assert_eq!(segment_path("abc@google.com.ics"), "abc@google.com.ics");
        assert_eq!(segment_path("100%/é?"), "100%25%2F%C3%A9%3F");
        let work = url::Url::parse("https://dav.example/cal/work").unwrap();
        assert_eq!(
            member_url(&work, "a b.ics").unwrap().as_str(),
            "https://dav.example/cal/work/a%20b.ics"
        );
        assert!(member_url(&work, "..").is_err());
        let at = url::Url::parse("https://dav.example/cal/home/a%40b%20c.ics").unwrap();
        assert_eq!(last_segment(&at).unwrap(), "a@b c.ics");
        assert!(last_segment(&url::Url::parse("https://dav.example/cal/").unwrap()).is_err());
        assert!(last_segment(&url::Url::parse("https://dav.example/a%2Fb").unwrap()).is_err());
    }
}
