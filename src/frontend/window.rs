//! Created by Giancarlo Ambrosino
//!
//! Desktop window frontend backed by `minifb`, with configurable colors,
//! key bindings, hotkeys, and WSL-safe beep feedback.

use std::io::{self, Write};

use minifb::{Key, KeyRepeat, Window, WindowOptions};

use super::Frontend;
use crate::emulator::{HEIGHT, WIDTH};

/// Default foreground (pixel on) color in 0RGB format (white).
const DEFAULT_FG_COLOR: u32 = 0x00FF_FFFF;

/// Default background (pixel off) color in 0RGB format (black).
const DEFAULT_BG_COLOR: u32 = 0x0000_0000;

/// Default mapping from PC keyboard keys to the 16 CHIP-8 hex keys.
const DEFAULT_KEYMAP: [(Key, usize); 16] = [
    (Key::X, 0x0),
    (Key::Key1, 0x1),
    (Key::Key2, 0x2),
    (Key::Key3, 0x3),
    (Key::Q, 0x4),
    (Key::W, 0x5),
    (Key::E, 0x6),
    (Key::A, 0x7),
    (Key::S, 0x8),
    (Key::D, 0x9),
    (Key::Z, 0xA),
    (Key::C, 0xB),
    (Key::Key4, 0xC),
    (Key::R, 0xD),
    (Key::F, 0xE),
    (Key::V, 0xF),
];

/// Edge-triggered control hotkeys detected during a frame.
#[derive(Debug, Default, Clone, Copy)]
pub struct ControlActions {
    pub toggle_pause: bool,
    pub reset: bool,
    pub speed_up: bool,
    pub speed_down: bool,
    pub screenshot: bool,
    pub save_state: bool,
    pub load_state: bool,
}

/// Desktop window frontend backed by `minifb`.
pub struct MinifbFrontend {
    window: Window,
    buffer: Vec<u32>,
    scale: usize,
    fg_color: u32,
    bg_color: u32,
    keymap: [(Key, usize); 16],
    was_beeping: bool,
}

impl MinifbFrontend {
    /// Opens a `(64 * scale)` x `(32 * scale)` window with default colors and keys.
    pub fn new(scale: usize) -> Result<Self, minifb::Error> {
        Self::with_config(scale, DEFAULT_FG_COLOR, DEFAULT_BG_COLOR, DEFAULT_KEYMAP)
    }

    /// Opens a scaled window with custom colors and key bindings, capped at 60 FPS.
    pub fn with_config(
        scale: usize,
        fg_color: u32,
        bg_color: u32,
        keymap: [(Key, usize); 16],
    ) -> Result<Self, minifb::Error> {
        let scale = scale.max(1);
        let width = WIDTH * scale;
        let height = HEIGHT * scale;

        let mut window = Window::new(
            "Ferris8 - CHIP-8 Emulator",
            width,
            height,
            WindowOptions::default(),
        )?;

        window.set_target_fps(60);

        Ok(Self {
            window,
            buffer: vec![bg_color; width * height],
            scale,
            fg_color,
            bg_color,
            keymap,
            was_beeping: false,
        })
    }

    /// Reads one-shot control hotkeys (pause, reset, speed, screenshot, save/load).
    pub fn poll_controls(&self) -> ControlActions {
        ControlActions {
            toggle_pause: self.window.is_key_pressed(Key::Space, KeyRepeat::No),
            reset: self.window.is_key_pressed(Key::Backspace, KeyRepeat::No),
            speed_up: self.window.is_key_pressed(Key::Equal, KeyRepeat::Yes),
            speed_down: self.window.is_key_pressed(Key::Minus, KeyRepeat::Yes),
            screenshot: self.window.is_key_pressed(Key::F12, KeyRepeat::No),
            save_state: self.window.is_key_pressed(Key::F5, KeyRepeat::No),
            load_state: self.window.is_key_pressed(Key::F9, KeyRepeat::No),
        }
    }

    /// Updates the window title with current emulation status.
    pub fn set_status_title(&mut self, cycles_per_frame: u32, paused: bool, beeping: bool) {
        let pause_tag = if paused { " | PAUSED" } else { "" };
        let beep_tag = if beeping { " | BEEP" } else { "" };
        let title = format!("Ferris8 | {cycles_per_frame} cpf{pause_tag}{beep_tag}");
        self.window.set_title(&title);
    }

    /// Configured foreground color (`0x00RRGGBB`).
    pub fn fg_color(&self) -> u32 {
        self.fg_color
    }

    /// Configured background color (`0x00RRGGBB`).
    pub fn bg_color(&self) -> u32 {
        self.bg_color
    }

    /// Configured display scale factor.
    pub fn scale(&self) -> usize {
        self.scale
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
        for &(key, chip8_key) in &self.keymap {
            keys[chip8_key] = self.window.is_key_down(key);
        }
        keys
    }

    fn beep(&mut self, on: bool) {
        // WSL-safe audio fallback: trigger terminal bell once on rising edge.
        if on && !self.was_beeping {
            print!("\x07");
            let _ = io::stdout().flush();
        }
        self.was_beeping = on;
    }
}
