//! Created by Giancarlo Ambrosino
//!
//! --- ADD A DESCRIPTION OF THE FILE LATER
//!
//!

use minifb::{Key, Window, WindowOptions};

use super::Frontend;
use crate::emulator::{HEIGHT, WIDTH};

/// Default foreground (pixel on) color in 0RGB format (white).
const DEFAULT_FG_COLOR: u32 = 0x00FF_FFFF;

/// Default background (pixel off) color in 0RGB format (black).
const DEFAULT_BG_COLOR: u32 = 0x0000_0000;

/// Maps PC keyboard keys to the 16 CHIP-8 hex keys.
const KEYMAP: [(Key, usize); 16] = [
    (Key::Key1, 0x1),
    (Key::Key2, 0x2),
    (Key::Key3, 0x3),
    (Key::Key4, 0xC),
    (Key::Q, 0x4),
    (Key::W, 0x5),
    (Key::E, 0x6),
    (Key::R, 0xD),
    (Key::A, 0x7),
    (Key::S, 0x8),
    (Key::D, 0x9),
    (Key::F, 0xE),
    (Key::Z, 0xA),
    (Key::X, 0x0),
    (Key::C, 0xB),
    (Key::V, 0xF),
];

/// Desktop window frontend backed by `minifb`.
pub struct MinifbFrontend {
    window: Window,
    buffer: Vec<u32>,
    scale: usize,
    fg_color: u32,
    bg_color: u32,
}

impl MinifbFrontend {
    /// Opens a `(64 * scale)` x `(32 * scale)` window capped at 60 FPS.
    pub fn new(scale: usize) -> Result<Self, minifb::Error> {
        let scale = scale.max(1);
        let width = WIDTH * scale;
        let height = HEIGHT * scale;

        let mut window = Window::new(
            "Ferris8 - CHIP-8 Emulator (ESC to exit)",
            width,
            height,
            WindowOptions::default(),
        )?;

        window.set_target_fps(60);

        Ok(Self {
            window,
            buffer: vec![DEFAULT_BG_COLOR; width * height],
            scale,
            fg_color: DEFAULT_FG_COLOR,
            bg_color: DEFAULT_BG_COLOR,
        })
    }
}

impl Frontend for MinifbFrontend {
    fn is_open(&self) -> bool {
        self.window.is_open() && !self.window.is_key_down(Key::Escape)
    }

    fn draw(&mut self, display: &[bool]) {
        let buf_width = WIDTH * self.scale;
        let buf_height = HEIGHT * self.scale;

        for (idx, &on) in display.iter().take(WIDTH * HEIGHT).enumerate() {
            let x = idx % WIDTH;
            let y = idx / WIDTH;
            let color = if on { self.fg_color } else { self.bg_color };

            for dy in 0..self.scale {
                let row_start = (y * self.scale + dy) * buf_width + x * self.scale;
                self.buffer[row_start..row_start + self.scale].fill(color);
            }
        }

        if let Err(err) = self
            .window
            .update_with_buffer(&self.buffer, buf_width, buf_height)
        {
            eprintln!("Failed to update window buffer: {err}");
        }
    }

    fn poll_keys(&mut self) -> [bool; 16] {
        let mut keys = [false; 16];
        for &(key, chip8_key) in &KEYMAP {
            keys[chip8_key] = self.window.is_key_down(key);
        }
        keys
    }

    fn beep(&mut self, _on: bool) {
        // Audio TODO
    }
}
