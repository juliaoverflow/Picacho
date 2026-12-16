use super::*;
use crate::sync::rest::test_server;

fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(2, 2, image::Rgba([200, 30, 30, 255]))
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

fn tls() -> Result<native_tls::TlsConnector> {
    Ok(native_tls::TlsConnector::new()?)
}

/// Only `https` addresses with a host and no sign-in in them (plain
/// `http` here, in tests, whose servers are plain).
#[test]
fn only_web_addresses_are_fetched() {
    assert!(fetchable("https://lh3.example.com/c9").is_some());
    assert!(fetchable(" http://127.0.0.1:8/p.jpg ").is_some());
    for refused in [
        "",
        "data:image/png;base64,AAAA",
        "ftp://example.com/p.jpg",
        "file:///etc/passwd",
        "https://user:secret@example.com/p.jpg",
        "cid:photo@example.com",
        "not a url",
    ] {
        assert!(fetchable(refused).is_none(), "{refused}");
    }
    assert!(fetchable(&format!("https://example.com/{}", "a".repeat(5000))).is_none());
}

/// A picture is fetched once and kept; what isn't a picture, or is too
/// large, is refused and not asked for again meanwhile.
#[test]
fn photos_are_fetched_once_and_only_pictures() {
    let picture = png();
    let served = picture.clone();
    let server = test_server::start_raw(move |r| match r.path.as_str() {
        "/p.png" => (200, "image/png".into(), served.clone(), Vec::new()),
        "/page" => (200, "text/html".into(), b"<html>".to_vec(), Vec::new()),
        "/logo.svg" => (
            200,
            "image/svg+xml".into(),
            b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
            Vec::new(),
        ),
        "/noise" => (
            200,
            "application/octet-stream".into(),
            b"not a picture at all".to_vec(),
            Vec::new(),
        ),
        "/huge" => (
            200,
            "image/jpeg".into(),
            vec![0xFF; MAX_PHOTO_BYTES as usize + 10],
            Vec::new(),
        ),
        _ => (404, "text/plain".into(), Vec::new(), Vec::new()),
    });
    let url = |path: &str| fetchable(&format!("{}{path}", server.base)).unwrap();
    let got = fetch_kept(&url("/p.png"), tls);
    assert_eq!(got.as_deref(), Some(&picture));
    // Kept: the server isn't asked again, nor is a connection made.
    let again = fetch_kept(&url("/p.png"), || anyhow::bail!("not asked"));
    assert_eq!(again.as_deref(), Some(&picture));
    for path in ["/page", "/logo.svg", "/noise", "/huge", "/missing"] {
        assert!(fetch_kept(&url(path), tls).is_none(), "{path}");
    }
    let asked = |path: &str| {
        server
            .seen
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.path == path)
            .count()
    };
    assert_eq!(asked("/p.png"), 1);
    // A failure isn't tried again for a while.
    assert!(fetch_kept(&url("/page"), tls).is_none());
    assert_eq!(asked("/page"), 1);
}

/// Photos asked for come through the photo threads, without holding the
/// caller's.
#[test]
fn photos_asked_for_arrive_through_the_receiver() {
    let picture = png();
    let served = picture.clone();
    let server =
        test_server::start_raw(move |_| (200, "image/png".into(), served.clone(), Vec::new()));
    let receivers: Vec<_> = (0..12)
        .map(|i| request(fetchable(&format!("{}/{i}.png", server.base)).unwrap(), tls))
        .collect();
    for receiver in receivers {
        let got = futures::executor::block_on(receiver).unwrap();
        assert_eq!(got.as_deref(), Some(&picture));
    }
    // Kept: answered at once.
    let cached = request(
        fetchable(&format!("{}/0.png", server.base)).unwrap(),
        || anyhow::bail!("not asked"),
    );
    assert_eq!(
        futures::executor::block_on(cached).unwrap().as_deref(),
        Some(&picture)
    );
}
