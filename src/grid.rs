//! Grid calibration, sheet tiling, and PNG physical-resolution detection.

use std::fs::File;
use std::io::{BufReader, Cursor, Read};
use std::path::Path;

use jxl_oxide::{AuxBoxData, JxlImage};

use crate::model::MM_PER_INCH;

/// Compute source pixels-per-inch from two clicked grid intersections.
///
/// `squares` is the number of one-inch squares between the two points. The
/// points should lie on the same horizontal or vertical grid line for the most
/// accurate result; Euclidean distance is used so diagonal calibrations also
/// work when the caller supplies the diagonal square count.
pub fn calibration_ppi(ax: f64, ay: f64, bx: f64, by: f64, squares: f64) -> Option<f64> {
    if !ax.is_finite()
        || !ay.is_finite()
        || !bx.is_finite()
        || !by.is_finite()
        || !squares.is_finite()
        || squares <= 0.0
    {
        return None;
    }
    let distance_px = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
    if distance_px <= 0.5 {
        return None;
    }
    let ppi = distance_px / squares;
    if (5.0..=4000.0).contains(&ppi) {
        Some(ppi)
    } else {
        None
    }
}

pub fn calibration_distance_px(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt()
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub label: String,
    pub column: usize,
    pub row: usize,
}

/// Tile the physical board with printable sheets. The printable area is the
/// paper size minus a small non-printable margin on every edge, and adjacent
/// sheets overlap to allow taping the map together.
pub fn sheet_layout(
    board_w: f64,
    board_h: f64,
    paper_w: f64,
    paper_h: f64,
    overlap: f64,
) -> Vec<SheetRect> {
    let margin = 0.25;
    let printable_w = (paper_w - margin * 2.0).max(1.0);
    let printable_h = (paper_h - margin * 2.0).max(1.0);
    let overlap = overlap.max(0.0);
    let min_step_w = (printable_w - overlap).max(0.5);
    let min_step_h = (printable_h - overlap).max(0.5);
    let mut cols = ((board_w.max(0.1) - overlap) / min_step_w).ceil().max(1.0) as usize;
    let mut rows = ((board_h.max(0.1) - overlap) / min_step_h).ceil().max(1.0) as usize;
    // A square board uses a square sheet grid, so the 19 x 19 preset reads as
    // a true 3 x 3 Letter layout rather than 3 x 2.
    if (board_w - board_h).abs() < 0.01 {
        let count = cols.max(rows);
        cols = count;
        rows = count;
    }
    let step_w = ((board_w - overlap) / cols as f64).max(0.5);
    let step_h = ((board_h - overlap) / rows as f64).max(0.5);
    let mut sheets = Vec::with_capacity(cols * rows);
    for row in 0..rows {
        for col in 0..cols {
            let x = col as f64 * step_w;
            let y = row as f64 * step_h;
            let width = (step_w + overlap).min(printable_w).min(board_w - x);
            let height = (step_h + overlap).min(printable_h).min(board_h - y);
            if width <= 0.0 || height <= 0.0 {
                continue;
            }
            let label = format!("{}{}", (b'A' + (col % 26) as u8) as char, row + 1);
            sheets.push(SheetRect {
                x,
                y,
                width,
                height,
                label,
                column: col,
                row,
            });
        }
    }
    sheets
}

/// Detect physical source resolution for the formats GridForge can import.
/// PNG uses `pHYs`; JPEG XL uses EXIF resolution tags when present.
pub fn image_pixels_per_inch(path: &Path) -> Option<f64> {
    let bytes = std::fs::read(path).ok()?;
    image_pixels_per_inch_from_bytes(&bytes)
}

pub fn image_pixels_per_inch_from_bytes(bytes: &[u8]) -> Option<f64> {
    if bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) {
        return png_pixels_per_inch_from_bytes(bytes);
    }
    if crate::decode::is_jxl(bytes) {
        return jxl_pixels_per_inch_from_bytes(bytes);
    }
    None
}

pub fn jxl_pixels_per_inch_from_bytes(bytes: &[u8]) -> Option<f64> {
    let image = JxlImage::builder().read(Cursor::new(bytes)).ok()?;
    jxl_pixels_per_inch_from_image(&image)
}

pub(crate) fn jxl_pixels_per_inch_from_image(image: &JxlImage) -> Option<f64> {
    let exif = image.aux_boxes().first_exif().ok()?;
    match exif {
        AuxBoxData::Data(raw) => {
            let payload = raw.payload();
            let start = raw.tiff_header_offset() as usize;
            parse_exif_resolution(payload.get(start..)?)
        }
        _ => None,
    }
}

/// Parse TIFF/EXIF `XResolution`, `YResolution`, and `ResolutionUnit` from
/// IFD0. Returns pixels per inch.
pub(crate) fn parse_exif_resolution(tiff: &[u8]) -> Option<f64> {
    if tiff.len() < 8 {
        return None;
    }
    let little_endian = match &tiff[0..2] {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    if exif_u16(tiff, 2, little_endian)? != 42 {
        return None;
    }
    let ifd_offset = exif_u32(tiff, 4, little_endian)? as usize;
    let count = exif_u16(tiff, ifd_offset, little_endian)? as usize;
    let mut x_resolution = None;
    let mut y_resolution = None;
    let mut unit = None;
    for index in 0..count {
        let entry = ifd_offset.checked_add(2 + index * 12)?;
        if entry + 12 > tiff.len() {
            break;
        }
        let tag = exif_u16(tiff, entry, little_endian)?;
        match tag {
            0x011A => x_resolution = exif_rational(tiff, entry, little_endian),
            0x011B => y_resolution = exif_rational(tiff, entry, little_endian),
            0x0128 => {
                let kind = exif_u16(tiff, entry + 2, little_endian)?;
                let values = exif_u32(tiff, entry + 4, little_endian)?;
                if kind == 3 && values == 1 {
                    unit = exif_u16(tiff, entry + 8, little_endian);
                }
            }
            _ => {}
        }
    }
    let mut ppi = x_resolution.or(y_resolution)?;
    match unit {
        None | Some(2) => {}
        Some(3) => ppi *= 2.54,
        Some(_) => return None,
    }
    if ppi.is_finite() && (5.0..=4000.0).contains(&ppi) {
        Some(ppi)
    } else {
        None
    }
}

fn exif_rational(tiff: &[u8], entry: usize, little_endian: bool) -> Option<f64> {
    let kind = exif_u16(tiff, entry + 2, little_endian)?;
    let count = exif_u32(tiff, entry + 4, little_endian)?;
    if kind != 5 || count != 1 {
        return None;
    }
    let offset = exif_u32(tiff, entry + 8, little_endian)? as usize;
    let numerator = f64::from(exif_u32(tiff, offset, little_endian)?);
    let denominator = f64::from(exif_u32(tiff, offset + 4, little_endian)?);
    if denominator == 0.0 {
        None
    } else {
        Some(numerator / denominator)
    }
}

fn exif_u16(bytes: &[u8], offset: usize, little_endian: bool) -> Option<u16> {
    let pair: [u8; 2] = bytes.get(offset..offset + 2)?.try_into().ok()?;
    Some(if little_endian {
        u16::from_le_bytes(pair)
    } else {
        u16::from_be_bytes(pair)
    })
}

fn exif_u32(bytes: &[u8], offset: usize, little_endian: bool) -> Option<u32> {
    let quad: [u8; 4] = bytes.get(offset..offset + 4)?.try_into().ok()?;
    Some(if little_endian {
        u32::from_le_bytes(quad)
    } else {
        u32::from_be_bytes(quad)
    })
}

/// Read an embedded PNG `pHYs` chunk and convert pixels-per-metre to PPI.
pub fn png_pixels_per_inch(path: &Path) -> Option<f64> {
    let file = File::open(path).ok()?;
    png_pixels_per_inch_from_reader(BufReader::new(file))
}

pub fn png_pixels_per_inch_from_bytes(bytes: &[u8]) -> Option<f64> {
    png_pixels_per_inch_from_reader(std::io::Cursor::new(bytes))
}

fn png_pixels_per_inch_from_reader(mut reader: impl Read) -> Option<f64> {
    let mut signature = [0u8; 8];
    reader.read_exact(&mut signature).ok()?;
    if signature != [137, 80, 78, 71, 13, 10, 26, 10] {
        return None;
    }
    loop {
        let mut header = [0u8; 8];
        reader.read_exact(&mut header).ok()?;
        let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let kind = &header[4..8];
        if kind == b"pHYs" {
            if length < 9 {
                return None;
            }
            let mut chunk = vec![0u8; length];
            reader.read_exact(&mut chunk).ok()?;
            let xppu = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            let unit = chunk[8];
            if unit == 1 && xppu > 0 {
                return Some(xppu as f64 * 0.0254);
            }
            return None;
        }
        if kind == b"IDAT" || kind == b"IEND" {
            return None;
        }
        // Skip chunk data plus CRC.
        let mut remaining = length + 4;
        let mut scratch = [0u8; 4096];
        while remaining > 0 {
            let take = remaining.min(scratch.len());
            reader.read_exact(&mut scratch[..take]).ok()?;
            remaining -= take;
        }
    }
}

pub fn mm_to_inches(mm: f64) -> f64 {
    mm / MM_PER_INCH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizontal_calibration_is_exact() {
        let ppi = calibration_ppi(100.0, 100.0, 500.0, 100.0, 10.0).unwrap();
        assert!((ppi - 40.0).abs() < 1e-9);
    }

    #[test]
    fn vertical_calibration_is_exact() {
        let ppi = calibration_ppi(50.0, 20.0, 50.0, 320.0, 12.0).unwrap();
        assert!((ppi - 25.0).abs() < 1e-9);
    }

    #[test]
    fn diagonal_calibration_uses_pixel_distance() {
        let ppi = calibration_ppi(0.0, 0.0, 300.0, 400.0, 5.0).unwrap();
        assert!((ppi - 100.0).abs() < 1e-9);
    }

    #[test]
    fn invalid_calibration_inputs_are_rejected() {
        assert_eq!(calibration_ppi(0.0, 0.0, 10.0, 0.0, 0.0), None);
        assert_eq!(calibration_ppi(0.0, 0.0, 0.0, 0.0, 10.0), None);
        assert_eq!(calibration_ppi(f64::NAN, 0.0, 10.0, 0.0, 10.0), None);
    }

    fn tiff_with_resolution(x: u32, y: u32, unit: Option<u16>, big_endian: bool) -> Vec<u8> {
        let mut data = Vec::new();
        let push_u16 = |data: &mut Vec<u8>, value: u16| {
            if big_endian {
                data.extend_from_slice(&value.to_be_bytes());
            } else {
                data.extend_from_slice(&value.to_le_bytes());
            }
        };
        let push_u32 = |data: &mut Vec<u8>, value: u32| {
            if big_endian {
                data.extend_from_slice(&value.to_be_bytes());
            } else {
                data.extend_from_slice(&value.to_le_bytes());
            }
        };
        data.extend_from_slice(if big_endian { b"MM" } else { b"II" });
        push_u16(&mut data, 42);
        push_u32(&mut data, 8);
        let entries = if unit.is_some() { 3u16 } else { 2u16 };
        push_u16(&mut data, entries);
        let rational_offset = 8 + 2 + u32::from(entries) * 12 + 4;
        push_u16(&mut data, 0x011A);
        push_u16(&mut data, 5);
        push_u32(&mut data, 1);
        push_u32(&mut data, rational_offset);
        push_u16(&mut data, 0x011B);
        push_u16(&mut data, 5);
        push_u32(&mut data, 1);
        push_u32(&mut data, rational_offset + 8);
        if let Some(unit) = unit {
            push_u16(&mut data, 0x0128);
            push_u16(&mut data, 3);
            push_u32(&mut data, 1);
            push_u16(&mut data, unit);
            push_u16(&mut data, 0);
        }
        push_u32(&mut data, 0);
        push_u32(&mut data, x);
        push_u32(&mut data, 1);
        push_u32(&mut data, y);
        push_u32(&mut data, 1);
        data
    }

    #[test]
    fn parses_exif_dpi_in_inches_and_centimeters() {
        let inches = tiff_with_resolution(144, 144, Some(2), false);
        assert!((parse_exif_resolution(&inches).unwrap() - 144.0).abs() < 1e-9);
        let cm = tiff_with_resolution(56, 56, Some(3), false);
        assert!((parse_exif_resolution(&cm).unwrap() - 142.24).abs() < 1e-9);
        let big = tiff_with_resolution(300, 300, Some(2), true);
        assert!((parse_exif_resolution(&big).unwrap() - 300.0).abs() < 1e-9);
    }

    #[test]
    fn exif_without_unit_defaults_to_inches_and_unit_one_is_rejected() {
        let default_inch = tiff_with_resolution(200, 200, None, false);
        assert!((parse_exif_resolution(&default_inch).unwrap() - 200.0).abs() < 1e-9);
        let unitless = tiff_with_resolution(200, 200, Some(1), false);
        assert_eq!(parse_exif_resolution(&unitless), None);
    }

    #[test]
    fn malformed_exif_is_rejected() {
        assert_eq!(parse_exif_resolution(b"II"), None);
        assert_eq!(parse_exif_resolution(b"XX*    "), None);
    }

    #[test]
    fn sheets_cover_footprint_board() {
        let sheets = sheet_layout(19.0, 19.0, 8.5, 11.0, 0.25);
        assert_eq!(sheets.len(), 9);
        assert!(sheets
            .iter()
            .all(|sheet| sheet.width > 0.0 && sheet.height > 0.0));
        assert_eq!(sheets.first().unwrap().label, "A1");
    }
}
