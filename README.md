# Ferris-boy: a CHIP-8 Emulator Built in Rust

A CHIP-8 emulator (`ferris8`) written in Rust featuring configurable quirk profiles (COSMAC VIP, CHIP-48, SUPER-CHIP), TOML configuration, PNG screenshots, save states, and a headless frontend for automated testing.

## Building

### Prerequisites
- Rust toolchain (`rustup` / `cargo`)
- **Linux / WSL:** `minifb` requires X11/Wayland development headers. Install them before building:
  ```bash
  sudo apt update
  sudo apt install -y libx11-dev libxkbcommon-dev libwayland-dev
  ```

### Compile
```bash
cargo build --release
```

## Running ROMs

Because this workspace contains multiple binaries, pass `--bin ferris8 --` so Cargo forwards all flags and paths directly to the emulator.

Because of compatibility issues with WSL and Wayland Display, preppend
  "env -u WAYLAND_DISPLAY"
to every run command.
Ex: ' env -u WAYLAND_DISPLAY cargo run --bin ferris8 -- "roms/games/Pong (1 player).ch8" '

### Games (`roms/games/`)

**Pong (1 player)** — *Controls: `1` (up), `Q` (down)*
```bash
cargo run --bin ferris8 -- "roms/games/Pong (1 player).ch8"
```

**Space Invaders** — *Controls: `W` (start / shoot), `Q` (left), `E` (right)*
```bash
cargo run --bin ferris8 -- "roms/games/Space Invaders [David Winter].ch8" --quirks superchip
```

**Tetris** — *Controls: `Q` (rotate), `W` (left), `E` (right), `A` (drop)*
```bash
cargo run --bin ferris8 -- "roms/games/Tetris [Fran Dachille, 1991].ch8"
```

### Test Suite ROMs (`roms/testing-roms/`)

```bash
# Logo & basic rendering
cargo run --bin ferris8 -- roms/testing-roms/1-chip8-logo.ch8
cargo run --bin ferris8 -- roms/testing-roms/2-ibm-logo.ch8

# Opcode & flag verification
cargo run --bin ferris8 -- roms/testing-roms/3-corax+.ch8
cargo run --bin ferris8 -- roms/testing-roms/4-flags.ch8

# Quirk profile verification (test with vip, chip48, or superchip)
cargo run --bin ferris8 -- roms/testing-roms/5-quirks.ch8 --quirks vip

# Keypad, beep, and scrolling tests
cargo run --bin ferris8 -- roms/testing-roms/6-keypad.ch8
cargo run --bin ferris8 -- roms/testing-roms/7-beep.ch8
cargo run --bin ferris8 -- roms/testing-roms/8-scrolling.ch8
```

### Running With a Config File & Custom Flags

Pass `--config` to load colors, speed, scale, quirk profile, and custom key bindings from a TOML file. Any CLI flag passed alongside `--config` overrides the config file:

```bash
# Run with the included sample config
cargo run --bin ferris8 -- "roms/games/Pong (1 player).ch8" --config config.example.toml

# Load config.example.toml, but override speed to 15 cycles/frame and scale to 12x
cargo run --bin ferris8 -- roms/testing-roms/2-ibm-logo.ch8 --config config.example.toml --speed 15 --scale 12
```

## CLI Flags

Run `cargo run --bin ferris8 -- --help` to display full usage details.

| Flag | Description | Example |
| :--- | :--- | :--- |
| `<ROM>` | *(Required)* Path to the `.ch8` ROM file | `cargo run --bin ferris8 -- roms/testing-roms/2-ibm-logo.ch8` |
| `-s, --speed <N>` | CPU cycles per 60 Hz frame (default: `10`, ~600 Hz) | `cargo run --bin ferris8 -- roms/testing-roms/2-ibm-logo.ch8 --speed 15` |
| `--scale <N>` | Window scale factor (`64*N` by `32*N`; default: `10`) | `cargo run --bin ferris8 -- roms/testing-roms/2-ibm-logo.ch8 --scale 12` |
| `-q, --quirks <PROFILE>` | Quirk profile: `vip`, `chip48`, or `superchip` (default: `vip`) | `cargo run --bin ferris8 -- roms/testing-roms/5-quirks.ch8 --quirks superchip` |
| `-c, --config <PATH>` | Path to a TOML configuration file | `cargo run --bin ferris8 -- roms/testing-roms/2-ibm-logo.ch8 --config config.example.toml` |

**Priority order:** CLI flags override values in the config file, and the config file overrides built-in defaults.

## Configuration File Format

Copy [`config.example.toml`](config.example.toml) (e.g., to `config.toml`) and edit any fields you want to customize. Any omitted field automatically falls back to its built-in default:

```toml
speed = 10
scale = 10
quirks = "vip"
fg_color = "#FFFFFF"
bg_color = "#000000"
key_bindings = [
  "X", "1", "2", "3",
  "Q", "W", "E", "A",
  "S", "D", "Z", "C",
  "4", "R", "F", "V",
]
```

* **`speed`**: CPU instructions executed per 60 Hz frame (`1`–`100`).
* **`scale`**: Display pixel multiplier (`1` or greater).
* **`quirks`**: `"vip"`, `"chip48"`, or `"superchip"`.
* **`fg_color` / `bg_color`**: 6-digit RGB hex colors (e.g., `"#33FF33"` and `"#0A1A0A"` for a retro green CRT look).
* **`key_bindings`**: 16 key names mapped in hex order to CHIP-8 keys `0x0` through `0xF`.

## Controls

### Default CHIP-8 Keypad Mapping
```text
PC Keyboard        CHIP-8 Keypad
1  2  3  4    ->   1  2  3  C
Q  W  E  R    ->   4  5  6  D
A  S  D  F    ->   7  8  9  E
Z  X  C  V    ->   A  0  B  F
```

### Emulator Hotkeys
| Key | Action |
| :--- | :--- |
| `Space` | Pause / resume emulation |
| `Backspace` | Reset emulator and reload the current ROM |
| `=` / `-` | Increase / decrease CPU speed (cycles per frame) |
| `F12` | Save a timestamped PNG screenshot (`screenshot_<timestamp>.png`) |
| `F5` | Save machine state (`<rom_name>.sav.toml`) |
| `F9` | Load machine state (`<rom_name>.sav.toml`) |
| `Escape` | Exit emulator |

## Audio & VS Code Terminal Note

To avoid ALSA/PulseAudio dependency issues on WSL, sound output uses the terminal bell (`\x07`) on the rising edge of the CHIP-8 sound timer alongside a `| BEEP` indicator in the window title.

* **VS Code Integrated Terminal quirk:** VS Code mutes the terminal bell by default. If you run the emulator from VS Code's built-in terminal (for example, when testing `roms/testing-roms/7-beep.ch8`) and do not hear the beep, either:
  1. Enable the bell in VS Code Settings (`"terminal.integrated.enableBell": true`), **or**
  2. Run the command from a native system terminal (such as Windows Terminal, PowerShell/WSL directly, macOS Terminal, or a standard Linux terminal).
* *(When testing `7-beep.ch8`, press and hold any mapped CHIP-8 key such as `1` or `Q` to activate the sound timer.)*

## Running Tests & Lints

```bash
cargo test
cargo clippy
```

## ROM Sources

See [`roms/README.md`](roms/README.md) for sources and licenses for the included Timendus test ROMs (`roms/testing-roms/`) and classic games (`roms/games/`).

## Repo Structure

```text
ferris-boy/
├── Cargo.toml
├── README.md                    # build steps, CLI flags, config format, controls
├── config.example.toml          # documented sample config
├── roms/
│   ├── README.md                # ROM sources and licenses
│   ├── games/                   # playable CHIP-8 games (Pong, Space Invaders, Tetris)
│   └── testing-roms/            # Timendus CHIP-8 test suite (1–8)
├── src/
│   ├── lib.rs                   # declares modules, re-exports public API
│   ├── main.rs                  # entry point: parse CLI, load config, run interactive loop
│   ├── cli.rs                   # clap argument definitions & QuirkProfile FromStr
│   ├── config.rs                # serde TOML config struct, defaults, colors & keymaps
│   ├── error.rs                 # error module
│   ├── rng.rs                   # RandomSource trait, SystemRNG, FixedRNG
│   ├── emulator/
│   │   ├── mod.rs               # Ferris8 struct, load_rom(), tick_timers(), accessors
│   │   ├── cpu.rs               # fetch-decode-execute step() implementation
│   │   ├── instruction.rs       # Instruction enum, decoding, Display
│   │   ├── quirks.rs            # QuirkProfile and Quirks presets
│   │   ├── font.rs              # built-in 4x5 hex font sprites
│   │   └── savestate.rs         # serde SaveState serialization & restore
│   ├── frontend/
│   │   ├── mod.rs               # Frontend trait and generic 60 Hz run() loop
│   │   ├── window.rs            # MinifbFrontend (window, input, hotkeys, beep)
│   │   ├── headless.rs          # HeadlessFrontend for automated tests
│   │   └── screenshot.rs        # PNG screenshot export via the image crate
│   └── bin/
│       └── disasm.rs            # ROM disassembler binary
└── tests/
    └── ...                      # opcode and headless ROM integration tests
```

## AI Usage Disclosure
In the making of this project AI was strictly used for planning and splitting tasks between the two of us. All of the AI usage agrees with the Rust StuCo policies.