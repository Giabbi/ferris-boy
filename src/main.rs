//! Created by Zachary Lebak and Giancarlo Ambrosino
//!
//! Entry point for the Ferris8 CHIP-8 emulator: parses CLI flags, loads optional
//! TOML configuration, initializes the emulator and window, and runs the 60 Hz loop.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use clap::Parser;

use ferris8::Ferris8;
use ferris8::cli::Cli;
use ferris8::config::Config;
use ferris8::emulator::quirks::Quirks;
use ferris8::emulator::savestate::SaveState;
use ferris8::frontend::Frontend;
use ferris8::frontend::screenshot::save_timestamped_screenshot;
use ferris8::frontend::window::MinifbFrontend;
use ferris8::rng::SystemRNG;

const MIN_CYCLES_PER_FRAME: u32 = 1;
const MAX_CYCLES_PER_FRAME: u32 = 100;

fn main() {
    if let Err(err) = run_app() {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn run_app() -> Result<(), String> {
    // 1. Parse CLI arguments
    let cli = Cli::parse();

    // 2. Load config file if provided, otherwise use built-in defaults
    let config = match &cli.config {
        Some(path) => Config::load(path)?,
        None => Config::default(),
    };

    // 3. Apply priority order: CLI flags > Config file > Defaults
    let mut cycles_per_frame = cli
        .speed
        .unwrap_or(config.speed)
        .clamp(MIN_CYCLES_PER_FRAME, MAX_CYCLES_PER_FRAME);
    let scale = cli.scale.unwrap_or(config.scale).max(1);
    let quirk_profile = match cli.quirks {
        Some(profile) => profile,
        None => config.quirk_profile()?,
    };
    let quirks = Quirks::from_profile(quirk_profile);
    let fg_color = config.fg_color_u32()?;
    let bg_color = config.bg_color_u32()?;
    let keymap = config.keymap()?;

    // 4. Read ROM from disk and initialize emulator
    let rom = fs::read(&cli.rom)
        .map_err(|err| format!("Could not read ROM '{}': {err}", cli.rom.display()))?;

    let mut ferris8 = Ferris8::with_parts(quirks, Box::new(SystemRNG));
    ferris8.load_rom(&rom)?;

    // 5. Open desktop window
    let mut frontend = MinifbFrontend::with_config(scale, fg_color, bg_color, keymap)
        .map_err(|err| format!("Could not open emulator window: {err}"))?;

    let savestate_path = default_savestate_path(&cli.rom);
    let mut paused = false;

    // 6. Main 60 Hz interactive loop
    while frontend.is_open() {
        let actions = frontend.poll_controls();

        if actions.toggle_pause {
            paused = !paused;
        }

        if actions.reset {
            ferris8 = Ferris8::with_parts(quirks, Box::new(SystemRNG));
            ferris8.load_rom(&rom)?;
            paused = false;
            println!("Emulator reset.");
        }

        if actions.speed_up {
            cycles_per_frame = (cycles_per_frame + 1).min(MAX_CYCLES_PER_FRAME);
        }

        if actions.speed_down {
            cycles_per_frame = cycles_per_frame.saturating_sub(1).max(MIN_CYCLES_PER_FRAME);
        }

        if actions.save_state {
            let state = SaveState::from_emulator(&ferris8);
            match state.save_to_file(&savestate_path) {
                Ok(()) => println!("Saved state to {}", savestate_path.display()),
                Err(err) => eprintln!("{err}"),
            }
        }

        if actions.load_state {
            match SaveState::load_from_file(&savestate_path)
                .and_then(|state| state.apply_to(&mut ferris8))
            {
                Ok(()) => println!("Loaded state from {}", savestate_path.display()),
                Err(err) => eprintln!("{err}"),
            }
        }

        if !paused {
            ferris8.set_keys(frontend.poll_keys());
            for _ in 0..cycles_per_frame {
                ferris8.step();
            }
            ferris8.tick_timers();
        }

        let beeping = !paused && ferris8.is_sound_active();
        frontend.beep(beeping);
        frontend.set_status_title(cycles_per_frame, paused, beeping);

        let display = ferris8.get_display();
        if actions.screenshot {
            match save_timestamped_screenshot(
                display,
                frontend.fg_color(),
                frontend.bg_color(),
                frontend.scale(),
            ) {
                Ok(path) => println!("Saved screenshot to {}", path.display()),
                Err(err) => eprintln!("{err}"),
            }
        }

        frontend.draw(display);
    }

    Ok(())
}

/// Derives a per-ROM save state filename in the current working directory (e.g. `pong.sav.toml`).
fn default_savestate_path(rom_path: &Path) -> PathBuf {
    let stem = rom_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("ferris8");
    PathBuf::from(format!("{stem}.sav.toml"))
}
