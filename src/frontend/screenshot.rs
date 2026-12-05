//! Created by Giancarlo Ambrosino
//!
//! Exports the CHIP-8 framebuffer as a scaled PNG image using the `image` crate.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use image::{Rgb, RgbImage};

use crate::emulator::{HEIGHT, WIDTH};

/// Converts a `0x00RRGGBB` color into an `image::Rgb<u8>` pixel.
fn color_to_rgb(color: u32) -> Rgb<u8> {
    Rgb([
        ((color >> 16) & 0xFF) as u8,
        ((color >> 8) & 0xFF) as u8,
        (color & 0xFF) as u8,
    ])
}

/// Saves `display` (64x32 booleans) as a PNG at `path`, respecting colors and `scale`.
pub fn save_screenshot(
    display: &[bool],
    fg_color: u32,
    bg_color: u32,
    scale: usize,
    path: &Path,
) -> Result<(), String> {
    let scale = scale.max(1);
    let img_width = (WIDTH * scale) as u32;
    let img_height = (HEIGHT * scale) as u32;

    let fg = color_to_rgb(fg_color);
    let bg = color_to_rgb(bg_color);

    let mut img = RgbImage::new(img_width, img_height);

    for (idx, &on) in display.iter().take(WIDTH * HEIGHT).enumerate() {
        let base_x = (idx % WIDTH) * scale;
        let base_y = (idx / WIDTH) * scale;
        let pixel = if on { fg } else { bg };

        for dy in 0..scale {
            for dx in 0..scale {
                img.put_pixel((base_x + dx) as u32, (base_y + dy) as u32, pixel);
            }
        }
    }

    img.save(path)
        .map_err(|err| format!("Failed to save screenshot to '{}': {err}", path.display()))
}

/// Generates a timestamped filename like `screenshot_1733350000123.png` and saves the PNG.
pub fn save_timestamped_screenshot(
    display: &[bool],
    fg_color: u32,
    bg_color: u32,
    scale: usize,
) -> Result<PathBuf, String> {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();

    let path = PathBuf::from(format!("screenshot_{millis}.png"));
    save_screenshot(display, fg_color, bg_color, scale, &path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_valid_png_with_configured_colors() {
        let mut display = [false; WIDTH * HEIGHT];
        display[0] = true; // top-left pixel on

        let path = std::env::temp_dir().join("ferris8_test_screenshot.png");
        save_screenshot(&display, 0x0011_2233, 0x0044_5566, 2, &path).unwrap();

        let loaded = image::open(&path).unwrap().to_rgb8();
        assert_eq!(
            loaded.dimensions(),
            ((WIDTH * 2) as u32, (HEIGHT * 2) as u32)
        );
        assert_eq!(*loaded.get_pixel(0, 0), Rgb([0x11, 0x22, 0x33]));
        assert_eq!(*loaded.get_pixel(2, 0), Rgb([0x44, 0x55, 0x66]));

        let _ = std::fs::remove_file(&path);
    }
}
