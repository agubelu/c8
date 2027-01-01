use crate::config::Color;

use itertools::Itertools;
use minifb::{Key, Window, WindowOptions};
use primint::UnsignedPrimInt;

const CHIP8_WIDTH: usize = 64;
const CHIP8_HEIGHT: usize = 32;
const N_PIXELS: usize = CHIP8_HEIGHT * CHIP8_WIDTH;

pub struct Display {
    state: [bool; N_PIXELS],
    pixel_scale: usize,
    window: Window,
    fg_color: Color,
    bg_color: Color,
}

impl Display {
    pub fn new(pixel_scale: usize, fg_color: Color, bg_color: Color) -> Self {
        let window_width = CHIP8_WIDTH * pixel_scale;
        let window_height = CHIP8_HEIGHT * pixel_scale;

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
            fg_color,
            bg_color,
            state: [false; N_PIXELS],
        }
    }

    pub fn render(&mut self) {
        self.render_with_colors(self.fg_color, self.bg_color);
    }

    pub fn render_pause(&mut self) {
        self.render_with_colors(
            color_to_gray(self.fg_color, 0.5),
            color_to_gray(self.bg_color, 0.7),
        );
    }

    pub fn refresh(&mut self) {
        self.window.update();
    }

    pub fn clear(&mut self) {
        // Called by the chip, clears the internal state without redrawing
        self.state = [false; N_PIXELS];
    }

    pub fn draw_sprite<T: UnsignedPrimInt>(&mut self, x: T, y: T, sprite: &[u8]) -> bool {
        // Draws the provided sprite at the specified location, returns if any pixels were removed.
        // The sprite only wraps around if it's drawn entirely outside the screen,
        // having only part of it outside bounds simply clips it.

        let x = x.wrapping_cast::<usize>() % CHIP8_WIDTH;
        let y = y.wrapping_cast::<usize>() % CHIP8_HEIGHT;

        let mut removed = false;
        for (i, &line) in sprite.iter().enumerate() {
            if y + i < CHIP8_HEIGHT {
                removed |= self.draw_sprite_line(x, y + i, line);
            }
        }
        removed
    }

    pub fn key_is_down(&self, key: Key) -> bool {
        self.window.is_key_down(key)
    }

    pub fn key_released_since_update(&self, key: Key) -> bool {
        self.window.is_key_released(key)
    }

    ////////////////////////////////////////////////////////////////////////////////////////////////

    fn draw_sprite_line(&mut self, x: usize, y: usize, line: u8) -> bool {
        let mut removed = false;

        for i in 0..8 {
            if (x + i) < CHIP8_WIDTH {
                let mask = 1 << (7 - i);
                let bit = (line & mask) != 0;
                let ix = x + i + y * CHIP8_WIDTH;
                removed |= self.state[ix] && bit;
                self.state[ix] ^= bit;
            }
        }
        removed
    }

    fn render_with_colors(&mut self, on_color: Color, off_color: Color) {
        let (width, height) = self.window.get_size();
        let mut buffer = vec![off_color.0; width * height];

        for ix in self.state.iter().positions(|px| *px) {
            let scaled_x = (ix % CHIP8_WIDTH) * self.pixel_scale;
            let scaled_y = (ix / CHIP8_WIDTH) * self.pixel_scale;
            let scaled_ix = scaled_x + scaled_y * width;

            for dx in 0..self.pixel_scale {
                for dy in 0..self.pixel_scale {
                    buffer[scaled_ix + dx + (dy * width)] = on_color.0;
                }
            }
        }

        self.window.update_with_buffer(&buffer, width, height).expect("Error updating window.");
    }

}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////

const fn color_to_gray(color: Color, amt: f32) -> Color {
    // Drifts a whole RGB color towards gray
    let r = component_to_gray(((color.0 & 0xFF0000) >> 16) as u8, amt);
    let g = component_to_gray(((color.0 & 0xFF00) >> 8) as u8, amt);
    let b = component_to_gray((color.0 & 0xFF) as u8, amt);

    Color((r as u32) << 16 | (g as u32) << 8 | b as u32)
}

const fn component_to_gray(color: u8, amt: f32) -> u8 {
    // Drifts a single color component towards gray by the desired amount (0-1)
    let gray = 128.0;
    let c = color as f32;
    let res = c + amt * (gray - c);
    res.round() as u8
}