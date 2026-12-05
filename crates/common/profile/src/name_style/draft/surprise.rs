use std::time::{SystemTime, UNIX_EPOCH};

use crate::{EFFECTS, FACES, NameDraft, Paint, presets};

impl NameDraft {
    pub fn surprise(&mut self) {
        let tick = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis() as usize);
        self.font = FACES[tick % FACES.len()].0;
        self.effect = EFFECTS[(tick / 7) % EFFECTS.len()].0;
        let list = presets(self.effect);
        self.paint = Paint::of(list[(tick / 53) % list.len()]);
    }
}
