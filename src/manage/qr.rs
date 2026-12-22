//! The QR codes in a picture: a Tuta contact's key code the person chose
//! (`tuta_security`), or a stranger's picture in mail (`device_codes`).

/// The longest text taken from a code.
pub const MAX_TEXT: usize = 4096;
/// A picture is scaled down to this many pixels a side before it's
/// searched: a code from a screen or a phone's camera still reads.
const SEARCHED_SIDE: u32 = 1600;
/// The most codes in one picture tried.
const MOST_CODES: usize = 8;
/// The fewest pixels a side a code takes: 21 modules.
const LEAST_SIDE: u32 = 21;

/// The largest picture decoded.
#[derive(Clone, Copy)]
pub struct Limits {
    pub side: u32,
    pub memory: u64,
}

/// The texts of the codes in the picture `bytes` are; `None` where they
/// aren't a picture that can be read within `limits`.
pub fn texts(bytes: &[u8], limits: Limits) -> Option<Vec<String>> {
    // Decoders read what the picture says: a panic in one is no code.
    std::panic::catch_unwind(|| read(bytes, limits))
        .ok()
        .flatten()
}

fn read(bytes: &[u8], limits: Limits) -> Option<Vec<String>> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut within = image::Limits::default();
    within.max_image_width = Some(limits.side);
    within.max_image_height = Some(limits.side);
    within.max_alloc = Some(limits.memory);
    reader.limits(within);
    let picture = reader.decode().ok()?;
    if picture.width().min(picture.height()) < LEAST_SIDE {
        return Some(Vec::new());
    }
    let picture = if picture.width().max(picture.height()) > SEARCHED_SIDE {
        picture.resize(
            SEARCHED_SIDE,
            SEARCHED_SIDE,
            image::imageops::FilterType::Triangle,
        )
    } else {
        picture
    };
    let grey = on_white(picture);
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(
        grey.width() as usize,
        grey.height() as usize,
        |x, y| grey.get_pixel(x as u32, y as u32)[0],
    );
    Some(
        prepared
            .detect_grids()
            .into_iter()
            .take(MOST_CODES)
            .filter_map(|grid| grid.decode().ok())
            .map(|(_, text)| text)
            .filter(|text| text.len() <= MAX_TEXT)
            .collect(),
    )
}

/// Grey, with what's transparent white as the page behind it: transparent
/// pixels are usually stored black, which would hide a code among them.
fn on_white(picture: image::DynamicImage) -> image::GrayImage {
    if !picture.color().has_alpha() {
        return picture.into_luma8();
    }
    let picture = picture.into_luma_alpha8();
    image::GrayImage::from_fn(picture.width(), picture.height(), |x, y| {
        let [grey, alpha] = picture.get_pixel(x, y).0;
        let (grey, alpha) = (u32::from(grey), u32::from(alpha));
        image::Luma([((grey * alpha + 255 * (255 - alpha)) / 255) as u8])
    })
}

#[cfg(test)]
pub(crate) mod testing {
    /// A PNG of the codes for `texts`, side by side, `scale` pixels a module.
    pub fn picture(texts: &[&str], scale: u32) -> Vec<u8> {
        png(image::DynamicImage::ImageLuma8(drawn(texts, scale)))
    }

    pub fn png(picture: image::DynamicImage) -> Vec<u8> {
        let mut png = Vec::new();
        picture
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        png
    }

    pub fn drawn(texts: &[&str], scale: u32) -> image::GrayImage {
        let codes: Vec<qrcode::QrCode> = texts
            .iter()
            .map(|t| qrcode::QrCode::new(t.as_bytes()).unwrap())
            .collect();
        let quiet = 4;
        let side = codes
            .iter()
            .map(|c| c.width() as u32 + 2 * quiet)
            .max()
            .unwrap();
        let width = side * codes.len() as u32;
        let mut img = image::GrayImage::from_pixel(width * scale, side * scale, image::Luma([255]));
        for (n, code) in codes.iter().enumerate() {
            let w = code.width();
            for (i, c) in code.to_colors().into_iter().enumerate() {
                if c != qrcode::Color::Dark {
                    continue;
                }
                let (x, y) = (
                    (i % w) as u32 + quiet + n as u32 * side,
                    (i / w) as u32 + quiet,
                );
                for dy in 0..scale {
                    for dx in 0..scale {
                        img.put_pixel(x * scale + dx, y * scale + dy, image::Luma([0]));
                    }
                }
            }
        }
        img
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    const LIMITS: Limits = Limits {
        side: 2000,
        memory: 32 * 1024 * 1024,
    };

    #[test]
    fn every_code_is_read() {
        let mut found = texts(&testing::picture(&["one", "two"], 6), LIMITS).unwrap();
        found.sort();
        assert_eq!(found, ["one", "two"]);
    }

    #[test]
    fn a_code_on_a_transparent_background_is_read() {
        let drawn = testing::drawn(&["clear"], 6);
        let clear = image::GrayAlphaImage::from_fn(drawn.width(), drawn.height(), |x, y| {
            image::LumaA([0, 255 - drawn.get_pixel(x, y)[0]])
        });
        let png = testing::png(image::DynamicImage::ImageLumaA8(clear));
        assert_eq!(texts(&png, LIMITS).unwrap(), ["clear"]);
    }

    #[test]
    fn pictures_past_the_limits_arent_decoded() {
        let png = testing::picture(&["one"], 6);
        assert!(texts(&png, Limits { side: 50, ..LIMITS }).is_none());
        assert!(texts(b"not a picture", LIMITS).is_none());
        assert!(texts(&png[..png.len() / 2], LIMITS).is_none());
    }
}
