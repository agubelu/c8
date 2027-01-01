use std::fmt::Display;
use std::path::PathBuf;
use std::str::FromStr;

use clap::Parser;
use regex::Regex;

#[derive(Parser)]
pub struct Config {
    pub rom: PathBuf,
    #[arg(short, long, default_value_t = 8000, help = "Target CPU frequency for the emulator")]
    pub cpu_hz: u64,
    #[arg(short = 't', long, default_value_t = 500.0, help = "Beeper frequency in Hz")]
    pub beeper_tone: f32,
    #[arg(short = 's', long, default_value_t = 10, help = "Pixel scale")]
    pub pixel_scale: usize,
    #[arg(short, long, default_value_t = Color(0x111111), help = "Background color")]
    pub bg_color: Color,
    #[arg(short, long, default_value_t = Color(0xEEEEEE), help = "Foreground color")]
    pub fg_color: Color,
}

#[derive(Copy, Clone)]
pub struct Color(pub u32);
impl FromStr for Color {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let re_long = Regex::new("^#?([0-9A-Fa-f]{6})$").unwrap();
        let re_short = Regex::new("^#?([0-9A-Fa-f]{3})$").unwrap();

        if let Some(m) = re_long.captures(s) {
            let val = u32::from_str_radix(&m[1], 16).unwrap();
            Ok(Color(val))
        } else if let Some(m) = re_short.captures(s) {
            let short = u32::from_str_radix(&m[1], 16).unwrap();
            let (r, g, b) = ((short & 0xF00) >> 8, (short & 0x0F0) >> 4, short & 0x00F);
            let val = r << 20 | r << 16 | g << 12 | g << 8 | b << 4 | b;
            Ok(Color(val))
        } else {
            Err(format!("Invalid hex string: {s}"))
        }
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:06X}", self.0)
    }
}
