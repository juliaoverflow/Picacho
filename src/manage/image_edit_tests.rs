use super::*;

fn picture(w: u32, h: u32) -> RgbaImage {
    RgbaImage::from_fn(w, h, |x, y| Rgba([(x * 7) as u8, (y * 5) as u8, 200, 255]))
}

fn png(image: &RgbaImage) -> Vec<u8> {
    let mut out = Vec::new();
    image
        .write_to(&mut std::io::Cursor::new(&mut out), ImageFormat::Png)
        .unwrap();
    out
}

fn jpeg(image: &RgbaImage) -> Vec<u8> {
    let mut out = Vec::new();
    DynamicImage::ImageRgba8(image.clone())
        .to_rgb8()
        .write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(
            &mut out, 90,
        ))
        .unwrap();
    out
}

/// A JPEG with an APP1 EXIF segment (orientation `orientation`, and a GPS
/// pointer's worth of bytes) and a comment after its JFIF header.
fn jpeg_with_exif(image: &RgbaImage, orientation: u16) -> Vec<u8> {
    let plain = jpeg(image);
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"MM\0\x2a\0\0\0\x08");
    tiff.extend_from_slice(&2u16.to_be_bytes());
    // Orientation, SHORT, 1.
    tiff.extend_from_slice(&0x0112u16.to_be_bytes());
    tiff.extend_from_slice(&3u16.to_be_bytes());
    tiff.extend_from_slice(&1u32.to_be_bytes());
    tiff.extend_from_slice(&orientation.to_be_bytes());
    tiff.extend_from_slice(&[0, 0]);
    // GPSInfo, LONG, 1 (pointing nowhere useful; only its presence matters).
    tiff.extend_from_slice(&0x8825u16.to_be_bytes());
    tiff.extend_from_slice(&4u16.to_be_bytes());
    tiff.extend_from_slice(&1u32.to_be_bytes());
    tiff.extend_from_slice(&0u32.to_be_bytes());
    tiff.extend_from_slice(&0u32.to_be_bytes());
    tiff.extend_from_slice(b"GPS-SECRET-PLACE");
    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend_from_slice(&tiff);
    let mut out = plain[..2].to_vec();
    out.extend_from_slice(&[0xFF, 0xE1]);
    out.extend_from_slice(&((app1.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(&app1);
    let comment = b"taken at home";
    out.extend_from_slice(&[0xFF, 0xFE]);
    out.extend_from_slice(&((comment.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(comment);
    out.extend_from_slice(&plain[2..]);
    out
}

fn decoded(bytes: &[u8]) -> RgbaImage {
    image::load_from_memory(bytes).unwrap().to_rgba8()
}

#[test]
fn areas_are_ordered_clamped_and_cover_every_pixel_they_touch() {
    let a = Area::between((0.8, 1.4), (0.2, -0.1));
    assert_eq!((a.x, a.y), (0.2, 0.));
    assert!((a.w - 0.6).abs() < 1e-6 && (a.h - 1.).abs() < 1e-6);
    // 0.25..0.55 of 10 pixels touches pixels 2 to 5.
    let b = Area {
        x: 0.25,
        y: 0.25,
        w: 0.3,
        h: 0.3,
    };
    assert_eq!(b.pixels(10, 10), (2, 2, 6, 6));
    assert!(Area::between((0.5, 0.5), (0.501, 0.9)).is_tiny());
}

#[test]
fn redaction_is_solid_black_in_the_file_written() {
    let source = png(&picture(40, 30));
    let area = Area::between((0.25, 0.), (0.75, 0.5));
    let edited = apply(&source, &[Mark::Redact(area)]).unwrap();
    assert_eq!(edited.extension, "png");
    let out = decoded(&edited.bytes);
    assert_eq!(out.dimensions(), (40, 30));
    for y in 0..15 {
        for x in 10..30 {
            assert_eq!(out.get_pixel(x, y).0, [0, 0, 0, 255], "({x}, {y})");
        }
    }
    assert_ne!(out.get_pixel(5, 20).0, [0, 0, 0, 255]);
}

#[test]
fn a_redacted_jpeg_keeps_nothing_of_its_metadata_or_thumbnail() {
    let source = jpeg_with_exif(&picture(64, 48), 1);
    let edited = apply(
        &source,
        &[Mark::Redact(Area::between((0., 0.), (0.5, 0.5)))],
    )
    .unwrap();
    assert_eq!(edited.extension, "jpg");
    let bytes = &edited.bytes;
    assert!(!bytes.windows(4).any(|w| w == b"Exif"));
    assert!(!bytes.windows(16).any(|w| w == b"GPS-SECRET-PLACE"));
    let out = decoded(bytes);
    // Encoded again, so near black rather than exactly.
    let p = out.get_pixel(10, 10).0;
    assert!(p[0] < 12 && p[1] < 12 && p[2] < 12, "{p:?}");
}

#[test]
fn highlighting_tints_and_crop_comes_last() {
    let white = RgbaImage::from_pixel(20, 20, Rgba([255, 255, 255, 255]));
    let marks = [
        Mark::Highlight(Area::between((0., 0.), (1., 0.5))),
        Mark::Crop(Area::between((0., 0.), (0.5, 1.))),
        // The last crop counts.
        Mark::Crop(Area::between((0.25, 0.25), (0.75, 0.75))),
    ];
    let out = decoded(&apply(&png(&white), &marks).unwrap().bytes);
    assert_eq!(out.dimensions(), (10, 10));
    assert_eq!(out.get_pixel(0, 0).0, [255, 221, 0, 255]);
    assert_eq!(out.get_pixel(0, 9).0, [255, 255, 255, 255]);
}

#[test]
fn an_arrow_is_drawn_in_its_colour_with_its_head_at_the_end() {
    let white = RgbaImage::from_pixel(200, 200, Rgba([255, 255, 255, 255]));
    let mut canvas = white.clone();
    draw(
        &mut canvas,
        &[Mark::Arrow {
            from: (0.1, 0.5),
            to: (0.9, 0.5),
        }],
    );
    // On the line, and inside the head near its tip.
    assert_eq!(canvas.get_pixel(100, 100).0, [226, 35, 35, 255]);
    assert_eq!(canvas.get_pixel(172, 100).0, [226, 35, 35, 255]);
    // The head is wider than the line.
    assert_eq!(canvas.get_pixel(170, 104).0, [226, 35, 35, 255]);
    assert_eq!(canvas.get_pixel(100, 104).0, [255, 255, 255, 255]);
    assert_eq!(canvas.get_pixel(100, 20).0, [255, 255, 255, 255]);
}

#[test]
fn other_formats_become_png_and_are_renamed() {
    let mut gif = Vec::new();
    DynamicImage::ImageRgba8(picture(8, 8))
        .write_to(&mut std::io::Cursor::new(&mut gif), ImageFormat::Gif)
        .unwrap();
    let edited = apply(&gif, &[]).unwrap();
    assert_eq!(edited.extension, "png");
    assert_eq!(edited_name("anim.gif", edited.extension), "anim.png");
    assert_eq!(edited_name("shot.PNG", "png"), "shot.PNG");
    assert_eq!(edited_name("photo.jpeg", "jpg"), "photo.jpeg");
    assert_eq!(edited_name("noext", "png"), "noext.png");
    assert!(editable("Screen Shot.PNG") && editable("a.jpeg") && !editable("doc.pdf"));
}

#[test]
fn stripping_a_jpeg_keeps_its_pixels_and_drops_exif_and_comments() {
    let source = jpeg_with_exif(&picture(32, 32), 1);
    let stripped = strip_details(&source).unwrap();
    assert!(!stripped.windows(4).any(|w| w == b"Exif"));
    assert!(!stripped.windows(13).any(|w| w == b"taken at home"));
    // Losslessly: the same picture as the original.
    assert_eq!(decoded(&stripped), decoded(&source));
    // Nothing more to take out.
    assert!(strip_details(&stripped).is_none());
}

#[test]
fn a_turned_jpeg_is_turned_for_good_when_stripped() {
    // Orientation 6: shown turned a quarter clockwise.
    let source = jpeg_with_exif(&picture(40, 20), 6);
    let stripped = strip_details(&source).unwrap();
    assert!(!stripped.windows(4).any(|w| w == b"Exif"));
    assert_eq!(decoded(&stripped).dimensions(), (20, 40));
}

#[test]
fn stripping_a_png_drops_text_exif_and_time() {
    let mut source = png(&picture(4, 4));
    let chunk = |kind: &[u8], data: &[u8]| {
        let mut c = (data.len() as u32).to_be_bytes().to_vec();
        c.extend_from_slice(kind);
        c.extend_from_slice(data);
        // The CRC isn't checked by the stripper.
        c.extend_from_slice(&[0; 4]);
        c
    };
    // After IHDR (8 + 25 bytes).
    let mut extra = chunk(b"tEXt", b"Comment\0secret");
    extra.extend(chunk(b"eXIf", b"MM\0*GPS"));
    source.splice(33..33, extra);
    let stripped = strip_details(&source).unwrap();
    assert!(!stripped.windows(6).any(|w| w == b"secret"));
    assert!(!stripped.windows(4).any(|w| w == b"eXIf"));
    assert_eq!(stripped, png(&picture(4, 4)));
    assert!(strip_details(&stripped).is_none());
}

#[test]
fn stripping_a_webp_drops_exif_and_clears_its_flag() {
    let chunk = |kind: &[u8], data: &[u8]| {
        let mut c = kind.to_vec();
        c.extend_from_slice(&(data.len() as u32).to_le_bytes());
        c.extend_from_slice(data);
        if data.len() % 2 == 1 {
            c.push(0);
        }
        c
    };
    let mut body = b"WEBP".to_vec();
    body.extend(chunk(b"VP8X", &[0x08 | 0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
    body.extend(chunk(b"VP8L", b"pixels"));
    body.extend(chunk(b"EXIF", b"GPS here"));
    body.extend(chunk(b"XMP ", b"<x/>"));
    let mut source = b"RIFF".to_vec();
    source.extend_from_slice(&(body.len() as u32).to_le_bytes());
    source.extend(body);
    let stripped = strip_details(&source).unwrap();
    assert!(!stripped.windows(8).any(|w| w == b"GPS here"));
    assert_eq!(stripped[20], 0, "VP8X flags");
    let size = u32::from_le_bytes(stripped[4..8].try_into().unwrap()) as usize;
    assert_eq!(size + 8, stripped.len());
}

#[test]
fn the_preview_is_turned_and_scaled() {
    let source = jpeg_with_exif(&picture(400, 100), 6);
    let (shown, size) = preview(&source, 50).unwrap();
    assert_eq!(size, (100, 400));
    let (w, h) = decoded(&shown).dimensions();
    assert_eq!(h, 50);
    assert!((12..=13).contains(&w), "{w}");
}
