//! CPU raster helpers for the physical export: tone mapping, Lanczos3
//! downscaling, Catmull-Rom rotated compositing, and anti-aliased shapes.

use image::imageops::FilterType;
use image::{Rgb, RgbImage, Rgba, RgbaImage};

pub fn tone_lut(brightness: i32, contrast: i32) -> [u8; 256] {
    let brightness = brightness.clamp(-100, 100) as f32 * 1.8;
    let contrast = contrast.clamp(-100, 100) as f32;
    let factor = if contrast >= 0.0 {
        1.0 + contrast / 100.0 * 2.0
    } else {
        1.0 + contrast / 100.0 * 0.9
    };
    let mut lut = [0u8; 256];
    for (index, value) in lut.iter_mut().enumerate() {
        let toned = (index as f32 - 128.0) * factor + 128.0 + brightness;
        *value = toned.clamp(0.0, 255.0) as u8;
    }
    lut
}

pub fn apply_tone(image: &RgbaImage, brightness: i32, contrast: i32) -> RgbaImage {
    let mut output = image.clone();
    apply_tone_in_place(&mut output, brightness, contrast);
    output
}

pub fn apply_tone_in_place(image: &mut RgbaImage, brightness: i32, contrast: i32) {
    let lut = tone_lut(brightness, contrast);
    for pixel in image.pixels_mut() {
        pixel.0[0] = lut[pixel.0[0] as usize];
        pixel.0[1] = lut[pixel.0[1] as usize];
        pixel.0[2] = lut[pixel.0[2] as usize];
    }
}

pub fn resize_lanczos(image: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    image::imageops::resize(image, width.max(1), height.max(1), FilterType::Lanczos3)
}

/// Composite a scaled, rotated, optionally flipped RGBA image into an opaque
/// RGB export buffer. Uses premultiplied Catmull-Rom sampling to avoid dark
/// fringes around transparent PNG assets.
#[allow(clippy::too_many_arguments)]
pub fn composite_transformed(
    destination: &mut RgbImage,
    source: &RgbaImage,
    center_x: f64,
    center_y: f64,
    width: f64,
    height: f64,
    rotation_deg: f32,
    flip_h: bool,
    flip_v: bool,
    opacity: f32,
) {
    let target_w = width.max(0.01).round().max(1.0) as u32;
    let target_h = height.max(0.01).round().max(1.0) as u32;
    let opacity = opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 || source.width() == 0 || source.height() == 0 {
        return;
    }

    let prepared = if target_w as f32 * 1.1 < source.width() as f32
        || target_h as f32 * 1.1 < source.height() as f32
    {
        resize_lanczos(source, target_w, target_h)
    } else {
        source.clone()
    };
    let sw = prepared.width() as i32;
    let sh = prepared.height() as i32;
    if sw == 0 || sh == 0 {
        return;
    }

    let radians = rotation_deg as f64 * std::f64::consts::PI / 180.0;
    let (sin, cos) = radians.sin_cos();
    let half_w = width / 2.0;
    let half_h = height / 2.0;
    let bound_x = (cos.abs() * half_w + sin.abs() * half_h).ceil() as i64 + 2;
    let bound_y = (sin.abs() * half_w + cos.abs() * half_h).ceil() as i64 + 2;
    let cx = center_x.round() as i64;
    let cy = center_y.round() as i64;
    let min_x = (cx - bound_x).max(0);
    let max_x = (cx + bound_x).min(destination.width() as i64);
    let min_y = (cy - bound_y).max(0);
    let max_y = (cy + bound_y).min(destination.height() as i64);

    for py in min_y..max_y {
        for px in min_x..max_x {
            let dx = px as f64 + 0.5 - cx as f64;
            let dy = py as f64 + 0.5 - cy as f64;
            let lx = dx * cos + dy * sin;
            let ly = -dx * sin + dy * cos;
            if lx < -half_w || lx > half_w || ly < -half_h || ly > half_h {
                continue;
            }
            let mut u = (lx + half_w) / width * sw as f64 - 0.5;
            let mut v = (ly + half_h) / height * sh as f64 - 0.5;
            if flip_h {
                u = sw as f64 - 1.0 - u;
            }
            if flip_v {
                v = sh as f64 - 1.0 - v;
            }
            let [r, g, b, a] = catmull_rom_sample(&prepared, u, v);
            let source_alpha = a as f32 / 255.0;
            let alpha = source_alpha * opacity;
            if alpha <= 0.001 {
                continue;
            }
            let destination_pixel = destination.get_pixel_mut(px as u32, py as u32);
            destination_pixel.0[0] = blend_channel(
                destination_pixel.0[0],
                (r as f32 / source_alpha.max(0.001)) as u8,
                alpha,
            );
            destination_pixel.0[1] = blend_channel(
                destination_pixel.0[1],
                (g as f32 / source_alpha.max(0.001)) as u8,
                alpha,
            );
            destination_pixel.0[2] = blend_channel(
                destination_pixel.0[2],
                (b as f32 / source_alpha.max(0.001)) as u8,
                alpha,
            );
        }
    }
}

pub fn catmull_rom_sample(image: &RgbaImage, x: f64, y: f64) -> [u8; 4] {
    let x0 = x.floor() as i64;
    let y0 = y.floor() as i64;
    let tx = (x - x0 as f64) as f32;
    let ty = (y - y0 as f64) as f32;
    let mut accum = [0.0f32; 4];
    for (row, weight_y) in catmull_weights(ty).iter().enumerate() {
        for (column, weight_x) in catmull_weights(tx).iter().enumerate() {
            let sx = (x0 + column as i64 - 1).clamp(0, image.width() as i64 - 1) as u32;
            let sy = (y0 + row as i64 - 1).clamp(0, image.height() as i64 - 1) as u32;
            let pixel = image.get_pixel(sx, sy).0;
            let alpha = pixel[3] as f32 / 255.0;
            let weight = weight_x * weight_y;
            accum[0] += pixel[0] as f32 * alpha * weight;
            accum[1] += pixel[1] as f32 * alpha * weight;
            accum[2] += pixel[2] as f32 * alpha * weight;
            accum[3] += alpha * weight;
        }
    }
    [
        accum[0].clamp(0.0, 255.0) as u8,
        accum[1].clamp(0.0, 255.0) as u8,
        accum[2].clamp(0.0, 255.0) as u8,
        (accum[3].clamp(0.0, 1.0) * 255.0) as u8,
    ]
}

fn catmull_weights(t: f32) -> [f32; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    [
        0.5 * (-t3 + 2.0 * t2 - t),
        0.5 * (3.0 * t3 - 5.0 * t2 + 2.0),
        0.5 * (-3.0 * t3 + 4.0 * t2 + t),
        0.5 * (t3 - t2),
    ]
}

fn blend_channel(destination: u8, source: u8, alpha: f32) -> u8 {
    ((destination as f32 * (1.0 - alpha) + source as f32 * alpha).round()).clamp(0.0, 255.0) as u8
}

pub fn blend_rgba_pixel(image: &mut RgbImage, x: i64, y: i64, color: [u8; 4], opacity: f32) {
    if x < 0 || y < 0 || x >= image.width() as i64 || y >= image.height() as i64 {
        return;
    }
    let alpha = color[3] as f32 / 255.0 * opacity.clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return;
    }
    let pixel = image.get_pixel_mut(x as u32, y as u32);
    pixel.0[0] = blend_channel(pixel.0[0], color[0], alpha);
    pixel.0[1] = blend_channel(pixel.0[1], color[1], alpha);
    pixel.0[2] = blend_channel(pixel.0[2], color[2], alpha);
}

pub fn fill_rect(
    image: &mut RgbImage,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    color: [u8; 4],
    opacity: f32,
) {
    let min_x = x.floor().max(0.0) as i64;
    let min_y = y.floor().max(0.0) as i64;
    let max_x = (x + width).ceil().min(image.width() as f64) as i64;
    let max_y = (y + height).ceil().min(image.height() as f64) as i64;
    for py in min_y..max_y {
        for px in min_x..max_x {
            blend_rgba_pixel(image, px, py, color, opacity);
        }
    }
}

pub fn fill_circle(
    image: &mut RgbImage,
    center_x: f64,
    center_y: f64,
    radius: f64,
    color: [u8; 4],
    opacity: f32,
) {
    let min_x = (center_x - radius - 1.0).floor().max(0.0) as i64;
    let max_x = (center_x + radius + 1.0).ceil().min(image.width() as f64) as i64;
    let min_y = (center_y - radius - 1.0).floor().max(0.0) as i64;
    let max_y = (center_y + radius + 1.0).ceil().min(image.height() as f64) as i64;
    for py in min_y..max_y {
        for px in min_x..max_x {
            let distance = ((px as f64 + 0.5 - center_x).powi(2)
                + (py as f64 + 0.5 - center_y).powi(2))
            .sqrt();
            let coverage = (radius + 0.7 - distance).clamp(0.0, 1.0);
            if coverage > 0.0 {
                blend_rgba_pixel(image, px, py, color, opacity * coverage as f32);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn stroke_circle(
    image: &mut RgbImage,
    center_x: f64,
    center_y: f64,
    radius: f64,
    thickness: f64,
    color: [u8; 4],
    opacity: f32,
) {
    let outer = radius + thickness / 2.0 + 1.0;
    let min_x = (center_x - outer).floor().max(0.0) as i64;
    let max_x = (center_x + outer).ceil().min(image.width() as f64) as i64;
    let min_y = (center_y - outer).floor().max(0.0) as i64;
    let max_y = (center_y + outer).ceil().min(image.height() as f64) as i64;
    let inner = radius - thickness / 2.0;
    for py in min_y..max_y {
        for px in min_x..max_x {
            let distance = ((px as f64 + 0.5 - center_x).powi(2)
                + (py as f64 + 0.5 - center_y).powi(2))
            .sqrt();
            let coverage = (outer - distance)
                .min(distance - inner + 1.0)
                .clamp(0.0, 1.0);
            if coverage > 0.0 {
                blend_rgba_pixel(image, px, py, color, opacity * coverage as f32);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_line(
    image: &mut RgbImage,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    thickness: f64,
    color: [u8; 4],
    opacity: f32,
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let length = (dx * dx + dy * dy).sqrt();
    if length <= f64::EPSILON {
        return;
    }
    let steps = length.ceil() as i64;
    let half = (thickness / 2.0).max(0.5);
    for step in 0..=steps {
        let t = step as f64 / steps as f64;
        let x = x0 + dx * t;
        let y = y0 + dy * t;
        let min_x = (x - half - 1.0).floor() as i64;
        let max_x = (x + half + 1.0).ceil() as i64;
        let min_y = (y - half - 1.0).floor() as i64;
        let max_y = (y + half + 1.0).ceil() as i64;
        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let distance =
                    ((px as f64 + 0.5 - x).powi(2) + (py as f64 + 0.5 - y).powi(2)).sqrt();
                let coverage = (half + 0.7 - distance).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    blend_rgba_pixel(image, px, py, color, opacity * coverage as f32);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn grid_line_vertical(
    image: &mut RgbImage,
    x: f64,
    y0: f64,
    y1: f64,
    thickness: f64,
    color: [u8; 4],
    opacity: f32,
) {
    let half = thickness / 2.0;
    let min_x = (x - half - 1.0).floor().max(0.0) as i64;
    let max_x = (x + half + 1.0).ceil().min(image.width() as f64) as i64;
    let min_y = y0.floor().max(0.0) as i64;
    let max_y = y1.ceil().min(image.height() as f64) as i64;
    for py in min_y..max_y {
        for px in min_x..max_x {
            let distance = (px as f64 + 0.5 - x).abs();
            let coverage = (half + 0.65 - distance).clamp(0.0, 1.0);
            if coverage > 0.0 {
                blend_rgba_pixel(image, px, py, color, opacity * coverage as f32);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn grid_line_horizontal(
    image: &mut RgbImage,
    y: f64,
    x0: f64,
    x1: f64,
    thickness: f64,
    color: [u8; 4],
    opacity: f32,
) {
    let half = thickness / 2.0;
    let min_y = (y - half - 1.0).floor().max(0.0) as i64;
    let max_y = (y + half + 1.0).ceil().min(image.height() as f64) as i64;
    let min_x = x0.floor().max(0.0) as i64;
    let max_x = x1.ceil().min(image.width() as f64) as i64;
    for py in min_y..max_y {
        for px in min_x..max_x {
            let distance = (py as f64 + 0.5 - y).abs();
            let coverage = (half + 0.65 - distance).clamp(0.0, 1.0);
            if coverage > 0.0 {
                blend_rgba_pixel(image, px, py, color, opacity * coverage as f32);
            }
        }
    }
}

pub fn to_rgba(image: &image::DynamicImage) -> RgbaImage {
    image.to_rgba8()
}

pub fn matte(width: u32, height: u32, color: [u8; 3]) -> RgbImage {
    RgbImage::from_pixel(width, height, Rgb(color))
}

pub fn rgba_pixel(image: &RgbaImage, x: u32, y: u32) -> Rgba<u8> {
    *image.get_pixel(x.min(image.width() - 1), y.min(image.height() - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tone_lut_changes_values() {
        let neutral = tone_lut(0, 0);
        assert_eq!(neutral[64], 64);
        let brighter = tone_lut(20, 0);
        assert!(brighter[64] > neutral[64]);
        let darker = tone_lut(-20, 0);
        assert!(darker[64] < neutral[64]);
    }

    #[test]
    fn rotated_composite_marks_center() {
        let mut destination = matte(100, 100, [0, 0, 0]);
        let source = RgbaImage::from_pixel(10, 10, Rgba([255, 50, 20, 255]));
        composite_transformed(
            &mut destination,
            &source,
            50.0,
            50.0,
            20.0,
            20.0,
            0.0,
            false,
            false,
            1.0,
        );
        let center = destination.get_pixel(50, 50);
        assert!(center.0[0] > 200);
    }
}
