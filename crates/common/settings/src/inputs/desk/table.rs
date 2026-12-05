use selixyyap_client::client::Client;
use selixyyap_core::sounds::{self, Sound};
use selixyyap_layout::{Layout, store};

use crate::Effect;

pub struct Desk<'a> {
    pub client: &'a mut Client,
    pub layout: &'a mut Layout,
    pub writes: bool,
    pub effects: Vec<Effect>,
}

impl<'a> Desk<'a> {
    pub fn new(client: &'a mut Client, layout: &'a mut Layout, writes: bool) -> Self {
        Self {
            client,
            layout,
            writes,
            effects: Vec::new(),
        }
    }

    pub fn keep(&self, key: &str, value: impl serde::Serialize) {
        if self.writes {
            store(self.client.root(), key, value);
        }
    }

    pub fn tell(&mut self, effect: Effect) {
        self.effects.push(effect);
    }

    pub fn play(&self, sound: Sound, gain: f32) {
        sounds::play(
            self.layout.voice.sound_set,
            sound,
            gain,
            self.client.state().voice.speaker.as_deref(),
        );
    }
}
