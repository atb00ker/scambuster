//! Cleans screenshots for reports.
//!
//! The picture is decoded and its pixels are encoded again, so metadata such as the place and the
//! device never passes. Hidden areas are painted over before that, so nothing is left under them.

use std::io::Cursor;
use std::sync::Arc;

use async_trait::async_trait;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits, Rgb, RgbImage, Rgba};
use scambuster_core::{
    DomainError, DomainResult, HiddenArea, Screenshot, ScreenshotCleaner, ScreenshotDraft,
};
use tokio::sync::Semaphore;

/// The most pixels a picture may have. A phone's camera takes about 12 million by default.
const PIXELS_MAX: u64 = 16_000_000;
/// The most memory one decoder may ask for.
const DECODER_MEMORY_MAX: u64 = 128 * 1024 * 1024;
/// Pictures cleaned at once. Each can take over 100 MB while it is open.
const CONCURRENT_MAX: usize = 2;
const HIDDEN_AREAS_MAX: usize = 50;
/// The longest side of the result, enough to read a phone screenshot.
const SIDE_MAX: u32 = 2400;
const QUALITY: u8 = 85;

#[derive(Clone)]
pub struct ImageCleaner {
    slots: Arc<Semaphore>,
}

impl Default for ImageCleaner {
    fn default() -> Self {
        Self {
            slots: Arc::new(Semaphore::new(CONCURRENT_MAX)),
        }
    }
}

#[async_trait]
impl ScreenshotCleaner for ImageCleaner {
    async fn clean(&self, draft: ScreenshotDraft) -> DomainResult<Screenshot> {
        let slot = Arc::clone(&self.slots)
            .acquire_owned()
            .await
            .map_err(|error| DomainError::internal("images.slots.closed", error))?;
        tokio::task::spawn_blocking(move || {
            // Held until the work ends, also when the request is gone by then.
            let _slot = slot;
            clean(&draft)
        })
        .await
        .map_err(|error| DomainError::internal("images.clean.failed", error))?
    }
}

fn invalid(message: &str) -> DomainError {
    DomainError::validation(message).with_field("screenshot")
}

fn clean(draft: &ScreenshotDraft) -> DomainResult<Screenshot> {
    if draft.hidden_areas.len() > HIDDEN_AREAS_MAX {
        return Err(invalid("Hide at most 50 areas in the screenshot."));
    }
    let mut picture = flatten(&decode(&draft.bytes)?);
    for area in &draft.hidden_areas {
        hide(&mut picture, *area)?;
    }
    let mut picture = DynamicImage::from(picture);
    if picture.width().max(picture.height()) > SIDE_MAX {
        picture = picture.resize(SIDE_MAX, SIDE_MAX, FilterType::Triangle);
    }
    let mut jpeg = Vec::new();
    picture
        .write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, QUALITY))
        .map_err(|error| DomainError::internal("images.encode.failed", error))?;
    Ok(Screenshot {
        jpeg,
        width: picture.width(),
        height: picture.height(),
    })
}

/// The picture as a browser displays it, turned by its orientation tag.
fn decode(bytes: &[u8]) -> DomainResult<DynamicImage> {
    let unreadable = |_| invalid("Use a PNG, JPEG or WebP picture.");
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| DomainError::internal("images.read.failed", error))?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(DECODER_MEMORY_MAX);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(unreadable)?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > PIXELS_MAX {
        return Err(invalid("Use a picture of at most 16 megapixels."));
    }
    let orientation = decoder.orientation().map_err(unreadable)?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(unreadable)?;
    picture.apply_orientation(orientation);
    Ok(picture)
}

/// Lays the picture on white. Dropping the alpha channel instead would show what transparent pixels
/// hide.
fn flatten(picture: &DynamicImage) -> RgbImage {
    let source = picture.to_rgba8();
    RgbImage::from_fn(source.width(), source.height(), |x, y| {
        let Rgba([red, green, blue, alpha]) = *source.get_pixel(x, y);
        let blend = |color: u8| {
            let mixed = u16::from(color) * u16::from(alpha) + 255 * (255 - u16::from(alpha));
            u8::try_from(mixed / 255).unwrap_or(u8::MAX)
        };
        Rgb([blend(red), blend(green), blend(blue)])
    })
}

/// Paints one area black. An area outside the picture is an error, because the person who drew it
/// expects something to be hidden.
fn hide(picture: &mut RgbImage, area: HiddenArea) -> DomainResult<()> {
    let right = area.left.saturating_add(area.width).min(picture.width());
    let bottom = area.top.saturating_add(area.height).min(picture.height());
    if area.left >= right || area.top >= bottom {
        return Err(invalid(
            "An area to hide is empty or outside the screenshot.",
        ));
    }
    for y in area.top..bottom {
        for x in area.left..right {
            picture.put_pixel(x, y, Rgb([0, 0, 0]));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use image::ImageFormat;
    use image::codecs::jpeg::JpegEncoder as Encoder;
    use image::{ImageEncoder, RgbaImage};

    use super::*;

    const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);

    fn png(picture: RgbaImage) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        picture
            .write_to(&mut bytes, ImageFormat::Png)
            .expect("encodes");
        bytes.into_inner()
    }

    fn opened(screenshot: &Screenshot) -> RgbImage {
        image::load_from_memory_with_format(&screenshot.jpeg, ImageFormat::Jpeg)
            .expect("a JPEG")
            .to_rgb8()
    }

    fn draft(bytes: Vec<u8>, hidden_areas: Vec<HiddenArea>) -> ScreenshotDraft {
        ScreenshotDraft {
            bytes,
            hidden_areas,
        }
    }

    fn message(result: DomainResult<Screenshot>) -> String {
        result.expect_err("refused").to_string()
    }

    #[tokio::test]
    async fn paints_over_a_hidden_area() {
        let area = HiddenArea {
            left: 32,
            top: 0,
            width: 1000,
            height: 64,
        };
        let bytes = png(RgbaImage::from_pixel(64, 64, RED));
        let result = ImageCleaner::default()
            .clean(draft(bytes, vec![area]))
            .await
            .expect("cleaned");
        let picture = opened(&result);
        assert!(picture.get_pixel(8, 32)[0] > 200);
        assert!(picture.get_pixel(56, 32)[0] < 20);
    }

    #[test]
    fn drops_metadata_and_applies_the_orientation() {
        // Exif with orientation 6: the camera was turned, so width and height swap.
        let exif = b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        let mut bytes = Vec::new();
        let mut encoder = Encoder::new(&mut bytes);
        encoder.set_exif_metadata(exif.to_vec()).expect("supported");
        let picture = RgbImage::from_pixel(40, 20, Rgb([9, 9, 9]));
        encoder
            .write_image(&picture, 40, 20, image::ExtendedColorType::Rgb8)
            .expect("encodes");
        let contains_exif = |bytes: &[u8]| bytes.windows(4).any(|part| part == b"Exif");
        assert!(contains_exif(&bytes));

        let result = clean(&draft(bytes, vec![])).expect("cleaned");
        assert_eq!((result.width, result.height), (20, 40));
        assert!(!contains_exif(&result.jpeg));
    }

    #[test]
    fn transparent_pixels_stay_hidden() {
        let bytes = png(RgbaImage::from_pixel(16, 16, Rgba([0, 0, 0, 0])));
        let picture = opened(&clean(&draft(bytes, vec![])).expect("cleaned"));
        assert!(picture.get_pixel(8, 8)[0] > 250);
    }

    #[test]
    fn shrinks_a_large_picture() {
        let bytes = png(RgbaImage::from_pixel(100, 4800, RED));
        let result = clean(&draft(bytes, vec![])).expect("cleaned");
        assert_eq!((result.width, result.height), (50, 2400));
    }

    #[test]
    fn refuses_what_it_cannot_clean() {
        let small = png(RgbaImage::from_pixel(8, 8, RED));
        let outside = HiddenArea {
            left: 8,
            top: 0,
            width: 4,
            height: 4,
        };
        assert!(message(clean(&draft(b"<svg/>".to_vec(), vec![]))).contains("PNG, JPEG or WebP"));
        assert!(message(clean(&draft(small[..40].to_vec(), vec![]))).contains("PNG, JPEG or WebP"));
        assert!(message(clean(&draft(small.clone(), vec![outside]))).contains("outside"));
        assert!(message(clean(&draft(small, vec![outside; 51]))).contains("at most 50"));
        let huge = png(RgbaImage::from_pixel(4001, 4000, RED));
        assert!(message(clean(&draft(huge, vec![]))).contains("16 megapixels"));
    }
}
