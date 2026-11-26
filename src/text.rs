//! Headless text rendering for 300 DPI exports. Uses the same embedded fonts
//! that ship with egui, so no system font or external tool is required.

use std::sync::OnceLock;

use ab_glyph::{Font, FontArc, Glyph, PxScale, ScaleFont};
use egui::Color32;
use image::RgbImage;

fn sans_font() -> Option<&'static FontArc> {
    static FONT: OnceLock<Option<FontArc>> = OnceLock::new();
    FONT.get_or_init(|| FontArc::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT).ok())
        .as_ref()
}

fn mono_font() -> Option<&'static FontArc> {
    static FONT: OnceLock<Option<FontArc>> = OnceLock::new();
    FONT.get_or_init(|| FontArc::try_from_slice(epaint_default_fonts::HACK_REGULAR).ok())
        .as_ref()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontFace {
    Sans,
    Mono,
}

pub fn text_width(text: &str, size: f32, face: FontFace) -> f32 {
    let Some(font) = (match face {
        FontFace::Sans => sans_font(),
        FontFace::Mono => mono_font(),
    }) else {
        return text.chars().count() as f32 * size * 0.55;
    };
    let scaled = font.as_scaled(size);
    text.chars()
        .map(|character| {
            if character == '\t' {
                scaled.h_advance(font.glyph_id(' ')) * 4.0
            } else {
                scaled.h_advance(font.glyph_id(character))
            }
        })
        .sum()
}

/// Draw wrapped text with its top-left at `(x, y)` and return the height used.
#[allow(clippy::too_many_arguments)]
pub fn draw_text(
    image: &mut RgbImage,
    x: f32,
    y: f32,
    text: &str,
    size: f32,
    color: Color32,
    max_width: Option<f32>,
    face: FontFace,
) -> f32 {
    if size <= 0.0 || text.is_empty() {
        return 0.0;
    }
    let line_height = size * 1.28;
    let lines = wrap_lines(text, size, max_width, face);
    let mut baseline = y + size * 0.92;
    for line in &lines {
        draw_line(image, x, baseline, line, size, color, face);
        baseline += line_height;
    }
    lines.len() as f32 * line_height
}

/// Draw a single line of text with an explicit baseline.
pub fn draw_line(
    image: &mut RgbImage,
    x: f32,
    baseline: f32,
    text: &str,
    size: f32,
    color: Color32,
    face: FontFace,
) {
    let Some(font) = (match face {
        FontFace::Sans => sans_font(),
        FontFace::Mono => mono_font(),
    }) else {
        return;
    };
    let scaled = font.as_scaled(size);
    let mut caret = x;
    for character in text.chars() {
        if character == '\n' || character == '\r' {
            continue;
        }
        let id = font.glyph_id(character);
        if character == ' ' || character == '\t' {
            let advance = if character == '\t' {
                scaled.h_advance(font.glyph_id(' ')) * 4.0
            } else {
                scaled.h_advance(id)
            };
            caret += advance;
            continue;
        }
        let glyph = Glyph {
            id,
            scale: PxScale::from(size),
            position: ab_glyph::point(caret, baseline),
        };
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            let origin_x = bounds.min.x as i32;
            let origin_y = bounds.min.y as i32;
            let alpha = color.a() as f32 / 255.0;
            if alpha > 0.0 {
                outlined.draw(|gx, gy, coverage| {
                    let px = origin_x + gx as i32;
                    let py = origin_y + gy as i32;
                    if px >= 0
                        && py >= 0
                        && (px as u32) < image.width()
                        && (py as u32) < image.height()
                    {
                        let source_alpha = (coverage * alpha * 255.0).round() as u8;
                        blend_pixel(image, px as u32, py as u32, color, source_alpha);
                    }
                });
            }
        }
        caret += scaled.h_advance(id);
    }
}

pub fn draw_centered_line(
    image: &mut RgbImage,
    center_x: f32,
    baseline: f32,
    text: &str,
    size: f32,
    color: Color32,
    face: FontFace,
) {
    let width = text_width(text, size, face);
    draw_line(
        image,
        center_x - width / 2.0,
        baseline,
        text,
        size,
        color,
        face,
    );
}

pub fn wrap_lines(text: &str, size: f32, max_width: Option<f32>, face: FontFace) -> Vec<String> {
    let Some(max_width) = max_width else {
        return text
            .lines()
            .map(|line| line.trim_end().to_owned())
            .collect();
    };
    if max_width <= 1.0 {
        return Vec::new();
    }
    let mut result = Vec::new();
    for paragraph in text.lines() {
        if paragraph.trim().is_empty() {
            result.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if text_width(&candidate, size, face) <= max_width || line.is_empty() {
                line = candidate;
            } else {
                result.push(line);
                line = word.to_owned();
            }
        }
        if !line.is_empty() {
            result.push(line);
        }
    }
    result
}

pub fn truncate_to_width(text: &str, size: f32, max_width: f32, face: FontFace) -> String {
    if text_width(text, size, face) <= max_width {
        return text.to_owned();
    }
    let ellipsis = "...";
    let mut result = String::new();
    for character in text.chars() {
        let candidate = format!("{result}{character}");
        if text_width(&candidate, size, face) + text_width(ellipsis, size, face) > max_width {
            break;
        }
        result.push(character);
    }
    result.push_str(ellipsis);
    result
}

fn blend_pixel(image: &mut RgbImage, x: u32, y: u32, color: Color32, alpha: u8) {
    if alpha == 0 {
        return;
    }
    let pixel = image.get_pixel_mut(x, y);
    let a = alpha as f32 / 255.0;
    pixel.0[0] = (pixel.0[0] as f32 * (1.0 - a) + color.r() as f32 * a).round() as u8;
    pixel.0[1] = (pixel.0[1] as f32 * (1.0 - a) + color.g() as f32 * a).round() as u8;
    pixel.0[2] = (pixel.0[2] as f32 * (1.0 - a) + color.b() as f32 * a).round() as u8;
}
