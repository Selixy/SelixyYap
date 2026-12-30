use std::collections::BTreeMap;

use selixyyap_core::application::Cosmetics;

use crate::{Animate, Kept};

#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub interface_language: Option<String>,
    pub twelve_hour_clock: bool,
    pub clock_seconds: bool,
    pub date_format: Option<i32>,
    pub text_size: Option<i32>,
    pub hour_cycle: Option<i32>,
    pub message_group_spacing: Option<i32>,
    pub always_underline_links: Option<bool>,
    pub show_reactions: Option<bool>,
    pub link_previews: Option<bool>,
    pub boost_gems: Option<bool>,
    pub reply_ping: Option<bool>,
    pub strip_tracking: Option<bool>,
    pub protect_media: Option<bool>,
    pub share_typing: Option<bool>,
    pub spellcheck: Option<bool>,
    pub slash_suggestions: Option<bool>,
    pub send_button: Option<bool>,
    pub spell_languages: Option<Vec<String>>,
    pub spell_words: Vec<String>,
    pub plugins: BTreeMap<String, Kept>,
    pub animate: Animate,
    pub source_logos: bool,
    pub contact_main: bool,
    pub server_sources: Option<bool>,
    pub own_theme: Option<bool>,
    pub nameplates: Option<bool>,
    pub profile_effects: Option<bool>,
    pub decorations: Option<bool>,
    pub moving_cosmetics: Option<bool>,
    pub name_styles: Option<bool>,
    pub server_tags: Option<bool>,
    pub profile_frames: Option<bool>,
    pub notifications: Option<bool>,
    pub notification_text: Option<bool>,
    pub flash_taskbar: Option<bool>,
    pub message_sound: Option<bool>,
    pub ring_sound: Option<bool>,
    pub notify_selected_channel: bool,
    pub disable_all_sounds: bool,
    pub disable_unread_badge: bool,
    pub gpu_rendering: bool,
    pub close_to_tray: Option<bool>,
    pub multiple_windows: bool,
    pub show_hidden_channels: bool,
    pub sync_discord_reads: Option<bool>,
    pub show_idle: Option<bool>,
    pub game_executables: Vec<(String, String)>,
    pub check_for_updates: Option<bool>,
    pub update_nightlies: bool,
    pub skipped_update: Option<String>,
    pub announced_update: Option<String>,
}

impl Prefs {
    pub fn cosmetics(&self) -> Cosmetics {
        let default = Cosmetics::default();
        Cosmetics {
            effects: self.profile_effects.unwrap_or(default.effects),
            decorations: self.decorations.unwrap_or(default.decorations),
            moving: self.moving_cosmetics.unwrap_or(default.moving)
                && self.animate != Animate::Never,
            name_styles: self.name_styles.unwrap_or(default.name_styles),
            server_tags: self.server_tags.unwrap_or(default.server_tags),
            frames: self.profile_frames.unwrap_or(default.frames),
        }
    }
}
