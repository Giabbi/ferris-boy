//! Created by Giancarlo Ambrosino
//!
//! Command-line argument definitions using `clap` derive macros.

use std::path::PathBuf;
use std::str::FromStr;

use clap::Parser;

use crate::emulator::quirks::QuirkProfile;

/// Ferris8: A CHIP-8 emulator written in Rust.
#[derive(Debug, Parser)]
#[command(name = "ferris8", version, about = "A CHIP-8 emulator written in Rust")]
pub struct Cli {
    /// Path to the CHIP-8 ROM file to run.
    pub rom: PathBuf,

    /// Number of CPU cycles executed per 60 Hz frame (overrides config file).
    #[arg(short, long)]
    pub speed: Option<u32>,

    /// Pixel scaling factor for the display window (overrides config file).
    #[arg(long)]
    pub scale: Option<usize>,

    /// CHIP-8 quirk profile to use: vip, chip48, or superchip (overrides config file).
    #[arg(short, long)]
    pub quirks: Option<QuirkProfile>,

    /// Path to a TOML configuration file.
    #[arg(short, long)]
    pub config: Option<PathBuf>,
}

impl FromStr for QuirkProfile {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "vip" | "cosmac" | "cosmac-vip" => Ok(QuirkProfile::Vip),
            "chip48" | "chip-48" => Ok(QuirkProfile::Chip48),
            "superchip" | "super-chip" | "schip" => Ok(QuirkProfile::SuperChip),
            other => Err(format!(
                "unknown quirk profile '{other}' (expected: vip, chip48, or superchip)"
            )),
        }
    }
}
