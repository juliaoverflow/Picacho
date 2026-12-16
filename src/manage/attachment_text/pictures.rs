//! Pictures to read with OCR (`manage::ocr`): attachments that are
//! pictures, and the images of PDFs that are scans (JPEG, CCITT fax, and
//! raw samples deflated, with or without PNG predictors), decoded here
//! within limits into 8-bit grayscale, sized for Tesseract.
use super::RawStreams;
use std::io::Read;

/// A grayscale picture, a byte a pixel.
pub(super) struct Gray {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// How many of a PDF's page-sized images may be tried at least, decoded
/// or not (see `pdf_pictures`).
const MIN_TRIES: usize = 8;

/// The largest picture decoded: a side, and pixels in all.
const MAX_SIDE: u32 = 20_000;
const MAX_PIXELS: u64 = 40_000_000;
/// What decoding one picture may allocate.
const MAX_ALLOC: u64 = 384 << 20;
/// A picture attachment with fewer pixels than this is a logo or an icon
/// (a signature's), not something with text to read.
const MIN_ATTACHMENT_PIXELS: u64 = 60_000;
/// A PDF's image with at least this many pixels is a page, or much of one:
/// what a scan is made of.
pub(super) const PAGE_PIXELS: u64 = 250_000;
/// The longest side handed to Tesseract (a page at 300 dpi is about 3,500
/// pixels high), and the side below which a picture is enlarged, its text
/// likely too small to read as it is.
const MAX_OCR_SIDE: u32 = 4_200;
const SMALL_SIDE: u32 = 1_000;

fn limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC);
    limits
}

fn fits(width: u32, height: u32) -> bool {
    width > 0
        && height > 0
        && width <= MAX_SIDE
        && height <= MAX_SIDE
        && u64::from(width) * u64::from(height) <= MAX_PIXELS
}

/// A picture attachment (PNG, JPEG, GIF, WebP, BMP, TIFF…), as gray on
/// white (transparent parts white); None for what can't be decoded and for
/// small pictures.
pub(super) fn decode_picture(bytes: &[u8]) -> Option<Gray> {
    let dims = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    if !fits(dims.0, dims.1) || u64::from(dims.0) * u64::from(dims.1) < MIN_ATTACHMENT_PIXELS {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(limits());
    let image = reader.decode().ok()?;
    let (width, height) = (image.width(), image.height());
    let pixels = if image.color().has_alpha() {
        image
            .to_luma_alpha8()
            .pixels()
            .map(|p| {
                let [l, a] = p.0;
                ((u32::from(l) * u32::from(a) + 255 * (255 - u32::from(a))) / 255) as u8
            })
            .collect()
    } else {
        image.to_luma8().into_raw()
    };
    Some(Gray {
        width,
        height,
        pixels,
    })
}

/// A picture as Tesseract reads it best: large text made smaller, small
/// made larger; None for one with nothing on it (a blank page).
pub(super) fn for_ocr(g: Gray) -> Option<Gray> {
    if g.width < 32 || g.height < 16 {
        return None;
    }
    let (min, max) = g
        .pixels
        .iter()
        .fold((255u8, 0u8), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    if max.saturating_sub(min) < 32 {
        return None;
    }
    let longest = g.width.max(g.height);
    let scale = if longest > MAX_OCR_SIDE {
        f64::from(MAX_OCR_SIDE) / f64::from(longest)
    } else if longest < SMALL_SIDE {
        2.0
    } else {
        return Some(g);
    };
    let width = ((f64::from(g.width) * scale).round() as u32).max(1);
    let height = ((f64::from(g.height) * scale).round() as u32).max(1);
    let buffer = image::GrayImage::from_raw(g.width, g.height, g.pixels)?;
    let resized = image::imageops::resize(
        &buffer,
        width,
        height,
        image::imageops::FilterType::Triangle,
    );
    Some(Gray {
        width,
        height,
        pixels: resized.into_raw(),
    })
}

// PDFs.

/// What a PDF image's dictionary says.
struct ImageDict<'a> {
    head: &'a [u8],
    width: u32,
    height: u32,
}

impl<'a> ImageDict<'a> {
    fn of(head: &'a [u8]) -> Option<Self> {
        if !is_image(head) {
            return None;
        }
        let width = u32::try_from(int(head, b"/Width").or_else(|| int(head, b"/W"))?).ok()?;
        let height = u32::try_from(int(head, b"/Height").or_else(|| int(head, b"/H"))?).ok()?;
        fits(width, height).then_some(Self {
            head,
            width,
            height,
        })
    }
    fn pixels(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
    fn has(&self, name: &[u8]) -> bool {
        has_name(self.head, name)
    }
}

fn is_image(head: &[u8]) -> bool {
    has_name(head, b"/Image") && !has_name(head, b"/Form")
}

/// Whether `head` holds the name `name` whole (not the start of a longer
/// one).
fn has_name(head: &[u8], name: &[u8]) -> bool {
    let mut from = 0;
    while let Some(i) = super::find(&head[from..], name) {
        let end = from + i + name.len();
        if !head.get(end).is_some_and(|b| b.is_ascii_alphanumeric()) {
            return true;
        }
        from = end;
    }
    false
}

/// The integer after key `key` in a dictionary (direct values only).
fn int(head: &[u8], key: &[u8]) -> Option<i64> {
    let mut from = 0;
    while let Some(i) = super::find(&head[from..], key) {
        let mut at = from + i + key.len();
        from = at;
        if head.get(at).is_some_and(|b| b.is_ascii_alphanumeric()) {
            continue;
        }
        while head.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        let start = at;
        if head.get(at) == Some(&b'-') {
            at += 1;
        }
        while head.get(at).is_some_and(u8::is_ascii_digit) && at - start < 12 {
            at += 1;
        }
        let n: i64 = std::str::from_utf8(&head[start..at]).ok()?.parse().ok()?;
        // `12 0 R`: a reference, which isn't followed here.
        let rest = &head[at..head.len().min(at + 8)];
        let rest = std::str::from_utf8(rest).unwrap_or("");
        let mut words = rest.split_ascii_whitespace();
        if let (Some(g), Some(r)) = (words.next(), words.next())
            && g.chars().all(|c| c.is_ascii_digit())
            && r.starts_with('R')
        {
            return None;
        }
        return Some(n);
    }
    None
}

/// How many of a PDF's images are pages (or much of one), and whether its
/// streams are encrypted: what tells a scan apart.
pub(super) fn pdf_page_images(pdf: &[u8]) -> usize {
    if super::find(pdf, b"/Encrypt").is_some() {
        return 0;
    }
    RawStreams::new(pdf)
        .filter_map(|(head, _)| ImageDict::of(head))
        .filter(|d| d.pixels() >= PAGE_PIXELS)
        .count()
}

/// The images of a scanned PDF that are pages, up to `max` of them,
/// decoded; those in encodings not read here (JBIG2, JPEG 2000…) left out.
/// What they inflate is taken from `inflate` (each at most
/// `MAX_INFLATED`), and at most `max` images more than are decoded are
/// tried: a PDF of thousands of page-sized images that each inflate and
/// then fail would otherwise be inflated whole, each in turn.
pub(super) fn pdf_pictures(
    pdf: &[u8],
    max: usize,
    inflate: &mut u64,
    mut each: impl FnMut(Gray) -> bool,
) {
    if super::find(pdf, b"/Encrypt").is_some() {
        return;
    }
    let mut done = 0;
    let mut tried = 0;
    for (head, data) in RawStreams::new(pdf) {
        if done >= max || tried >= max.saturating_mul(2).max(MIN_TRIES) || *inflate == 0 {
            break;
        }
        let Some(dict) = ImageDict::of(head) else {
            continue;
        };
        if dict.pixels() < PAGE_PIXELS {
            continue;
        }
        tried += 1;
        let Some(gray) = decode_pdf_image(&dict, data, inflate) else {
            continue;
        };
        done += 1;
        if !each(gray) {
            break;
        }
    }
}

/// The filters a stream's data goes through, in order.
fn filters(head: &[u8]) -> Vec<&'static str> {
    // In the order written: find each filter's position.
    const NAMES: [(&[u8], &str); 12] = [
        (b"/FlateDecode", "flate"),
        (b"/Fl", "flate"),
        (b"/DCTDecode", "dct"),
        (b"/DCT", "dct"),
        (b"/CCITTFaxDecode", "ccitt"),
        (b"/CCF", "ccitt"),
        (b"/JBIG2Decode", "other"),
        (b"/JPXDecode", "other"),
        (b"/LZWDecode", "other"),
        (b"/RunLengthDecode", "other"),
        (b"/ASCII85Decode", "other"),
        (b"/ASCIIHexDecode", "other"),
    ];
    let Some(at) = super::find(head, b"/Filter") else {
        return Vec::new();
    };
    let rest = &head[at + 7..];
    // A name, or an array of them.
    let end = if rest.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'[') {
        rest.iter().position(|&b| b == b']').unwrap_or(rest.len())
    } else {
        rest.iter()
            .enumerate()
            .skip_while(|(_, b)| b.is_ascii_whitespace())
            .skip(1)
            .find(|(_, b)| matches!(b, b'/' | b'>' | b'[' | b' ' | b'\n' | b'\r'))
            .map_or(rest.len(), |(i, _)| i)
    };
    let span = &rest[..end];
    let mut found: Vec<(usize, &'static str)> = Vec::new();
    for (name, kind) in NAMES {
        let mut from = 0;
        while let Some(i) = super::find(&span[from..], name) {
            let pos = from + i;
            let after = span.get(pos + name.len());
            from = pos + name.len();
            if after.is_some_and(|b| b.is_ascii_alphanumeric()) {
                continue;
            }
            if !found.iter().any(|(p, _)| *p == pos) {
                found.push((pos, kind));
            }
        }
    }
    found.sort_by_key(|(p, _)| *p);
    found.into_iter().map(|(_, k)| k).collect()
}

/// `data` inflated, up to `limit` bytes and what is left of `allowance`,
/// which pays for them.
fn inflate(data: &[u8], limit: u64, allowance: &mut u64) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let read = flate2::read::ZlibDecoder::new(data)
        .take(limit.min(*allowance))
        .read_to_end(&mut out);
    *allowance = allowance.saturating_sub(out.len() as u64);
    // Damaged streams often still give most rows.
    (read.is_ok() || !out.is_empty()).then_some(out)
}

fn decode_pdf_image(d: &ImageDict, data: &[u8], allowance: &mut u64) -> Option<Gray> {
    let filters = filters(d.head);
    // A scan's image is deflated once, if at all, then perhaps JPEG or
    // fax: filters stacked deeper are not what scanners write, and each
    // flate could inflate again what the last one did.
    if filters.len() > 2 || filters.iter().filter(|f| **f == "flate").count() > 1 {
        return None;
    }
    let image_mask = super::find(d.head, b"/ImageMask true").is_some()
        || super::find(d.head, b"/IM true").is_some();
    let inverted = decode_inverted(d.head);
    if d.has(b"/Indexed") || d.has(b"/Separation") || d.has(b"/DeviceN") {
        return None;
    }
    let bpc = if image_mask {
        1
    } else {
        int(d.head, b"/BitsPerComponent")
            .or_else(|| int(d.head, b"/BPC"))
            .unwrap_or(8)
    };
    let mut bytes: std::borrow::Cow<[u8]> = std::borrow::Cow::Borrowed(data);
    // What the samples come to at most: four components of `bpc` bits a
    // pixel, and a predictor's byte a row.
    let sample_bits = 4 * bpc.clamp(1, 16) as u64;
    let limit = ((u64::from(d.width) * sample_bits).div_ceil(8) * u64::from(d.height)
        + u64::from(d.height)
        + 1024)
        .min(super::MAX_INFLATED);
    for (i, f) in filters.iter().enumerate() {
        let last = i + 1 == filters.len();
        match *f {
            "flate" => {
                bytes = std::borrow::Cow::Owned(inflate(&bytes, limit, allowance)?);
                if let Some(p) = int(d.head, b"/Predictor")
                    && p >= 2
                {
                    let colors = int(d.head, b"/Colors").unwrap_or(1).clamp(1, 4) as usize;
                    let columns = int(d.head, b"/Columns")
                        .unwrap_or(i64::from(d.width))
                        .clamp(1, i64::from(MAX_SIDE)) as usize;
                    let pbpc = int(d.head, b"/BitsPerComponent").unwrap_or(8).clamp(1, 16) as usize;
                    bytes = std::borrow::Cow::Owned(unpredict(&bytes, p, colors, columns, pbpc)?);
                }
            }
            "dct" if last => return dct(&bytes, inverted),
            "ccitt" if last => return ccitt(d, &bytes, inverted),
            _ => return None,
        }
    }
    raw_samples(d, &bytes, bpc, image_mask, inverted)
}

/// Whether `/Decode [1 0]` turns the samples around.
fn decode_inverted(head: &[u8]) -> bool {
    let Some(at) = super::find(head, b"/Decode").filter(|&at| {
        // `/DecodeParms` is another key.
        !head.get(at + 7).is_some_and(|b| b.is_ascii_alphabetic())
    }) else {
        return false;
    };
    let rest = &head[at + 7..head.len().min(at + 40)];
    let text = String::from_utf8_lossy(rest);
    let inner = text.trim_start().strip_prefix('[').unwrap_or("");
    let mut nums = inner.split(|c: char| c.is_whitespace() || c == ']');
    let first = nums.find(|s| !s.is_empty());
    let second = nums.find(|s| !s.is_empty());
    matches!(
        (first.and_then(|s| s.parse::<f32>().ok()), second.and_then(|s| s.parse::<f32>().ok())),
        (Some(a), Some(b)) if a > b
    )
}

/// Undoes a predictor: PNG's (10–15, a filter byte a row) or TIFF's (2,
/// eight-bit samples only).
fn unpredict(
    data: &[u8],
    predictor: i64,
    colors: usize,
    columns: usize,
    bpc: usize,
) -> Option<Vec<u8>> {
    let bpp = (colors * bpc).div_ceil(8).max(1);
    let row = (columns * colors * bpc).div_ceil(8);
    if predictor == 2 {
        if bpc != 8 {
            return None;
        }
        let mut out = data.to_vec();
        for r in out.chunks_mut(row) {
            for i in bpp..r.len() {
                r[i] = r[i].wrapping_add(r[i - bpp]);
            }
        }
        return Some(out);
    }
    if predictor < 10 {
        return Some(data.to_vec());
    }
    let mut out = Vec::with_capacity(data.len() / (row + 1) * row);
    let mut prev = vec![0u8; row];
    for chunk in data.chunks(row + 1) {
        if chunk.len() < 2 {
            break;
        }
        let filter = chunk[0];
        let mut cur = chunk[1..].to_vec();
        cur.resize(row, 0);
        for i in 0..row {
            let left = if i >= bpp { cur[i - bpp] } else { 0 };
            let up = prev[i];
            let up_left = if i >= bpp { prev[i - bpp] } else { 0 };
            cur[i] = cur[i].wrapping_add(match filter {
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => paeth(left, up, up_left),
                _ => 0,
            });
        }
        out.extend_from_slice(&cur);
        prev = cur;
    }
    Some(out)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = i16::from(a) + i16::from(b) - i16::from(c);
    let (pa, pb, pc) = (
        (p - i16::from(a)).abs(),
        (p - i16::from(b)).abs(),
        (p - i16::from(c)).abs(),
    );
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

fn dct(bytes: &[u8], inverted: bool) -> Option<Gray> {
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Jpeg);
    reader.limits(limits());
    let image = reader.decode().ok()?;
    let mut pixels = image.to_luma8();
    if inverted {
        image::imageops::invert(&mut pixels);
    }
    let (width, height) = pixels.dimensions();
    Some(Gray {
        width,
        height,
        pixels: pixels.into_raw(),
    })
}

fn ccitt(d: &ImageDict, bytes: &[u8], inverted: bool) -> Option<Gray> {
    let k = int(d.head, b"/K").unwrap_or(0);
    let columns = int(d.head, b"/Columns").unwrap_or(1728);
    let rows = int(d.head, b"/Rows").unwrap_or(i64::from(d.height));
    let black_is_1 = super::find(d.head, b"/BlackIs1 true").is_some();
    let width = u16::try_from(columns).ok().filter(|&w| w > 0)?;
    let height = u16::try_from(rows).ok().filter(|&h| h > 0)?;
    // What the parameters say, not the image's dictionary: within the same
    // bounds before anything is allocated for it.
    if !fits(u32::from(width), u32::from(height)) {
        return None;
    }
    let mut pixels: Vec<u8> = Vec::with_capacity(usize::from(width) * usize::from(height));
    let mut lines = 0usize;
    let mut line = |transitions: &[u32]| {
        if lines >= usize::from(height) {
            return;
        }
        lines += 1;
        pixels.extend(fax::decoder::pels(transitions, u32::from(width)).map(|c| {
            let bit = (c == fax::Color::Black) == black_is_1;
            let gray = if bit { 255 } else { 0 };
            if inverted { 255 - gray } else { gray }
        }));
    };
    let bytes = bytes.iter().copied();
    if k < 0 {
        fax::decoder::decode_g4(bytes, u32::from(width), Some(u32::from(height)), &mut line)?;
    } else if k == 0 {
        // A damaged or unended run still gives the rows before.
        let _ = fax::decoder::decode_g3(bytes, &mut line);
    } else {
        return None;
    }
    let width = u32::from(width);
    let height = (pixels.len() / width as usize) as u32;
    pixels.truncate(width as usize * height as usize);
    (height > 0).then_some(Gray {
        width,
        height,
        pixels,
    })
}

/// Samples as they are (after Flate): gray, RGB or CMYK, 1 to 16 bits.
fn raw_samples(d: &ImageDict, bytes: &[u8], bpc: i64, mask: bool, inverted: bool) -> Option<Gray> {
    let bpc = usize::try_from(bpc)
        .ok()
        .filter(|b| matches!(b, 1 | 2 | 4 | 8 | 16))?;
    let (w, h) = (d.width as usize, d.height as usize);
    let row_bytes = |comps: usize| (w * comps * bpc).div_ceil(8);
    let comps = if mask {
        1
    } else if d.has(b"/DeviceRGB") || d.has(b"/CalRGB") || d.has(b"/Lab") {
        3
    } else if d.has(b"/DeviceCMYK") {
        4
    } else if d.has(b"/DeviceGray") || d.has(b"/CalGray") {
        1
    } else {
        // An ICC profile's (or one by reference): by the samples' size.
        [1, 3, 4]
            .into_iter()
            .find(|&c| row_bytes(c) * h == bytes.len())
            .or_else(|| {
                [4, 3, 1]
                    .into_iter()
                    .find(|&c| row_bytes(c) * h <= bytes.len())
            })?
    };
    let row = row_bytes(comps);
    let rows = (bytes.len() / row.max(1)).min(h);
    if rows == 0 {
        return None;
    }
    let max = ((1u32 << bpc) - 1) as f32;
    let sample = |r: &[u8], i: usize| -> u8 {
        let v = match bpc {
            8 => return r[i],
            16 => u32::from(r[i * 2]) << 8 | u32::from(r[i * 2 + 1]),
            _ => {
                let bit = i * bpc;
                let byte = r[bit / 8];
                let shift = 8 - bpc - (bit % 8);
                u32::from((byte >> shift) & ((1u8 << bpc) - 1))
            }
        };
        if bpc == 16 {
            (v >> 8) as u8
        } else {
            (v as f32 * 255. / max).round() as u8
        }
    };
    let mut pixels = Vec::with_capacity(w * rows);
    for r in bytes.chunks(row).take(rows) {
        for x in 0..w {
            let g = match comps {
                1 => sample(r, x),
                3 => {
                    let (red, green, blue) = (
                        u32::from(sample(r, x * 3)),
                        u32::from(sample(r, x * 3 + 1)),
                        u32::from(sample(r, x * 3 + 2)),
                    );
                    ((red * 299 + green * 587 + blue * 114) / 1000) as u8
                }
                _ => {
                    let (c, m, y, k) = (
                        u32::from(sample(r, x * 4)),
                        u32::from(sample(r, x * 4 + 1)),
                        u32::from(sample(r, x * 4 + 2)),
                        u32::from(sample(r, x * 4 + 3)),
                    );
                    let ink = (c * 30 + m * 59 + y * 11) / 100 + k;
                    255 - ink.min(255) as u8
                }
            };
            pixels.push(if inverted { 255 - g } else { g });
        }
    }
    Some(Gray {
        width: d.width,
        height: rows as u32,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionaries_are_read() {
        let head = b"obj << /Type /XObject /Subtype /Image /Width 2480 /Height 3508 /BitsPerComponent 1 /ColorSpace /DeviceGray /Filter [/FlateDecode /CCITTFaxDecode] /DecodeParms [null << /K -1 /Columns 2480 >>] /Length 9 0 R";
        let d = ImageDict::of(head).unwrap();
        assert_eq!((d.width, d.height), (2480, 3508));
        assert_eq!(filters(head), ["flate", "ccitt"]);
        assert_eq!(int(head, b"/Length"), None);
        assert_eq!(int(head, b"/K"), Some(-1));
        assert_eq!(filters(b"/Filter /DCTDecode /Width 3"), ["dct"]);
        assert!(!decode_inverted(head));
        assert!(decode_inverted(b"/Decode [ 1 0 ] /DecodeParms"));
        assert!(!decode_inverted(b"/DecodeParms << /K -1 >>"));
        // A form is not an image, nor is a huge one decoded.
        assert!(ImageDict::of(b"/Subtype /Form /Image /Width 9 /Height 9").is_none());
        assert!(ImageDict::of(b"/Subtype /Image /Width 90000 /Height 90000").is_none());
    }

    /// A PDF of many page-sized images that each inflate a lot and then
    /// fail (a JPEG that isn't one) inflates no more than its allowance,
    /// tries only so many, and stacked flates aren't inflated at all.
    #[test]
    fn pdf_image_bombs_are_bounded() {
        use std::io::Write as _;
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        z.write_all(&vec![0u8; 48 << 20]).unwrap();
        let bomb = z.finish().unwrap();
        let mut pdf = b"%PDF-1.4\n".to_vec();
        for i in 0..200 {
            pdf.extend_from_slice(
                format!(
                    "{} 0 obj << /Type /XObject /Subtype /Image /Width 6000 /Height 6000 /BitsPerComponent 16 /ColorSpace /DeviceRGB /Filter [/FlateDecode /DCTDecode] /Length {} >>\nstream\n",
                    i + 1,
                    bomb.len()
                )
                .as_bytes(),
            );
            pdf.extend_from_slice(&bomb);
            pdf.extend_from_slice(b"\nendstream\nendobj\n");
        }
        let start = std::time::Instant::now();
        let mut left = 64u64 << 20;
        let mut decoded = 0;
        pdf_pictures(&pdf, 4, &mut left, |_| {
            decoded += 1;
            true
        });
        assert_eq!(decoded, 0);
        // Two streams' worth (32 MiB each) at most, then nothing left.
        assert_eq!(left, 0);
        assert!(start.elapsed() < std::time::Duration::from_secs(30));
        // Two flates in a row: not even tried.
        let head = b"/Subtype /Image /Width 600 /Height 600 /Filter [/FlateDecode /FlateDecode]";
        let mut allowance = 64u64 << 20;
        assert!(decode_pdf_image(&ImageDict::of(head).unwrap(), &bomb, &mut allowance).is_none());
        assert_eq!(allowance, 64 << 20);
    }

    #[test]
    fn png_predictors_are_undone() {
        // Two rows of three gray samples: Sub, then Up.
        let data = [1, 10, 5, 5, 2, 1, 1, 1];
        assert_eq!(
            unpredict(&data, 12, 1, 3, 8).unwrap(),
            [10, 15, 20, 11, 16, 21]
        );
    }

    #[test]
    fn raw_samples_become_gray() {
        let head = b"/Subtype /Image /Width 2 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8";
        let d = ImageDict::of(head).unwrap();
        let g = raw_samples(&d, &[255, 255, 255, 0, 0, 0], 8, false, false).unwrap();
        assert_eq!(g.pixels, [255, 0]);
        // One bit a pixel, eight to a byte, rows padded to a byte.
        let head =
            b"/Subtype /Image /Width 3 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 1";
        let d = ImageDict::of(head).unwrap();
        let g = raw_samples(&d, &[0b1010_0000, 0b0100_0000], 1, false, false).unwrap();
        assert_eq!(g.pixels, [255, 0, 255, 0, 255, 0]);
    }

    #[test]
    fn small_and_blank_pictures_are_left_out() {
        let blank = Gray {
            width: 100,
            height: 100,
            pixels: vec![255; 10_000],
        };
        assert!(for_ocr(blank).is_none());
        let mut pixels = vec![255; 10_000];
        pixels[5_050] = 0;
        let small = for_ocr(Gray {
            width: 100,
            height: 100,
            pixels,
        })
        .unwrap();
        assert_eq!((small.width, small.height), (200, 200));
        // A tiny PNG is a logo.
        let mut png = Vec::new();
        image::GrayImage::from_pixel(40, 40, image::Luma([0]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        assert!(decode_picture(&png).is_none());
        assert!(decode_picture(b"not a picture").is_none());
    }

    #[test]
    fn g4_fax_images_decode() {
        // A G4 image of 16×2 white pixels: two "vertical 0" codes.
        let head = b"/Subtype /Image /Width 16 /Height 2 /Filter /CCITTFaxDecode /DecodeParms << /K -1 /Columns 16 /Rows 2 >>";
        let d = ImageDict::of(head).unwrap();
        let g = ccitt(&d, &[0xC0, 0x04, 0x00, 0x40], false).unwrap();
        assert_eq!((g.width, g.height), (16, 2));
        assert!(g.pixels.iter().all(|&p| p == 255));
    }
}
