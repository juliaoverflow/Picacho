//! A website's own icon, shown for senders from that domain when Settings
//! → Privacy → Show website icons is on. Through an icon service
//! (`fetch_through`: DuckDuckGo's, or one the person runs), which asks the
//! website itself so it never sees this computer's address; or straight
//! from the website (`fetch`): the icons its home page names, else
//! `/apple-touch-icon.png` and `/favicon.ico`. The domain is a stranger's
//! choice: straight from it, only `https` to servers on the internet
//! (`public_net`), redirected only there, within bounds. Raster pictures
//! only; SVG icons are never drawn.
use anyhow::{Context, Result, bail, ensure};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

/// The home page read for the icons its head names.
const MAX_PAGE_BYTES: u64 = 512 * 1024;
/// The largest icon read.
const MAX_ICON_BYTES: u64 = 1024 * 1024;
/// The largest web app manifest read.
const MAX_MANIFEST_BYTES: u64 = 256 * 1024;
/// The icons tried, the page's and the usual places together.
const MAX_TRIED: usize = 4;
/// The `<link>` tags read from the page.
const MAX_LINKS: usize = 200;
/// The longest icon address taken from the page.
const MAX_URL_LEN: usize = 2048;
const MAX_REDIRECTS: usize = 5;
const TIMEOUT: Duration = Duration::from_secs(6);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
/// An icon this large or larger is taken without trying others.
const GOOD_SIDE: u32 = 64;
/// The largest icon decoded, a side.
const MAX_SIDE: u32 = 2048;

/// `domain`'s icon, the largest of those tried, or `None` where it has
/// none that could be read.
pub fn fetch(domain: &str, tls: native_tls::TlsConnector) -> Result<Option<image::DynamicImage>> {
    ensure!(plain_domain(domain), "not a domain: {domain}");
    let home = url::Url::parse(&format!("https://{domain}/"))?;
    ensure!(
        !crate::sync::public_net::reaches_inside(&home),
        t!("sync-public-net-the-address-leads-to-a-local")
    );
    let client = client(tls)?;
    let side = |i: &image::DynamicImage| i.width().min(i.height());
    // Most sites have a touch icon where Apple looks for it: asked while
    // the home page is read, it often makes reading the page needless.
    let touch = home.join("/apple-touch-icon.png")?;
    let (early, read) = std::thread::scope(|s| {
        let early = s.spawn(|| icon(&client, &touch));
        let read = page(&client, &home);
        (early.join().ok().and_then(Result::ok), read)
    });
    if let Some(icon) = early.as_ref().filter(|i| side(i) >= GOOD_SIDE) {
        return Ok(Some(icon.clone()));
    }
    let (at, mut sized, manifest) = match read {
        Ok((at, html)) => {
            let (sized, manifest) = links(&html, &at);
            (at, sized, manifest)
        }
        Err(_) => (home, Vec::new(), None),
    };
    // A web app's manifest often names larger icons than the page does.
    if let Some(manifest) = manifest
        && sized.iter().all(|(side, _)| *side < GOOD_SIDE)
    {
        sized.extend(manifest_icons(&client, &manifest).unwrap_or_default());
    }
    sized.sort_by_key(|(side, _)| std::cmp::Reverse(*side));
    let mut tried: Vec<url::Url> = sized.into_iter().map(|(_, url)| url).collect();
    for usual in ["/apple-touch-icon.png", "/favicon.ico"] {
        if let Ok(url) = at.join(usual) {
            tried.push(url);
        }
    }
    let mut seen = std::collections::HashSet::from([touch.to_string()]);
    tried.retain(|u| seen.insert(u.to_string()));
    let mut best = early;
    for url in tried.into_iter().take(MAX_TRIED) {
        let Ok(icon) = icon(&client, &url) else {
            continue;
        };
        if side(&icon) >= GOOD_SIDE {
            return Ok(Some(icon));
        }
        if best.as_ref().is_none_or(|b| side(b) < side(&icon)) {
            best = Some(icon);
        }
    }
    Ok(best)
}

/// DuckDuckGo's icon service.
pub const DUCKDUCKGO: &str = "https://icons.duckduckgo.com/ip3/{domain}.ico";

/// Whether `template` is an icon service's address: `https` (any `http` in
/// tests), with `{domain}` where the domain goes.
pub fn service_valid(template: &str) -> bool {
    let template = template.trim();
    template.contains("{domain}")
        && url::Url::parse(&template.replace("{domain}", "example.com")).is_ok_and(|u| {
            (u.scheme() == "https" || (cfg!(test) && u.scheme() == "http"))
                && u.host().is_some()
                && u.username().is_empty()
                && u.password().is_none()
        })
}

/// `domain`'s icon from the icon service at `template` (`{domain}` in it
/// replaced), or `None` where the service has none: it answers 404 (with
/// a stand-in picture, at DuckDuckGo) or nothing. The service is the
/// person's choice, so it may be on their own network; it isn't followed
/// elsewhere.
pub fn fetch_through(
    template: &str,
    domain: &str,
    tls: native_tls::TlsConnector,
) -> Result<Option<image::DynamicImage>> {
    ensure!(plain_domain(domain), "not a domain: {domain}");
    ensure!(service_valid(template), "not an icon service: {template}");
    let url = url::Url::parse(&template.trim().replace("{domain}", domain))?;
    static CLIENT: crate::sync::proxy::KeptClients = crate::sync::proxy::KeptClients::new();
    let client = crate::sync::proxy::kept_client(&CLIENT, || {
        Ok(crate::sync::trust::http_client_public(tls)
            .timeout(TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .https_only(!cfg!(test))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
            .build()?)
    })?;
    let response = client
        .get(url)
        .header(
            reqwest::header::ACCEPT,
            "image/png,image/x-icon,image/webp,image/*;q=0.8",
        )
        .send()?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    read_icon(response.error_for_status()?)
        .map(|icon| icon.filter(|i| i.width() > 0 && i.height() > 0))
}

/// Letters, digits, hyphens and dots, with a dot: a host name, nothing
/// that would change the address it goes into.
fn plain_domain(domain: &str) -> bool {
    !domain.is_empty()
        && domain.len() <= 253
        && domain.contains('.')
        && !domain.starts_with('.')
        && domain
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
}

/// Kept for the next site (`proxy::kept_client`): its connections and
/// trust roots aren't made again for each.
fn client(tls: native_tls::TlsConnector) -> Result<reqwest::blocking::Client> {
    static CLIENT: crate::sync::proxy::KeptClients = crate::sync::proxy::KeptClients::new();
    crate::sync::proxy::kept_client(&CLIENT, || {
        Ok(crate::sync::trust::http_client_public(tls)
            .timeout(TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .https_only(!cfg!(test))
            .dns_resolver(Arc::new(crate::sync::public_net::PublicOnly))
            .redirect(crate::sync::public_net::public_redirects(MAX_REDIRECTS))
            .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
            .build()?)
    })
}

/// The home page's address (after its redirects) and its text.
fn page(client: &reqwest::blocking::Client, home: &url::Url) -> Result<(url::Url, String)> {
    let response = client
        .get(home.clone())
        .header(reqwest::header::ACCEPT, "text/html")
        .send()?
        .error_for_status()?;
    let at = response.url().clone();
    // Read up to the end of its head, where the icons are named, or the
    // limit: the rest of a page is often far larger.
    use std::io::Read as _;
    let mut response = response.take(MAX_PAGE_BYTES);
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 16 * 1024];
    loop {
        let n = response.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        let from = bytes.len().saturating_sub(6);
        bytes.extend_from_slice(&chunk[..n]);
        if bytes[from..]
            .windows(6)
            .any(|w| w.eq_ignore_ascii_case(b"</head"))
        {
            break;
        }
    }
    Ok((at, String::from_utf8_lossy(&bytes).into_owned()))
}

/// The raster icons `html`'s `<link>` tags name, largest first (an Apple
/// touch icon without a size is 180 pixels), as addresses on `page`.
#[cfg(test)]
fn icons_named(html: &str, page: &url::Url) -> Vec<url::Url> {
    let mut found = links(html, page).0;
    found.sort_by_key(|(side, _)| std::cmp::Reverse(*side));
    found.into_iter().map(|(_, url)| url).collect()
}

/// The raster icons `html`'s `<link>` tags name, with their largest
/// declared side (an Apple touch icon without one is 180 pixels), and its
/// web app manifest, as addresses on `page`.
fn links(html: &str, page: &url::Url) -> (Vec<(u32, url::Url)>, Option<url::Url>) {
    static LINK: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?is)<link\b[^>]*>").unwrap());
    static ATTRIBUTE: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r#"(?is)([a-z-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))"#).unwrap()
    });
    let head = html
        .find("</head")
        .or_else(|| html.find("</HEAD"))
        .map_or(html, |end| &html[..end]);
    let mut found: Vec<(u32, url::Url)> = Vec::new();
    let mut manifest = None;
    for tag in LINK.find_iter(head).take(MAX_LINKS) {
        let mut rel = String::new();
        let mut href = String::new();
        let mut sizes = String::new();
        let mut kind = String::new();
        for a in ATTRIBUTE.captures_iter(tag.as_str()) {
            let value = a
                .get(2)
                .or_else(|| a.get(3))
                .or_else(|| a.get(4))
                .map_or("", |m| m.as_str())
                .trim();
            match a[1].to_ascii_lowercase().as_str() {
                "rel" => rel = value.to_ascii_lowercase(),
                "href" => href = value.replace("&amp;", "&"),
                "sizes" => sizes = value.to_ascii_lowercase(),
                "type" => kind = value.to_ascii_lowercase(),
                _ => {}
            }
        }
        let words: Vec<&str> = rel.split_ascii_whitespace().collect();
        if words.contains(&"manifest") && manifest.is_none() && href.len() <= MAX_URL_LEN {
            manifest = page
                .join(&href)
                .ok()
                .filter(|u| u.scheme() == "https" || cfg!(test));
            continue;
        }
        let touch = words.iter().any(|w| w.starts_with("apple-touch-icon"));
        if !(touch || words.contains(&"icon"))
            || href.is_empty()
            || href.len() > MAX_URL_LEN
            || kind.contains("svg")
            || href
                .to_ascii_lowercase()
                .split(['?', '#'])
                .next()
                .is_some_and(|p| p.ends_with(".svg"))
        {
            continue;
        }
        let Ok(url) = page.join(&href) else {
            continue;
        };
        if url.scheme() != "https" && !cfg!(test) {
            continue;
        }
        let side = sizes
            .split_ascii_whitespace()
            .filter_map(|s| s.split_once('x').and_then(|(w, _)| w.parse::<u32>().ok()))
            .max()
            .unwrap_or(if touch { 180 } else { 0 });
        found.push((side, url));
    }
    (found, manifest)
}

/// The raster icons a web app manifest (W3C Web App Manifest §
/// "icons") names, with their largest declared side.
fn manifest_icons(
    client: &reqwest::blocking::Client,
    url: &url::Url,
) -> Result<Vec<(u32, url::Url)>> {
    ensure!(
        !crate::sync::public_net::reaches_inside(url),
        t!("sync-public-net-the-address-leads-to-a-local")
    );
    let response = client
        .get(url.clone())
        .header(
            reqwest::header::ACCEPT,
            "application/manifest+json, application/json",
        )
        .send()?
        .error_for_status()?;
    let text = crate::sync::public_net::bounded_text(response, MAX_MANIFEST_BYTES)?;
    Ok(icons_in_manifest(&text, url))
}

fn icons_in_manifest(text: &str, manifest: &url::Url) -> Vec<(u32, url::Url)> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    v["icons"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_LINKS)
        .filter_map(|icon| {
            let src = icon["src"].as_str()?;
            let kind = icon["type"]
                .as_str()
                .unwrap_or_default()
                .to_ascii_lowercase();
            // A monochrome icon is a mask, drawn in one color.
            let purpose = icon["purpose"]
                .as_str()
                .unwrap_or("any")
                .to_ascii_lowercase();
            if src.len() > MAX_URL_LEN
                || kind.contains("svg")
                || src.to_ascii_lowercase().ends_with(".svg")
                || purpose.split_whitespace().all(|p| p == "monochrome")
            {
                return None;
            }
            let url = manifest.join(src).ok()?;
            if url.scheme() != "https" && !cfg!(test) {
                return None;
            }
            let side = icon["sizes"]
                .as_str()
                .unwrap_or_default()
                .split_ascii_whitespace()
                .filter_map(|s| {
                    s.split_once(['x', 'X'])
                        .and_then(|(w, _)| w.parse::<u32>().ok())
                })
                .max()
                .unwrap_or(0);
            Some((side, url))
        })
        .collect()
}

/// The picture at `url`, decoded within bounds.
fn icon(client: &reqwest::blocking::Client, url: &url::Url) -> Result<image::DynamicImage> {
    ensure!(
        !crate::sync::public_net::reaches_inside(url),
        t!("sync-public-net-the-address-leads-to-a-local")
    );
    let response = client
        .get(url.clone())
        .header(
            reqwest::header::ACCEPT,
            "image/png,image/x-icon,image/webp,image/*;q=0.8",
        )
        .send()?
        .error_for_status()?;
    read_icon(response)?.context("no picture")
}

/// A picture answered, decoded within bounds; `None` for an empty answer.
fn read_icon(response: reqwest::blocking::Response) -> Result<Option<image::DynamicImage>> {
    use std::io::Read as _;
    let kind = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mut bytes = Vec::new();
    response.take(MAX_ICON_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_ICON_BYTES,
        t!("sync-public-net-the-servers-answer-is-too-large")
    );
    if bytes.is_empty() {
        return Ok(None);
    }
    if kind.contains("svg") || kind.starts_with("text/") {
        bail!("not a picture: {kind}");
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(64 * 1024 * 1024);
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    reader.limits(limits);
    Ok(Some(reader.decode()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_raster_icons_come_first() {
        let page = url::Url::parse("https://www.shop.example/en/").unwrap();
        let html = r#"<html><head>
            <link rel="stylesheet" href="/a.css">
            <link rel="icon" href="/favicon-16.png" sizes="16x16">
            <LINK REL="icon" type="image/svg+xml" href="/icon.svg">
            <link rel="mask-icon" href="/mask.svg">
            <link href='/touch.png' rel='apple-touch-icon'>
            <link rel="shortcut icon" href="https://cdn.shop.example/i.png?v=1&amp;x=2" sizes="48x48 32x32">
            <link rel="icon" href="http://shop.example/plain.png" sizes="512x512">
            </head><body><link rel="icon" href="/late.png" sizes="999x999"></body>"#;
        let found: Vec<String> = icons_named(html, &page)
            .into_iter()
            .map(|u| u.to_string())
            .collect();
        // Tests take plain http (their servers are), so the http icon is
        // listed here; outside tests it isn't.
        assert_eq!(
            found,
            [
                "http://shop.example/plain.png",
                "https://www.shop.example/touch.png",
                "https://cdn.shop.example/i.png?v=1&x=2",
                "https://www.shop.example/favicon-16.png",
            ]
        );
    }

    #[test]
    fn manifests_name_larger_icons() {
        let manifest = url::Url::parse("https://shop.example/app/manifest.json").unwrap();
        let text = r#"{"icons": [
            {"src": "icon-192.png", "sizes": "192x192", "type": "image/png"},
            {"src": "/icon.svg", "sizes": "any", "type": "image/svg+xml"},
            {"src": "mono.png", "sizes": "512x512", "purpose": "monochrome"},
            {"src": "https://cdn.shop.example/512.png", "sizes": "512x512 256x256"}
        ]}"#;
        let found: Vec<(u32, String)> = icons_in_manifest(text, &manifest)
            .into_iter()
            .map(|(side, u)| (side, u.to_string()))
            .collect();
        assert_eq!(
            found,
            [
                (192, "https://shop.example/app/icon-192.png".to_owned()),
                (512, "https://cdn.shop.example/512.png".to_owned()),
            ]
        );
        assert!(icons_in_manifest("not json", &manifest).is_empty());
        let page = url::Url::parse("https://shop.example/").unwrap();
        let (_, named) = links(
            r#"<head><link rel="manifest" href="/site.webmanifest"></head>"#,
            &page,
        );
        assert_eq!(
            named.map(|u| u.to_string()).as_deref(),
            Some("https://shop.example/site.webmanifest")
        );
    }

    #[test]
    fn icon_services_answer_by_domain() {
        use crate::sync::rest::test_server;
        let mut png = Vec::new();
        image::DynamicImage::new_rgba8(64, 64)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let server = test_server::start_raw(move |r| match r.path.as_str() {
            "/ip3/shop.example.ico" => (200, "image/png".into(), png.clone(), Vec::new()),
            // DuckDuckGo: a stand-in picture with 404, or nothing at all.
            "/ip3/none.example.ico" => (404, "image/png".into(), b"\x89PNG".to_vec(), Vec::new()),
            _ => (200, "text/plain".into(), Vec::new(), Vec::new()),
        });
        let template = format!("{}/ip3/{{domain}}.ico", server.base);
        let tls = || native_tls::TlsConnector::new().unwrap();
        let icon = fetch_through(&template, "shop.example", tls())
            .unwrap()
            .unwrap();
        assert_eq!((icon.width(), icon.height()), (64, 64));
        assert!(
            fetch_through(&template, "none.example", tls())
                .unwrap()
                .is_none()
        );
        assert!(
            fetch_through(&template, "empty.example", tls())
                .unwrap()
                .is_none()
        );
        assert!(fetch_through(&template, "bad/../x", tls()).is_err());
    }

    #[test]
    fn icon_services_are_https_addresses_naming_the_domain() {
        assert!(service_valid(DUCKDUCKGO));
        assert!(service_valid(" https://icons.example/{domain} "));
        for bad in [
            "https://icons.example/",
            "ftp://icons.example/{domain}",
            "https://user:pw@icons.example/{domain}",
            "{domain}",
        ] {
            assert!(!service_valid(bad), "{bad}");
        }
    }

    #[test]
    fn only_host_names_are_asked() {
        assert!(plain_domain("shop.example"));
        assert!(plain_domain("xn--bcher-kva.example"));
        for bad in [
            "",
            "localhost",
            "shop.example/x",
            "a@b.example",
            ".example",
            "shop example",
        ] {
            assert!(!plain_domain(bad), "{bad}");
        }
    }
}
