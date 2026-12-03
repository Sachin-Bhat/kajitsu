use amane::{Audio, Service};

use crate::settings::Settings;

pub const NORMAL_LIMIT: u8 = 100;
const BOOST_LIMIT: u8 = 150;

#[derive(Clone, Copy)]
pub enum Direction {
    Output,
    Input,
}

impl Direction {
    fn boost_setting(self) -> &'static str {
        match self {
            Self::Output => "audio_volume_boost",
            Self::Input => "audio_microphone_boost",
        }
    }

    fn boosted(self) -> bool {
        Settings::read().flag(self.boost_setting())
    }

    pub fn limit(self) -> u8 {
        if self.boosted() {
            BOOST_LIMIT
        } else {
            NORMAL_LIMIT
        }
    }

    pub fn set_volume(self, volume: u8) {
        match (self, self.boosted()) {
            (Self::Output, false) => Audio::set_volume(volume),
            (Self::Output, true) => Audio::set_boosted_volume(volume),
            (Self::Input, false) => Audio::set_microphone_volume(volume),
            (Self::Input, true) => Audio::set_boosted_microphone_volume(volume),
        }
    }

    pub fn set_boost(self, enabled: bool) {
        Settings::set(self.boost_setting(), enabled);
        if !enabled {
            match self {
                Self::Output => Audio::clear_volume_boost(),
                Self::Input => Audio::clear_microphone_boost(),
            }
        }
    }
}
