#[cfg(feature = "audio")]
mod audio;

mod chip;
mod display;
mod emulator;

fn main() {
    println!("Hello, world!");

    #[cfg(feature = "audio")] {
        use std::time::Duration;
        let mut beeper = audio::Beeper::new(400.0);
        beeper.beep();
        std::thread::sleep(Duration::from_secs(1));
        beeper.stop();
        std::thread::sleep(Duration::from_secs(1));
    }
}
