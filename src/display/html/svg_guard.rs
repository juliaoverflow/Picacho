//! What an SVG from mail may be before usvg reads it.
//!
//! usvg loads whatever an `<image>` (or `<feImage>`) names: with its default
//! options, a path is read from disk (`crate::sys::fs::read`), whatever the
//! resources folder, so an email's SVG could show local files, or, on
//! Windows, name a UNC path (`\\host\share\x.png`) and connect to that
//! host over SMB, handing it the account's NTLM hash, all with remote
//! content blocked. And it inflates SVGZ (gzip) to its end, so a small
//! file can stand for gigabytes.
//!
//! Blitz (the HTML reader) parses SVG with those default options, both the
//! `<svg>` elements written in an email and SVG images it loads; the
//! attachment preview (`display/tools.rs`) with its own. So before either:
//! gzip is inflated here, up to `MAX_SVG_BYTES`; and an SVG naming
//! anything but a picture inside itself (a `data:` URL of a raster image of
//! bounded size, or another such SVG) is refused, or, for an email's own
//! `<svg>` elements, has those names removed.
//!
//! The pictures inside are paid for from the email's budget of pixels (the
//! one `resources::admit` charges for its images), so that many pictures,
//! each within the limit, can't add up to gigabytes once decoded.
use std::{
    borrow::Cow,
    io::Read,
    sync::atomic::{AtomicU64, Ordering},
};

/// The most an SVG may be, inflated.
pub(crate) const MAX_SVG_BYTES: usize = 8 * 1024 * 1024;
/// The most pixels a raster image inside an SVG may have (as for an
/// email's own images: see `resources::MAX_IMAGE_PIXELS`).
const MAX_IMAGE_PIXELS: u64 = 40_000_000;
/// The most pixels the pictures of one email (or one attachment's SVG) may
/// have together (640 MiB decoded; half that on a phone, whose system ends
/// the app for memory well before a computer's would).
pub(crate) const MAX_TOTAL_PIXELS: u64 = if cfg!(any(target_os = "android", target_os = "ios")) {
    80_000_000
} else {
    160_000_000
};
/// How deep SVG images inside SVG images are looked into.
const MAX_DEPTH: usize = 2;
/// The longest `data:` URL looked into: anything longer would decode to
/// more than `MAX_SVG_BYTES` (base64 takes 4/3 the bytes, percent-encoding
/// up to 3 times, but a picture that large is refused anyway).
const MAX_HREF_BYTES: usize = 2 * MAX_SVG_BYTES;

/// Takes `pixels` from `used`, the pixels already handed over: `false`, and
/// nothing taken, for a picture over `MAX_IMAGE_PIXELS` or one that would
/// take the total over `MAX_TOTAL_PIXELS`.
pub(crate) fn take_pixels(used: &AtomicU64, pixels: u64) -> bool {
    pixels <= MAX_IMAGE_PIXELS
        && used
            .try_update(Ordering::AcqRel, Ordering::Acquire, |u| {
                u.checked_add(pixels).filter(|t| *t <= MAX_TOTAL_PIXELS)
            })
            .is_ok()
}

/// A raster image's size, read from its header, if `bytes` are one usvg
/// decodes as such (PNG, JPEG, GIF, WebP, told by their bytes).
fn raster_pixels(bytes: &[u8]) -> Option<Option<u64>> {
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()
        .filter(|r| r.format().is_some())?;
    Some(
        reader
            .into_dimensions()
            .ok()
            .map(|(w, h)| u64::from(w) * u64::from(h)),
    )
}

/// Whether `bytes` are gzip-compressed (SVGZ).
fn gzipped(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x1f, 0x8b])
}

/// `bytes` inflated, if they inflate to at most `MAX_SVG_BYTES`.
pub(crate) fn inflate(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes)
        .take(MAX_SVG_BYTES as u64 + 1)
        .read_to_end(&mut out)
        .ok()?;
    (out.len() <= MAX_SVG_BYTES).then_some(out)
}

/// The elements whose `href` usvg loads a picture from.
fn loads_image(local: &str) -> bool {
    local.eq_ignore_ascii_case("image") || local.eq_ignore_ascii_case("feImage")
}

/// What a resource (an image, a stylesheet, a font) may be handed over as,
/// as far as SVG goes: gzip inflated (within `MAX_SVG_BYTES`), and an SVG
/// that names anything outside itself, or whose pictures are over the
/// email's budget (`used`), refused (`None`). Anything that isn't an SVG is
/// as it was.
pub(crate) fn resource<'a>(bytes: &'a [u8], used: &AtomicU64) -> Option<Cow<'a, [u8]>> {
    if gzipped(bytes) {
        let inflated = inflate(bytes)?;
        // Inflated, it is no longer taken for gzip: read as it is.
        return document_safe(&inflated, 0, false, used).then_some(Cow::Owned(inflated));
    }
    match std::str::from_utf8(bytes) {
        // Not text: not an SVG (usvg would refuse it as well).
        Err(_) => Some(Cow::Borrowed(bytes)),
        Ok(text) if !looks_like_svg(text) => Some(Cow::Borrowed(bytes)),
        // Not XML: not an SVG either. A stylesheet may well hold "<svg" (in
        // a `data:` URL) without being one, and usvg reads XML with the very
        // parser (roxmltree 0.21, see `same_xml_parser_as_usvg`) that
        // failed here.
        Ok(text) if !parses(text) => Some(Cow::Borrowed(bytes)),
        Ok(_) => document_safe(bytes, 0, false, used).then_some(Cow::Borrowed(bytes)),
    }
}

fn xml_options<'a>() -> roxmltree::ParsingOptions<'a> {
    roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    }
}

/// Whether `text` is XML as usvg reads it.
fn parses(text: &str) -> bool {
    roxmltree::Document::parse_with_options(text, xml_options()).is_ok()
}

/// Whether `text` may be an SVG document (as usvg would read it): an
/// `<svg` tag anywhere in it, or any XML usvg's parser reads, whatever
/// its root is called. usvg goes by the root's namespace, not its name as
/// written: `<s:svg xmlns:s="http://www.w3.org/2000/svg">` is an SVG too,
/// and looking for `<svg` alone let such a one through unchecked. Checking
/// XML that isn't an SVG costs a parse and finds nothing to refuse.
fn looks_like_svg(text: &str) -> bool {
    if text
        .as_bytes()
        .windows(4)
        .any(|w| w.eq_ignore_ascii_case(b"<svg"))
    {
        return true;
    }
    if !text.contains('<') {
        return false;
    }
    parses(text)
}

/// Whether the SVG document `bytes` names no picture but those allowed
/// (`href_allowed`), their pixels taken from `used`. One that isn't UTF-8
/// or can't be parsed is refused: whatever a reader made of it, it wasn't
/// checked. With `names_ignored` (a reader whose usvg resolves no names,
/// only `data:` URLs), a name that isn't a `data:` URL is let through: it
/// loads nothing.
fn document_safe(bytes: &[u8], depth: usize, names_ignored: bool, used: &AtomicU64) -> bool {
    if bytes.len() > MAX_SVG_BYTES || gzipped(bytes) {
        return false;
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Ok(doc) = roxmltree::Document::parse_with_options(text, xml_options()) else {
        return false;
    };
    doc.descendants()
        .filter(|n| n.is_element() && loads_image(n.tag_name().name()))
        .all(|n| {
            n.attributes().filter(|a| a.name() == "href").all(|a| {
                (names_ignored && !is_data_url(a.value()))
                    || href_allowed_with(a.value(), depth, names_ignored, used)
            })
        })
}

/// Whether an `<image>`'s address in an SVG may be loaded by usvg: a
/// `data:` URL of a raster image of at most `MAX_IMAGE_PIXELS` (taken from
/// `used`, the email's pixels so far), or of an SVG that is itself safe
/// (not gzip). Never a path or a remote address: usvg would read them from
/// disk (or the network, by a UNC path).
pub(crate) fn href_allowed(href: &str, depth: usize, used: &AtomicU64) -> bool {
    href_allowed_with(href, depth, false, used)
}

fn is_data_url(href: &str) -> bool {
    href.trim()
        .get(..5)
        .is_some_and(|s| s.eq_ignore_ascii_case("data:"))
}

fn href_allowed_with(href: &str, depth: usize, names_ignored: bool, used: &AtomicU64) -> bool {
    let href = href.trim();
    if !is_data_url(href) || href.len() > MAX_HREF_BYTES {
        return false;
    }
    let Ok(url) = data_url::DataUrl::process(href) else {
        return false;
    };
    let Ok((bytes, _)) = url.decode_to_vec() else {
        return false;
    };
    // usvg reads data it doesn't know as a picture as an SVG, inflating
    // gzip to its end.
    if gzipped(&bytes) || bytes.len() > MAX_SVG_BYTES {
        return false;
    }
    let mime = url.mime_type();
    let svg = mime.type_ == "image" && mime.subtype == "svg+xml";
    if svg || std::str::from_utf8(&bytes).is_ok_and(looks_like_svg) {
        return depth < MAX_DEPTH && document_safe(&bytes, depth + 1, names_ignored, used);
    }
    // A raster image: usvg knows PNG, JPEG, GIF and WebP by their bytes.
    // Anything else it reads as an SVG, whatever the data says it is: so
    // checked as one, or refused if it can't be (deeper than allowed).
    match raster_pixels(&bytes) {
        Some(pixels) => pixels.is_some_and(|p| take_pixels(used, p)),
        None => depth < MAX_DEPTH && document_safe(&bytes, depth + 1, names_ignored, used),
    }
}

/// Whether usvg may be handed `bytes`, a `data:` URL's content it is
/// about to read as a picture (its data resolver, wrapped): not gzip
/// (usvg inflates to the end), within `MAX_SVG_BYTES`, and a raster image
/// of at most `MAX_IMAGE_PIXELS`, its pixels taken from `used` (shared by
/// every picture of the SVG being read). What `attachment` checked before
/// usvg began, checked again as usvg goes, whatever it was written as.
pub(crate) fn data_allowed(bytes: &[u8], used: &AtomicU64) -> bool {
    if gzipped(bytes) || bytes.len() > MAX_SVG_BYTES {
        return false;
    }
    match raster_pixels(bytes) {
        Some(pixels) => pixels.is_some_and(|p| take_pixels(used, p)),
        // An SVG inside: its own pictures are paid for as usvg reaches
        // them, through this resolver again.
        None => document_safe(bytes, MAX_DEPTH - 1, true, &AtomicU64::new(0)),
    }
}

/// An attachment's SVG as the preview's usvg may read it: inflated if gzip
/// (within `MAX_SVG_BYTES`), and refused if too large or if a picture inside
/// it isn't one `href_allowed` lets through (gzip, too many pixels). Names
/// of files or remote pictures are left to the preview, whose usvg resolves
/// none (`tools::decode_image_preview`).
pub(crate) fn attachment(bytes: &[u8]) -> Option<Cow<'_, [u8]>> {
    let bytes = if gzipped(bytes) {
        Cow::Owned(inflate(bytes)?)
    } else if bytes.len() > MAX_SVG_BYTES {
        return None;
    } else {
        Cow::Borrowed(bytes)
    };
    document_safe(&bytes, 0, true, &AtomicU64::new(0)).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use std::io::Write as _;

    fn gzip(bytes: &[u8]) -> Vec<u8> {
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(bytes).unwrap();
        z.finish().unwrap()
    }

    #[test]
    fn local_and_remote_pictures_are_refused() {
        for href in [
            "/etc/passwd",
            "\\\\attacker.example\\share\\x.png",
            "file:///etc/hosts",
            "https://example.com/x.png",
            "/dev/zero",
        ] {
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><image xlink:href="{href}"/><image href="{href}"/></svg>"#
            );
            assert!(
                resource(svg.as_bytes(), &AtomicU64::new(0)).is_none(),
                "{href}"
            );
            // The preview's usvg resolves no names: left to it.
            assert!(attachment(svg.as_bytes()).is_some(), "{href}");
            assert!(!href_allowed(href, 0, &AtomicU64::new(0)));
        }
        let fe = r#"<svg xmlns="http://www.w3.org/2000/svg"><filter><feImage href="/etc/passwd"/></filter></svg>"#;
        assert!(resource(fe.as_bytes(), &AtomicU64::new(0)).is_none());
    }

    /// An SVG whose root is written with a namespace prefix is an SVG all
    /// the same, to usvg: checked as one.
    #[test]
    fn prefixed_svgs_are_checked_too() {
        let svg = r#"<s:svg xmlns:s="http://www.w3.org/2000/svg" xmlns:x="http://www.w3.org/1999/xlink"><s:image x:href="/etc/passwd"/></s:svg>"#;
        assert!(resource(svg.as_bytes(), &AtomicU64::new(0)).is_none());
        // Inside another as data a picture can't be told from: refused
        // unless it is a safe SVG.
        let b64 = base64::engine::general_purpose::STANDARD.encode(svg);
        assert!(!href_allowed(
            &format!("data:text/plain;base64,{b64}"),
            0,
            &AtomicU64::new(0)
        ));
        assert!(!data_allowed(&gzip(b"<svg/>"), &AtomicU64::new(0)));
    }

    #[test]
    fn pictures_inside_are_kept() {
        let png = {
            let mut out = Vec::new();
            image::RgbaImage::new(4, 4)
                .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
                .unwrap();
            out
        };
        let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="data:image/png;base64,{b64}"/><rect width="1" height="1"/></svg>"#
        );
        assert!(resource(svg.as_bytes(), &AtomicU64::new(0)).is_some());
        assert!(href_allowed(
            &format!("data:image/png;base64,{b64}"),
            0,
            &AtomicU64::new(0)
        ));
        // An SVG inside naming a file is refused, as the outer one would be.
        let inner = r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="/etc/passwd"/></svg>"#;
        let inner = base64::engine::general_purpose::STANDARD.encode(inner);
        assert!(!href_allowed(
            &format!("data:image/svg+xml;base64,{inner}"),
            0,
            &AtomicU64::new(0)
        ));
        // Not an SVG: as it was.
        assert!(matches!(
            resource(b"body { color: red }", &AtomicU64::new(0)),
            Some(Cow::Borrowed(_))
        ));
    }

    #[test]
    fn svgz_is_inflated_within_bounds() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1"/></svg>"#;
        let gz = gzip(svg);
        let out = resource(&gz, &AtomicU64::new(0)).unwrap();
        assert_eq!(&*out, &svg[..]);
        // A bomb: 64 MiB of spaces, a few kilobytes gzipped.
        let mut bomb = b"<svg xmlns=\"http://www.w3.org/2000/svg\">".to_vec();
        bomb.resize(64 << 20, b' ');
        let bomb = gzip(&bomb);
        assert!(bomb.len() < 200 << 10);
        assert!(resource(&bomb, &AtomicU64::new(0)).is_none());
        assert!(attachment(&bomb).is_none());
    }

    fn png_of(width: u32, height: u32) -> Vec<u8> {
        // Solid colour compresses to almost nothing: the header is what
        // the guard reads.
        let mut out = Vec::new();
        image::GrayImage::new(width, height)
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    /// Many pictures, each within the limit, are refused once together
    /// they're over the budget.
    #[test]
    fn pictures_share_the_emails_budget() {
        let png = png_of(6000, 6000);
        let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
        let images: String = (0..10)
            .map(|_| format!(r#"<image href="data:image/png;base64,{b64}"/>"#))
            .collect();
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg">{images}</svg>"#);
        let used = AtomicU64::new(0);
        assert!(resource(svg.as_bytes(), &used).is_none());
        // Four fit (36 megapixels each).
        let used = AtomicU64::new(0);
        let href = format!("data:image/png;base64,{b64}");
        let allowed = (0..10).filter(|_| href_allowed(&href, 0, &used)).count();
        assert_eq!(allowed, 4);
        assert!(used.load(Ordering::Relaxed) <= MAX_TOTAL_PIXELS);
        // The preview's resolver, likewise.
        let used = AtomicU64::new(0);
        let allowed = (0..10).filter(|_| data_allowed(&png, &used)).count();
        assert_eq!(allowed, 4);
        // Too long a URL isn't decoded at all.
        let long = format!("data:image/png;base64,{}", "A".repeat(MAX_HREF_BYTES));
        assert!(!href_allowed(&long, 0, &AtomicU64::new(0)));
    }

    /// What the guard can't read as XML or UTF-8 is refused where it was
    /// taken for an SVG; a stylesheet mentioning "<svg" is let through.
    #[test]
    fn unreadable_svgs_are_refused() {
        let broken = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><image href=\"/etc/passwd\">";
        assert!(!document_safe(broken, 0, false, &AtomicU64::new(0)));
        assert!(!document_safe(
            &[0xff, 0xfe, b'<'],
            0,
            false,
            &AtomicU64::new(0)
        ));
        let b64 = base64::engine::general_purpose::STANDARD.encode(broken);
        assert!(!href_allowed(
            &format!("data:image/svg+xml;base64,{b64}"),
            0,
            &AtomicU64::new(0)
        ));
        let css = br#"a { background: url("data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg'/>") }"#;
        assert!(resource(css, &AtomicU64::new(0)).is_some());
    }

    /// The guard's XML parser is the one the SVG readers use (Blitz's usvg
    /// and the preview's): one that reads differently could hide an
    /// `<image>` from the guard. Checked against Cargo.lock.
    #[test]
    fn same_xml_parser_as_usvg() {
        let lock = include_str!("../../../Cargo.lock");
        let packages: Vec<&str> = lock.split("[[package]]").collect();
        let version_of = |name: &str| -> Vec<String> {
            packages
                .iter()
                .filter(|p| p.contains(&format!("name = \"{name}\"\n")))
                .filter_map(|p| {
                    p.lines()
                        .find_map(|l| l.strip_prefix("version = \""))
                        .map(|v| v.trim_end_matches('"').to_owned())
                })
                .collect()
        };
        let picacho = packages
            .iter()
            .find(|p| p.contains("name = \"picacho\"\n"))
            .unwrap();
        // Picacho's own roxmltree: the one listed without a version when
        // only one is locked, else named with it.
        let ours = version_of("roxmltree")
            .into_iter()
            .find(|v| {
                picacho.contains(&format!("\"roxmltree {v}\""))
                    || (version_of("roxmltree").len() == 1 && picacho.contains("\"roxmltree\""))
            })
            .expect("picacho depends on roxmltree");
        for usvg in packages
            .iter()
            .filter(|p| p.contains("name = \"usvg\"\n"))
            .filter(|p| p.contains("version = \"0.46.") || p.contains("version = \"0.50."))
        {
            assert!(
                usvg.contains(&format!("\"roxmltree {ours}\"")) || usvg.contains("\"roxmltree\""),
                "usvg reads XML with another roxmltree than svg_guard ({ours})"
            );
        }
    }
}
