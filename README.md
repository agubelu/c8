# c8

A CHIP-8 emulator. To use:

`c8 <path_to_rom> [options]`

or

`cargo run --release -- <path_to_rom> [options]`

Where options are:

```
-c, --cpu-hz <CPU_HZ>            Target CPU frequency for the emulator [default: 8000]
-t, --beeper-tone <BEEPER_TONE>  Beeper frequency in Hz [default: 500]
-s, --pixel-scale <PIXEL_SCALE>  Pixel scale [default: 10]
-b, --bg-color <BG_COLOR>        Background color [default: #111111]
-f, --fg-color <FG_COLOR>        Foreground color [default: #EEEEEE]
-h, --help                       Print help
```

Controls:
- Keys 0-9 and A-F for the corresponding keys in the CHIP-8 keypad.
- ESC to pause.
- CTRL+C in the terminal window to quit.