use itertools::Itertools;
use minifb::{Key, Window, WindowOptions};
use primint::UnsignedPrimInt;

const CHIP8_WIDTH: u16 = 64;
const CHIP8_HEIGHT: u16 = 32;
const N_PIXELS: usize = (CHIP8_HEIGHT * CHIP8_WIDTH) as usize;

const ON_COLOR: u32 = 0x00FFFFFF;
const OFF_COLOR: u32 = 0;

pub struct Display {
    state: [bool; N_PIXELS],
    pixel_scale: usize,
    window: Window,
}

impl Display {
    pub fn new(pixel_scale: usize) -> Self {
        let window_width = CHIP8_WIDTH as usize * pixel_scale;
        let window_height = CHIP8_HEIGHT as usize * pixel_scale;

        let mut window = Window::new(
            "Chip-8 emulator",
            window_width,
            window_height,
            WindowOptions::default(),
        ).expect("Error creating window.");
        window.set_target_fps(60);

        Self {
            window,
            pixel_scale,
            state: [false; N_PIXELS],
        }
    }

    pub fn render(&mut self) {
        let (width, height) = self.window.get_size();
        let mut buffer = vec![OFF_COLOR; width * height];

        for ix in self.state.iter().positions(|px| *px) {
            let scaled_x = (ix % CHIP8_WIDTH as usize) * self.pixel_scale;
            let scaled_y = (ix / CHIP8_WIDTH as usize) * self.pixel_scale;
            let scaled_ix = scaled_x + scaled_y * width;

            for dx in 0..self.pixel_scale {
                for dy in 0..self.pixel_scale {
                    buffer[scaled_ix + dx + (dy * width)] = ON_COLOR;
                }
            }
        }

        self.window.update_with_buffer(&buffer, width, height).expect("Error updating window.")
    }

    pub fn clear(&mut self) {
        // Called by the chip, clears the internal state without redrawing
        self.state = [false; N_PIXELS];
    }

    pub fn draw_sprite<T: UnsignedPrimInt>(&mut self, x: T, y: T, sprite: &[u8]) -> bool {
        // Draws the provided sprite at the specified location, returns if any pixels were removed.
        // The sprite only wraps around if it's drawn entirely outside the screen,
        // having only part of it outside bounds simply clips it.

        let x = x.wrapping_cast::<u16>() % CHIP8_WIDTH;
        let y = y.wrapping_cast::<u16>() % CHIP8_HEIGHT;

        let mut removed = false;
        for (i, &line) in sprite.iter().enumerate() {
            if (y + i as u16) < CHIP8_HEIGHT {
                removed |= self.draw_sprite_line(x, y + i as u16, line);
            }
        }
        removed
    }

    pub fn key_status(&self, key: Key) -> bool {
        self.window.is_key_down(key)
    }

    ////////////////////////////////////////////////////////////////////////////////////////////////

    fn draw_sprite_line(&mut self, x: u16, y: u16, line: u8) -> bool {
        let mut removed = false;

        for i in 0..8 {
            if (x + i) < CHIP8_WIDTH {
                let mask = 1 << (7 - i);
                let bit = (line & mask) != 0;
                let ix = (x + i + y * CHIP8_WIDTH) as usize;
                removed |= self.state[ix] && bit;
                self.state[ix] ^= bit;
            }
        }
        removed
    }
}
