use rodio::{source::SineWave, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

pub struct Beeper {
    player: Player,
    _device: MixerDeviceSink,
    freq: f32,
    beeping: bool,
}

impl Beeper {
    pub fn new(freq: f32) -> Self {
        let mut device = DeviceSinkBuilder::open_default_sink().unwrap();
        device.log_on_drop(false);
        let player = Player::connect_new(device.mixer());
        Self { _device: device, beeping: false, player, freq }
    }

    pub fn beep(&mut self) {
        if !self.beeping {
            self.beeping = true;
            self.player.append(
                SineWave::new(self.freq).amplify(0.2)
            );
        }
    }

    pub fn stop(&mut self) {
        if self.beeping {
            self.beeping = false;
            self.player.stop();
        }
    }
}
