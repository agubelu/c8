#[cfg(feature = "beeper")]
mod audio;
mod chip;
mod display;
mod emulator;

use std::env::args;
use std::fs;

fn main() {
    let program_path = args().nth(1).expect("Must provide program path");
    let program = fs::read(program_path).unwrap();

    let mut emu = emulator::Emulator::new(&program);
    emu.play();
}
