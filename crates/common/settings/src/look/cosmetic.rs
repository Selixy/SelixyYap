use selixyyap_core::application::Action;

use crate::{Desk, Effect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cosmetic {
    Effects,
    Decorations,
    Nameplates,
    Moving,
    NameStyles,
    ServerTags,
    Frames,
}

impl Desk<'_> {
    pub fn cosmetic(&mut self, cosmetic: Cosmetic, on: bool) {
        let prefs = &mut self.layout.prefs;
        let (slot, key) = match cosmetic {
            Cosmetic::Effects => (&mut prefs.profile_effects, "profile_effects"),
            Cosmetic::Decorations => (&mut prefs.decorations, "decorations"),
            Cosmetic::Nameplates => (&mut prefs.nameplates, "nameplates"),
            Cosmetic::Moving => (&mut prefs.moving_cosmetics, "moving_cosmetics"),
            Cosmetic::NameStyles => (&mut prefs.name_styles, "name_styles"),
            Cosmetic::ServerTags => (&mut prefs.server_tags, "server_tags"),
            Cosmetic::Frames => (&mut prefs.profile_frames, "profile_frames"),
        };
        *slot = Some(on);
        self.keep(key, on);
        let action = if cosmetic == Cosmetic::Nameplates {
            Action::HideNameplates(!on)
        } else {
            Action::SetCosmetics(self.layout.prefs.cosmetics())
        };
        self.client.dispatch(action);
        self.tell(Effect::Roster);
    }
}
