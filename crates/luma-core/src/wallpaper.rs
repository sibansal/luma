//! Draws the built-in wallpapers, so no artwork has to be shipped.

use crate::theme::{Pattern, Rgb, Theme, WallpaperStyle};

/// The theme's wallpaper, or a plain one made from its colors.
pub fn style_of(theme: &Theme) -> WallpaperStyle {
    theme.wallpaper.clone().unwrap_or_else(|| WallpaperStyle {
        pattern: Pattern::Bloom,
        from: theme.colors.background,
        to: theme.colors.taskbar,
        shapes: vec![theme.colors.accent],
    })
}

type Color = [f32; 3];

fn color(rgb: Rgb) -> Color {
    [f32::from(rgb.0), f32::from(rgb.1), f32::from(rgb.2)]
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns `width * height` opaque RGBA pixels.
pub fn render(style: &WallpaperStyle, width: usize, height: usize) -> Vec<u8> {
    let (from, to) = (color(style.from), color(style.to));
    let aspect = width as f32 / height.max(1) as f32;
    let count = style.shapes.len().max(1) as f32;
    let mut pixels = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        let v = y as f32 / height as f32;
        for x in 0..width {
            let u = x as f32 / width as f32;
            let mut pixel = mix(from, to, (u * 0.35 + v * 0.65).powf(1.1));
            for (i, shape) in style.shapes.iter().enumerate() {
                let i = i as f32;
                let strength = match style.pattern {
                    // Petals: soft ellipses fanned around the center.
                    Pattern::Bloom => {
                        let angle = i / count * std::f32::consts::PI + 0.5;
                        let (sin, cos) = angle.sin_cos();
                        let dx = (u - 0.5) * aspect - cos * 0.16;
                        let dy = (v - 0.55) - sin * 0.08 + 0.04;
                        let along = dx * cos + dy * sin;
                        let across = -dx * sin + dy * cos;
                        let d = ((along / 0.55).powi(2) + (across / 0.22).powi(2)).sqrt();
                        (1.0 - smooth(0.25, 1.0, d)) * 0.8
                    }
                    // Layered bands rolling across the lower half.
                    Pattern::Waves => {
                        let base = 0.52 + i * 0.14;
                        let crest = base + 0.07 * (u * (4.0 + i) + i * 2.1).sin();
                        let edge = smooth(crest - 0.004, crest + 0.004, v);
                        edge * (0.55 - (v - crest).max(0.0) * 0.9).max(0.12)
                    }
                };
                pixel = mix(pixel, color(*shape), strength);
            }
            // A little noise hides color banding in the gradients.
            let noise = ((x.wrapping_mul(7919) ^ y.wrapping_mul(6007)) % 5) as f32 - 2.0;
            pixels.extend(pixel.map(|c| (c + noise * 0.6).clamp(0.0, 255.0) as u8));
            pixels.push(255);
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_wallpaper_is_opaque_and_varied() {
        for theme in crate::theme::load_all(None).0 {
            let pixels = render(&style_of(&theme), 64, 40);
            assert_eq!(pixels.len(), 64 * 40 * 4);
            assert!(pixels.chunks(4).all(|p| p[3] == 255));
            assert_ne!(pixels[..3], pixels[pixels.len() - 4..][..3]);
        }
    }
}
