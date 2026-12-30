#[cfg(feature = "audio")]
mod audio;
mod chip;
mod display;
mod emulator;

fn main() {
    let mut emu = emulator::Emulator::new();
    emu.play();
}
