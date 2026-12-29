use std::time::Duration;

#[cfg(feature = "audio")]
use crate::audio::Beeper;

const FRAME: Duration = Duration::from_nanos(16_666_667);