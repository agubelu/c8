use std::fs;
use std::thread::sleep;
use std::time::{Duration, Instant};

#[cfg(feature = "beeper")]
use crate::audio::Beeper;
use crate::chip::Chip;
use crate::config::Config;
use crate::display::Display;

use minifb::Key;

const FRAME_DURATION: Duration = Duration::from_nanos(16_666_667);

pub struct Emulator {
    chip: Chip,
    display: Display,
    #[cfg(feature = "beeper")]
    beeper: Beeper,
    chip_hz: u64,
}

impl Emulator {
    pub fn new(config: &Config) -> Self {
        let program_bytes = fs::read(&config.rom).expect("ROM file not found or not readable.");

        Self {
            chip: Chip::new(&program_bytes),
            display: Display::new(config.pixel_scale, config.fg_color, config.bg_color),
            #[cfg(feature = "beeper")]
            beeper: Beeper::new(config.beeper_tone),
            chip_hz: config.cpu_hz,
        }
    }

    pub fn play(&mut self) {
        let mut acc = 0;
        let mut next_frame_at = Instant::now();

        loop {
            self.poll_pause();
            let keys = self.poll_keys();
            self.chip.set_keys(keys);

            acc += self.chip_hz;
            let steps_this_frame = acc / 60;
            for _ in 0..steps_this_frame {
                if !self.chip.step(&mut self.display) {
                    break; // Blocked waiting for keys, skip all other instructions in this frame.
                }
            }

            // Accumulate "partial" chip steps for the next frame to approximate "chip_hz" as closely as possible.
            acc %= 60;

            #[cfg(feature = "beeper")] {
                if self.chip.sound_timer() > 0 {
                    self.beeper.beep();
                } else {
                    self.beeper.stop();
                }
            }

            self.display.render();
            self.chip.decrease_timers();

            // Sleep until the next frame
            next_frame_at += FRAME_DURATION;

            match next_frame_at.checked_duration_since(Instant::now()) {
                Some(sleep_duration) => sleep(sleep_duration),
                // This can happen if we fall behind, for example if the emulator is paused.
                // Rather than trying to catch up, we reset the frame timer to continue normally from here.
                None => next_frame_at = Instant::now(),
            };
        }
    }

    fn poll_keys(&self) -> [bool; 16] {
        let keys = [
            Key::Key0,
            Key::Key1,
            Key::Key2,
            Key::Key3,
            Key::Key4,
            Key::Key5,
            Key::Key6,
            Key::Key7,
            Key::Key8,
            Key::Key9,
            Key::A,
            Key::B,
            Key::C,
            Key::D,
            Key::E,
            Key::F,
        ];
        keys.map(|k| self.display.key_is_down(k))
    }

    fn poll_pause(&mut self) {
        if self.display.key_released_since_update(Key::Escape) {
            // Render paused screen and wait for another press
            self.display.render_pause();
            while !self.display.key_released_since_update(Key::Escape) {
                sleep(FRAME_DURATION);
                self.display.refresh();
            }
        }
    }
}
