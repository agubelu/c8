#[cfg(feature = "beeper")]
mod audio;
mod chip;
mod config;
mod display;
mod emulator;

use clap::Parser;

fn main() {
    let config = config::Config::parse();
    let mut emu = emulator::Emulator::new(&config);
    emu.play();
}
