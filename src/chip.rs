use crate::display::Display;

use primint::UnsignedPrimInt;
use rand::prelude::{RngExt, SmallRng};


const FLAG_REG: usize = 0xF;
pub struct Chip {
    rng: SmallRng,
    memory: [u8; 4096],
    registers: [u8; 16],
    keys: [bool; 16],
    stack: [u16; 16],
    i: u16,
    pc: u16,
    stack_ptr: u8,
    delay_timer: u8,
    sound_timer: u8,
    // WSxxKKKK where W: waiting for key release (F_0A op), S: set (to allow for key 0), KKKK: key code
    last_key_release: u8,
}

impl Chip {
    pub fn new(program: &[u8]) -> Self {
        Chip {
            memory: initialize_memory(program),
            rng: rand::make_rng(),
            registers: [0; 16],
            keys: [false; 16],
            last_key_release: 0,
            stack: [0; 16],
            stack_ptr: 0,
            i: 0,
            pc: 0x200,
            delay_timer: 0,
            sound_timer: 0,
        }
    }

    /**
     * Executes a single instruction. Returns whether the chip can continue without waiting.
     */
    pub fn step(&mut self, display: &mut Display) -> bool {
        let (hi, lo) = (self.read_memory(self.pc), self.read_memory(self.pc + 1));
        self.pc += 2;

        let (a, b, c, d) = ((hi & 0xF0) >> 4, hi & 0xF, (lo & 0xF0) >> 4, lo & 0xF);
        match (a, b, c, d) {
            (0, 0, 0xE, 0) => display.clear(),

            (0, 0, 0xE, 0xE) => {
                // Subroutine return
                assert!(self.stack_ptr > 0, "Invalid routine return.");
                self.stack_ptr -= 1;
                self.pc = self.stack[self.stack_ptr as usize];
            },

            (0, _, _, _) => {/* Ignore */},

            (1, _, _, _) => {
                // Jump to address
                self.pc = join3(b, c, d);
            },

            (2, _, _, _) => {
                // Call subroutine
                assert!(self.stack_ptr < 16, "Stack size exceeded.");
                self.stack[self.stack_ptr as usize] = self.pc;
                self.stack_ptr += 1;
                self.pc = join3(b, c, d);
            },

            (3, _, _, _) => {
                // 3bkk - Skip next instruction if Vb = kk
                if self.get_register(b) == lo {
                    self.pc += 2;
                }
            },

            (4, _, _, _) => {
                // 4bkk - Skip next instruction if Vb != kk
                if self.get_register(b) != lo {
                    self.pc += 2;
                }
            },

            (5, _, _, 0) => {
                // 5bc0 - Skip next instruction if Vb = Vc
                if self.get_register(b) == self.get_register(c) {
                    self.pc += 2;
                }
            },

            (6, _, _, _) => {
                // 6bkk - Set Vb <- kk
                self.set_register(b, lo);
            },

            (7, _, _, _) => {
                // 7bkk - Set Vb <- Vb + kk
                *self.get_register_mut(b) += lo;
            },

            (8, _, _, 0) => {
                // 8bc0 - Set Vb <- Vc
                self.set_register(b, self.get_register(c));
            },

            (8, _, _, 1) => {
                // 8bc1 - Set Vb <- Vb OR Vc, reset flag
                *self.get_register_mut(b) |= self.get_register(c);
                self.set_register(FLAG_REG, 0u8);
            },

            (8, _, _, 2) => {
                // 8bc2 - Set Vb <- Vb AND Vc, reset flag
                *self.get_register_mut(b) &= self.get_register(c);
                self.set_register(FLAG_REG, 0u8);
            },

            (8, _, _, 3) => {
                // 8bc3 - Set Vb <- Vb XOR Vc, reset flag
                *self.get_register_mut(b) ^= self.get_register(c);
                self.set_register(FLAG_REG, 0u8);
            },

            (8, _, _, 4) => {
                // 8bc4 - Set Vb <- Vb + Vc, flag <- carry
                let (res, carry) = self.get_register(b).carrying_add(self.get_register(c), false);
                self.set_register(b, res);
                self.set_register(FLAG_REG, carry as u8);
            },

            (8, _, _, 5) => {
                // 8bc5 - Set Vb <- Vb - Vc, flag = NOT borrow
                let (res, borrow) = self.get_register(b).borrowing_sub(self.get_register(c), false);
                self.set_register(b, res);
                self.set_register(FLAG_REG, !borrow as u8);
            },

            (8, _, _, 6) => {
                // 8bc6 - flag <- Vc[0], Vb <- Vc / 2
                self.set_register(FLAG_REG, self.get_register(c) & 1);
                self.set_register(b, self.get_register(c) / 2);
            },

            (8, _, _, 7) => {
                // 8bc7 - Set Vb <- Vc - Vb, flag = NOT borrow
                let (res, borrow) = self.get_register(c).borrowing_sub(self.get_register(b), false);
                self.set_register(b, res);
                self.set_register(FLAG_REG, !borrow as u8);
            },

            (8, _, _, 0xE) => {
                // 8bcE - flag <- Vc[7], Vb <- Vc * 2
                self.set_register(FLAG_REG, (self.get_register(c) & 0x80) >> 7);
                self.set_register(b, self.get_register(c) * 2);
            },

            (9, _, _, 0) => {
                // 9bc0 - Skip next instruction if Vb != Vc
                if self.get_register(b) != self.get_register(c) {
                    self.pc += 2;
                }
            },

            (0xA, _, _, _) => {
                // Annn - I <- nnn
                self.i = join3(b, c, d);
            },

            (0xB, _, _, _) => {
                // Bnnn - Jump to V0 + nnn
                self.pc = self.get_register(0u8) as u16 + join3(b, c, d);
            },

            (0xC, _, _, _) => {
                // Cbkk - Set Vb <- random byte AND kk
                let rnd: u8 = self.rng.random();
                self.set_register(b, lo & rnd);
            },

            (0xD, _, _, _) => {
                // Dbcn - Display the n-byte sprite at memory position I at coordinates (Vb, Vc), set flag <- collision
                let x = self.get_register(b);
                let y = self.get_register(c);
                let sprite = &self.memory[self.i as usize .. self.i as usize + d as usize];
                self.set_register(FLAG_REG, display.draw_sprite(x, y, sprite) as u8);
                return false;
            },

            (0xE, _, 9, 0xE) => {
                // Eb9E - Skip next instruction if key with the value of Vb is pressed
                let key = self.get_register(b);
                assert!(key < 16);
                if self.key_state(key) {
                    self.pc += 2;
                }
            },

            (0xE, _, 0xA, 1) => {
                // EbA1 - Skip next instruction if key with the value of Vb is not pressed
                let key = self.get_register(b);
                assert!(key < 16);
                if !self.key_state(key) {
                    self.pc += 2;
                }
            },

            (0xF, _, 0, 7) => {
                // Fb07 - Set Vb <- delay timer value
                self.set_register(b, self.delay_timer);
            },

            (0xF, _, 0, 0xA) => {
                // Fb0A - Wait for a key press, store the value of the key in Vb
                let (waiting_flag, set_flag) = (self.last_key_release & 0x80, self.last_key_release & 0x40);
                if waiting_flag == 0 || set_flag == 0 {
                    // First time we hit the wait or no new key release yet, set the waiting flag and rewind pc
                    self.last_key_release = 0x80;
                    self.pc -= 2;
                } else {
                    // We got a new key release, unset the waiting flag and write the key to Vb
                    self.last_key_release &= 0x7F;
                    self.set_register(b, self.last_key_release & 0x0F);
                }
            },

            (0xF, _, 1, 5) => {
                // Fb15 - Set delay timer <- Vb
                self.delay_timer = self.get_register(b);
            },

            (0xF, _, 1, 8) => {
                // Fb18 - Set sound timer <- Vb
                self.sound_timer = self.get_register(b);
            },

            (0xF, _, 1, 0xE) => {
                // Fb1E - Set I = I + Vb.
                self.i += self.get_register(b) as u16;
            },

            (0xF, _, 2, 9) => {
                // Fx29 - Set I <- location of sprite for digit Vb
                self.i = 5 * self.get_register(b) as u16; // sprites start at position 0x00, each is 5 bytes.
            },

            (0xF, _, 3, 3) => {
                // Fb33 - Store BCD representation of Vb in memory locations I, I+1, and I+2.
                let val = self.get_register(b);
                self.write_memory(self.i, val / 100);
                self.write_memory(self.i + 1, (val / 10) % 10);
                self.write_memory(self.i + 2, val % 10);
            }

            (0xF, _, 5, 5) => {
                // Fb55 - Store registers V0 through Vb in memory starting at location I.
                let (i, k) = (self.i as usize, b as usize);
                self.memory[i..=i+k].copy_from_slice(&self.registers[..=k]);
                self.i += b as u16 + 1;
            },

            (0xF, _, 6, 5) => {
                // Fb65 - Read registers V0 through Vb from memory starting at location I
                let (i, k) = (self.i as usize, b as usize);
                self.registers[..=k].copy_from_slice(&self.memory[i..=i+k]);
                self.i += b as u16 + 1;
            }

            _ => unreachable!("Unknown opcode"),
        };

        true
    }

    pub fn set_keys(&mut self, keys: [bool; 16]) {
        if let Some(released) = self.keys.iter().zip(keys).position(|(prev, after)| *prev && !after) {
            self.last_key_release = (self.last_key_release & 0x80) | 0x40 | released as u8;
        }
        self.keys = keys;
    }

    pub fn decrease_timers(&mut self) {
        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
    }

    pub fn sound_timer(&self) -> u8 {
        self.sound_timer
    }

    ////////////////////////////////////////////////////////////////////////////////////////////////

    fn get_register<T: UnsignedPrimInt>(&self, ix: T) -> u8 {
        self.registers[ix.wrapping_cast::<usize>()]
    }

    fn get_register_mut<T: UnsignedPrimInt>(&mut self, ix: T) -> &mut u8 {
        &mut self.registers[ix.wrapping_cast::<usize>()]
    }

    fn set_register<T1: UnsignedPrimInt, T2: UnsignedPrimInt>(&mut self, ix: T1, val: T2) {
        self.registers[ix.wrapping_cast::<usize>()] = val.wrapping_cast::<u8>();
    }

    fn read_memory<T: UnsignedPrimInt>(&self, addr: T) -> u8 {
        self.memory[addr.wrapping_cast::<usize>()]
    }

    fn write_memory<T1: UnsignedPrimInt, T2: UnsignedPrimInt>(&mut self, addr: T1, val: T2) {
        self.memory[addr.wrapping_cast::<usize>()] = val.wrapping_cast::<u8>();
    }

    fn key_state<T: UnsignedPrimInt>(&self, key: T) -> bool {
        self.keys[key.wrapping_cast::<usize>()]
    }
}

const fn join3(a: u8, b: u8, c: u8) -> u16 {
    // Join three 4-bit numbers into a 12-bit one
    ((a as u16) << 8) | ((b as u16) << 4) | c as u16
}

#[test]
fn test_join3() {
    assert_eq!(join3(0x2, 0x5, 0x0), 0x250)
}

fn initialize_memory(program: &[u8]) -> [u8; 4096] {
    assert!(program.len() <= 3584, "Program too long");
    let mut memory = [0; 4096];

    // Initialize the 0-F sprites in the reserved memory area
    memory[..80].copy_from_slice(&[
        0xF0, 0x90, 0x90, 0x90, 0xF0,
        0x20, 0x60, 0x20, 0x20, 0x70,
        0xF0, 0x10, 0xF0, 0x80, 0xF0,
        0xF0, 0x10, 0xF0, 0x10, 0xF0,
        0x90, 0x90, 0xF0, 0x10, 0x10,
        0xF0, 0x80, 0xF0, 0x10, 0xF0,
        0xF0, 0x80, 0xF0, 0x90, 0xF0,
        0xF0, 0x10, 0x20, 0x40, 0x40,
        0xF0, 0x90, 0xF0, 0x90, 0xF0,
        0xF0, 0x90, 0xF0, 0x10, 0xF0,
        0xF0, 0x90, 0xF0, 0x90, 0x90,
        0xE0, 0x90, 0xE0, 0x90, 0xE0,
        0xF0, 0x80, 0x80, 0x80, 0xF0,
        0xE0, 0x90, 0x90, 0x90, 0xE0,
        0xF0, 0x80, 0xF0, 0x80, 0xF0,
        0xF0, 0x80, 0xF0, 0x80, 0x80,
    ]);

    // Copy the program into memory
    memory[512..512 + program.len()].copy_from_slice(program);
    memory
}
