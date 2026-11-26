//! Unified image decoding for PNG, JPEG, WebP, and JPEG XL.
//!
//! JPEG XL is decoded in-process with pure-Rust `jxl-oxide`. Rendered samples
//! are requested in sRGB and converted to the 8-bit RGB/RGBA images used by
//! the rest of GridForge. 8-bit sources take a direct u8 path; higher bit
//! depths are streamed as u16 and rounded down to 8 bits.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use image::{DynamicImage, Rgb, RgbImage, Rgba, RgbaImage};
use jxl_oxide::{EnumColourEncoding, JxlImage, RenderingIntent};

const MAX_DECODE_DIMENSION: u32 = 32_768;
const MAX_DECODE_PIXELS: u64 = 250_000_000;

pub const JXL_MIME: &str = "image/jxl";

pub fn is_jxl(bytes: &[u8]) -> bool {
    is_jxl_codestream(bytes) || is_jxl_container(bytes)
}

fn is_jxl_codestream(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0x0A])
}

fn is_jxl_container(bytes: &[u8]) -> bool {
    bytes.starts_with(&[
        0x00, 0x00, 0x00, 0x0C, b'J', b'X', b'L', b' ', 0x0D, 0x0A, 0x87, 0x0A,
    ])
}

pub fn detect_mime(bytes: &[u8]) -> &'static str {
    if is_jxl(bytes) {
        return JXL_MIME;
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return "image/png";
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "image/jpeg";
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return "image/webp";
    }
    "application/octet-stream"
}

pub fn decode_file(path: &Path) -> Result<DynamicImage, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("Could not read {}: {error}", path.display()))?;
    let is_jxl_extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("jxl"));
    if is_jxl(&bytes) || is_jxl_extension {
        decode_jxl(&bytes)
            .map_err(|error| format!("Could not decode {} as JPEG XL: {error}", path.display()))
    } else {
        image::load_from_memory(&bytes)
            .map_err(|error| format!("Could not decode {}: {error}", path.display()))
    }
}

pub fn decode_bytes(bytes: &[u8], label: &str) -> Result<DynamicImage, String> {
    if is_jxl(bytes) {
        decode_jxl(bytes).map_err(|error| format!("Could not decode {label} as JPEG XL: {error}"))
    } else {
        image::load_from_memory(bytes).map_err(|error| format!("Could not decode {label}: {error}"))
    }
}

/// Decode an image and, when cheaply available from the same decode pass,
/// return its embedded physical resolution.
pub fn decode_bytes_with_ppi(
    bytes: &[u8],
    label: &str,
) -> Result<(DynamicImage, Option<f64>), String> {
    if is_jxl(bytes) {
        let image = open_jxl(bytes)
            .map_err(|error| format!("Could not decode {label} as JPEG XL: {error}"))?;
        let ppi = crate::grid::jxl_pixels_per_inch_from_image(&image);
        let decoded = render_jxl(image)
            .map_err(|error| format!("Could not decode {label} as JPEG XL: {error}"))?;
        Ok((decoded, ppi))
    } else {
        let image = image::load_from_memory(bytes)
            .map_err(|error| format!("Could not decode {label}: {error}"))?;
        let ppi = if bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) {
            crate::grid::png_pixels_per_inch_from_bytes(bytes)
        } else {
            None
        };
        Ok((image, ppi))
    }
}

fn open_jxl(bytes: &[u8]) -> Result<JxlImage, String> {
    JxlImage::builder()
        .read(Cursor::new(bytes))
        .map_err(|error| error.to_string())
}

fn decode_jxl(bytes: &[u8]) -> Result<DynamicImage, String> {
    let image = open_jxl(bytes)?;
    render_jxl(image)
}

fn render_jxl(mut image: JxlImage) -> Result<DynamicImage, String> {
    let width = image.width();
    let height = image.height();
    if width == 0 || height == 0 {
        return Err("image has zero dimensions".to_owned());
    }
    if width > MAX_DECODE_DIMENSION || height > MAX_DECODE_DIMENSION {
        return Err(format!(
            "image dimensions {width}x{height} exceed the {MAX_DECODE_DIMENSION}px decode limit"
        ));
    }
    let pixel_count = u64::from(width) * u64::from(height);
    if pixel_count > MAX_DECODE_PIXELS {
        return Err(format!(
            "image has {pixel_count} pixels, above the {MAX_DECODE_PIXELS} pixel decode limit"
        ));
    }

    image.request_color_encoding(EnumColourEncoding::srgb(RenderingIntent::Relative));
    let format = image.pixel_format();
    if format.has_black() {
        return Err("CMYK JPEG XL could not be converted to RGB".to_owned());
    }
    let bits_per_sample = image.image_header().metadata.bit_depth.bits_per_sample();
    let render = image.render_frame(0).map_err(|error| error.to_string())?;
    let mut stream = render.stream();
    let stream_width = stream.width();
    let stream_height = stream.height();
    if stream_width == 0 || stream_height == 0 {
        return Err("rendered image has zero dimensions".to_owned());
    }
    let channels = stream.channels() as usize;
    if !matches!(channels, 1..=4) {
        return Err(format!("unsupported JPEG XL channel count {channels}"));
    }

    if bits_per_sample <= 8 {
        decode_rows_u8(&mut stream, stream_width, stream_height, channels)
    } else {
        decode_rows_u16(&mut stream, stream_width, stream_height, channels)
    }
    .map_err(|error| error.to_string())
}

fn decode_rows_u8(
    stream: &mut jxl_oxide::ImageStream<'_>,
    width: u32,
    height: u32,
    channels: usize,
) -> Result<DynamicImage, Box<dyn std::error::Error + Send + Sync>> {
    let row_len = (width as usize)
        .checked_mul(channels)
        .ok_or("JPEG XL row size overflow")?;
    let mut row = vec![0u8; row_len];
    match channels {
        3 => {
            let mut output = RgbImage::new(width, height);
            for y in 0..height {
                fill_row(stream, &mut row)?;
                for x in 0..width {
                    let i = x as usize * 3;
                    output.put_pixel(x, y, Rgb([row[i], row[i + 1], row[i + 2]]));
                }
            }
            Ok(DynamicImage::ImageRgb8(output))
        }
        4 => {
            let mut output = RgbaImage::new(width, height);
            for y in 0..height {
                fill_row(stream, &mut row)?;
                for x in 0..width {
                    let i = x as usize * 4;
                    output.put_pixel(x, y, Rgba([row[i], row[i + 1], row[i + 2], row[i + 3]]));
                }
            }
            Ok(DynamicImage::ImageRgba8(output))
        }
        1 => {
            let mut output = RgbImage::new(width, height);
            for y in 0..height {
                fill_row(stream, &mut row)?;
                for x in 0..width {
                    let value = row[x as usize];
                    output.put_pixel(x, y, Rgb([value, value, value]));
                }
            }
            Ok(DynamicImage::ImageRgb8(output))
        }
        2 => {
            let mut output = RgbaImage::new(width, height);
            for y in 0..height {
                fill_row(stream, &mut row)?;
                for x in 0..width {
                    let i = x as usize * 2;
                    let value = row[i];
                    output.put_pixel(x, y, Rgba([value, value, value, row[i + 1]]));
                }
            }
            Ok(DynamicImage::ImageRgba8(output))
        }
        _ => Err("unsupported JPEG XL channel count".into()),
    }
}

fn decode_rows_u16(
    stream: &mut jxl_oxide::ImageStream<'_>,
    width: u32,
    height: u32,
    channels: usize,
) -> Result<DynamicImage, Box<dyn std::error::Error + Send + Sync>> {
    let row_len = (width as usize)
        .checked_mul(channels)
        .ok_or("JPEG XL row size overflow")?;
    let mut row = vec![0u16; row_len];
    let to_u8 = |value: u16| ((u32::from(value) * 255 + 32_767) / 65_535) as u8;
    match channels {
        3 => {
            let mut output = RgbImage::new(width, height);
            for y in 0..height {
                fill_row(stream, &mut row)?;
                for x in 0..width {
                    let i = x as usize * 3;
                    output.put_pixel(
                        x,
                        y,
                        Rgb([to_u8(row[i]), to_u8(row[i + 1]), to_u8(row[i + 2])]),
                    );
                }
            }
            Ok(DynamicImage::ImageRgb8(output))
        }
        4 => {
            let mut output = RgbaImage::new(width, height);
            for y in 0..height {
                fill_row(stream, &mut row)?;
                for x in 0..width {
                    let i = x as usize * 4;
                    output.put_pixel(
                        x,
                        y,
                        Rgba([
                            to_u8(row[i]),
                            to_u8(row[i + 1]),
                            to_u8(row[i + 2]),
                            to_u8(row[i + 3]),
                        ]),
                    );
                }
            }
            Ok(DynamicImage::ImageRgba8(output))
        }
        1 => {
            let mut output = RgbImage::new(width, height);
            for y in 0..height {
                fill_row(stream, &mut row)?;
                for x in 0..width {
                    let value = to_u8(row[x as usize]);
                    output.put_pixel(x, y, Rgb([value, value, value]));
                }
            }
            Ok(DynamicImage::ImageRgb8(output))
        }
        2 => {
            let mut output = RgbaImage::new(width, height);
            for y in 0..height {
                fill_row(stream, &mut row)?;
                for x in 0..width {
                    let i = x as usize * 2;
                    let value = to_u8(row[i]);
                    output.put_pixel(x, y, Rgba([value, value, value, to_u8(row[i + 1])]));
                }
            }
            Ok(DynamicImage::ImageRgba8(output))
        }
        _ => Err("unsupported JPEG XL channel count".into()),
    }
}

fn fill_row<Sample: jxl_oxide::FrameBufferSample>(
    stream: &mut jxl_oxide::ImageStream<'_>,
    row: &mut [Sample],
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut filled = 0;
    while filled < row.len() {
        let written = stream.write_to_buffer(&mut row[filled..]);
        if written == 0 {
            return Err("JPEG XL stream ended before a complete row was decoded".into());
        }
        filled += written;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mime_by_magic() {
        assert_eq!(
            detect_mime(&[0x00, 0x00, 0x00, 0x0C, b'J', b'X', b'L', b' ', 0x0D, 0x0A, 0x87, 0x0A,]),
            JXL_MIME
        );
        assert_eq!(detect_mime(&[0xFF, 0x0A, 0x00]), JXL_MIME);
        assert_eq!(detect_mime(b"\x89PNG\r\n\x1a\n"), "image/png");
        assert_eq!(detect_mime(&[0xFF, 0xD8, 0xFF]), "image/jpeg");
    }
}
