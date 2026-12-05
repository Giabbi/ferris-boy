//! Created by Giancarlo Ambrosino
//!
//! Serializable snapshot (`SaveState`) for saving and restoring `Ferris8` machine state.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Ferris8, MEMORY_SIZE, NUM_KEYS, NUM_PIXELS, NUM_REGISTERS};

/// Serializable snapshot of all mutable `Ferris8` state (excluding `rng` and `quirks`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveState {
    pub memory: Vec<u8>,
    pub v: [u8; NUM_REGISTERS],
    pub i: u16,
    pub pc: u16,
    pub stack: Vec<u16>,
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub display: Vec<bool>,
    pub keys: [bool; NUM_KEYS],
    pub waiting_for_display: bool,
}

impl SaveState {
    /// Captures the current machine state from a `Ferris8` instance.
    pub fn from_emulator(emu: &Ferris8) -> Self {
        Self {
            memory: emu.memory.to_vec(),
            v: emu.v,
            i: emu.i,
            pc: emu.pc,
            stack: emu.stack.clone(),
            delay_timer: emu.delay_timer,
            sound_timer: emu.sound_timer,
            display: emu.display.to_vec(),
            keys: emu.keys,
            waiting_for_display: emu.waiting_for_display,
        }
    }

    /// Restores this snapshot into an existing `Ferris8` instance, validating array sizes first.
    pub fn apply_to(&self, emu: &mut Ferris8) -> Result<(), String> {
        if self.memory.len() != MEMORY_SIZE {
            return Err(format!(
                "Invalid save state: expected {MEMORY_SIZE} bytes of memory, found {}",
                self.memory.len()
            ));
        }
        if self.display.len() != NUM_PIXELS {
            return Err(format!(
                "Invalid save state: expected {NUM_PIXELS} display pixels, found {}",
                self.display.len()
            ));
        }

        emu.memory.copy_from_slice(&self.memory);
        emu.v = self.v;
        emu.i = self.i;
        emu.pc = self.pc;
        emu.stack = self.stack.clone();
        emu.delay_timer = self.delay_timer;
        emu.sound_timer = self.sound_timer;
        emu.display.copy_from_slice(&self.display);
        emu.keys = self.keys;
        emu.waiting_for_display = self.waiting_for_display;
        Ok(())
    }

    /// Serializes the save state to a TOML file on disk.
    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        let encoded = toml::to_string(self)
            .map_err(|err| format!("Failed to serialize save state: {err}"))?;
        fs::write(path, encoded)
            .map_err(|err| format!("Failed to write save state '{}': {err}", path.display()))
    }

    /// Reads and deserializes a save state from a TOML file on disk.
    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let contents = fs::read_to_string(path)
            .map_err(|err| format!("Failed to read save state '{}': {err}", path.display()))?;
        toml::from_str(&contents)
            .map_err(|err| format!("Corrupted save state '{}': {err}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_save_and_restore() {
        let mut original = Ferris8::new();
        original.load_rom(&[0x60, 0x2A, 0xA2, 0xF0]).unwrap();
        original.step(); // V0 = 0x2A
        original.step(); // I = 0x2F0

        let snapshot = SaveState::from_emulator(&original);
        let toml_text = toml::to_string(&snapshot).unwrap();
        let decoded: SaveState = toml::from_str(&toml_text).unwrap();

        let mut restored = Ferris8::new();
        decoded.apply_to(&mut restored).unwrap();

        assert_eq!(restored.get_v(0), 0x2A);
        assert_eq!(restored.get_index(), 0x2F0);
        assert_eq!(restored.get_pc(), original.get_pc());
        assert_eq!(restored.get_display(), original.get_display());
    }
}
