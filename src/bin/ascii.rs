//! Created by Zachary Lebak
//!
//! THIS FILE IS FOR TESTING ONLY.
//!
//! This allows for tests to be printed to the terminal
//! to get a visual test without having to wait for
//! the frontend to work.
//!

use ferris8::Ferris8;
use ferris8::emulator::{HEIGHT, WIDTH};

fn main() {
    let path = std::env::args().nth(1).expect("usage: ascii <rom>");
    let rom = std::fs::read(&path).expect("could not read ROM");

    let mut ferris8 = Ferris8::new();
    ferris8.load_rom(&rom).expect("could not load ROM");

    // 60 "frames", 10 instructions each, timers ticked once per frame
    for _ in 0..60 {
        for _ in 0..10 {
            ferris8.step();
        }
        ferris8.tick_timers();
    }

    let d = ferris8.get_display();
    for row in 0..HEIGHT {
        let line: String = (0..WIDTH)
            .map(|col| if d[row * WIDTH + col] { '#' } else { ' ' })
            .collect();
        println!("{line}");
    }
}
