//! Created by Giancarlo Ambrosino
//!
//! Configuration loading, defaults, color parsing, and key-binding mapping.

use std::fs;
use std::path::Path;

use minifb::Key;
use serde::{Deserialize, Serialize};

use crate::emulator::quirks::QuirkProfile;

/// User-configurable emulator settings loaded from a TOML file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// CPU cycles executed per 60 Hz frame (e.g., 10 = 600 Hz).
    pub speed: u32,

    /// Window pixel scaling factor (window size is 64*scale by 32*scale).
    pub scale: usize,

    /// Default quirk profile name ("vip", "chip48", or "superchip").
    pub quirks: String,

    /// Foreground ("pixel on") hex color, e.g. "#FFFFFF".
    pub fg_color: String,

    /// Background ("pixel off") hex color, e.g. "#000000".
    pub bg_color: String,

    /// Keyboard keys bound to CHIP-8 hex keys 0x0 through 0xF (in hex order 0..=F).
    pub key_bindings: [String; 16],
}

impl Default for Config {
    fn default() -> Self {
        Self {
            speed: 10,
            scale: 10,
            quirks: "vip".to_string(),
            fg_color: "#FFFFFF".to_string(),
            bg_color: "#000000".to_string(),
            key_bindings: [
                "X".to_string(), // 0x0
                "1".to_string(), // 0x1
                "2".to_string(), // 0x2
                "3".to_string(), // 0x3
                "Q".to_string(), // 0x4
                "W".to_string(), // 0x5
                "E".to_string(), // 0x6
                "A".to_string(), // 0x7
                "S".to_string(), // 0x8
                "D".to_string(), // 0x9
                "Z".to_string(), // 0xA
                "C".to_string(), // 0xB
                "4".to_string(), // 0xC
                "R".to_string(), // 0xD
                "F".to_string(), // 0xE
                "V".to_string(), // 0xF
            ],
        }
    }
}

impl Config {
    /// Loads and validates a `Config` from a TOML file on disk.
    pub fn load(path: &Path) -> Result<Self, String> {
        let contents = fs::read_to_string(path)
            .map_err(|err| format!("Failed to read config file '{}': {err}", path.display()))?;

        let config: Self = toml::from_str(&contents)
            .map_err(|err| format!("Invalid TOML syntax in '{}': {err}", path.display()))?;

        // Validate parsed fields early so errors report cleanly at startup.
        let _ = config.quirk_profile()?;
        let _ = config.fg_color_u32()?;
        let _ = config.bg_color_u32()?;
        let _ = config.keymap()?;

        Ok(config)
    }

    /// Parses the configured quirk profile string into a `QuirkProfile`.
    pub fn quirk_profile(&self) -> Result<QuirkProfile, String> {
        self.quirks.parse()
    }

    /// Parses `fg_color` into a `0x00RRGGBB` integer for `minifb`.
    pub fn fg_color_u32(&self) -> Result<u32, String> {
        parse_hex_color(&self.fg_color)
            .map_err(|err| format!("Invalid fg_color '{}': {err}", self.fg_color))
    }

    /// Parses `bg_color` into a `0x00RRGGBB` integer for `minifb`.
    pub fn bg_color_u32(&self) -> Result<u32, String> {
        parse_hex_color(&self.bg_color)
            .map_err(|err| format!("Invalid bg_color '{}': {err}", self.bg_color))
    }

    /// Converts `key_bindings` into `(minifb::Key, chip8_hex_index)` pairs.
    pub fn keymap(&self) -> Result<[(Key, usize); 16], String> {
        let mut map = [(Key::Unknown, 0usize); 16];
        for (chip8_idx, name) in self.key_bindings.iter().enumerate() {
            let key = parse_key(name).ok_or_else(|| {
                format!("Unknown key binding '{name}' for CHIP-8 key 0x{chip8_idx:X}")
            })?;
            map[chip8_idx] = (key, chip8_idx);
        }
        Ok(map)
    }
}

/// Parses a 6-digit RGB hex string like `"#00FF88"`, `"00FF88"`, or `"0x00FF88"`.
pub fn parse_hex_color(raw: &str) -> Result<u32, String> {
    let trimmed = raw.trim();
    let hex = trimmed
        .strip_prefix('#')
        .or_else(|| trimmed.strip_prefix("0x"))
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);

    if hex.len() != 6 {
        return Err("expected 6 hex digits (e.g. #FFFFFF)".to_string());
    }

    u32::from_str_radix(hex, 16).map_err(|_| "contains non-hex characters".to_string())
}

/// Parses a human-readable key name into a `minifb::Key`.
pub fn parse_key(name: &str) -> Option<Key> {
    match name.trim().to_ascii_uppercase().as_str() {
        "0" => Some(Key::Key0),
        "1" => Some(Key::Key1),
        "2" => Some(Key::Key2),
        "3" => Some(Key::Key3),
        "4" => Some(Key::Key4),
        "5" => Some(Key::Key5),
        "6" => Some(Key::Key6),
        "7" => Some(Key::Key7),
        "8" => Some(Key::Key8),
        "9" => Some(Key::Key9),
        "A" => Some(Key::A),
        "B" => Some(Key::B),
        "C" => Some(Key::C),
        "D" => Some(Key::D),
        "E" => Some(Key::E),
        "F" => Some(Key::F),
        "G" => Some(Key::G),
        "H" => Some(Key::H),
        "I" => Some(Key::I),
        "J" => Some(Key::J),
        "K" => Some(Key::K),
        "L" => Some(Key::L),
        "M" => Some(Key::M),
        "N" => Some(Key::N),
        "O" => Some(Key::O),
        "P" => Some(Key::P),
        "Q" => Some(Key::Q),
        "R" => Some(Key::R),
        "S" => Some(Key::S),
        "T" => Some(Key::T),
        "U" => Some(Key::U),
        "V" => Some(Key::V),
        "W" => Some(Key::W),
        "X" => Some(Key::X),
        "Y" => Some(Key::Y),
        "Z" => Some(Key::Z),
        "UP" => Some(Key::Up),
        "DOWN" => Some(Key::Down),
        "LEFT" => Some(Key::Left),
        "RIGHT" => Some(Key::Right),
        "ENTER" => Some(Key::Enter),
        "TAB" => Some(Key::Tab),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_validates() {
        let cfg = Config::default();
        assert_eq!(cfg.fg_color_u32().unwrap(), 0x00FF_FFFF);
        assert_eq!(cfg.bg_color_u32().unwrap(), 0x0000_0000);
        assert!(cfg.quirk_profile().is_ok());
        assert!(cfg.keymap().is_ok());
    }

    #[test]
    fn partial_toml_uses_defaults() {
        let toml_str = r##"
            speed = 15
            fg_color = "#33FF33"
        "##;
        let cfg: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(cfg.speed, 15);
        assert_eq!(cfg.scale, 10); // default preserved
        assert_eq!(cfg.fg_color_u32().unwrap(), 0x0033_FF33);
    }
}
