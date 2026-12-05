use std::collections::{BTreeSet, HashMap};

use selixyyap_core::{
    application::GroupPlace, chat::NotifyLevel, contacts::Book, keybinds::Binding, theme::Custom,
};

use crate::{KeptSticker, Placement, Prefs, Voice};

#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct Layout {
    pub first_version: Option<String>,
    pub seen_new: Vec<String>,
    pub theme: Option<String>,
    pub custom_themes: Vec<Custom>,
    pub open_folders: BTreeSet<String>,
    pub collapsed: HashMap<String, BTreeSet<String>>,
    pub members_hidden: bool,
    pub developer_mode: bool,
    pub unmute_on_join: Option<bool>,
    pub deafen_on_join: bool,
    pub collapse_long: bool,
    pub pinned: Vec<String>,
    pub archived: Vec<String>,
    pub archive_folder: Option<String>,
    pub contacts: Book,
    pub group_places: HashMap<String, GroupPlace>,
    pub group_notify: HashMap<String, NotifyLevel>,
    pub profile_panel_hidden: bool,
    pub hide_blocked: bool,
    pub skip_call_prompt: bool,
    pub activity_cards_hidden: bool,
    pub sidebar_width: Option<f32>,
    pub members_width: Option<f32>,
    pub aside_width: Option<f32>,
    #[serde(alias = "gif_picker_width")]
    pub picker_width: Option<f32>,
    pub zoom: Option<f32>,
    pub system_title_bar: Option<bool>,
    pub placement: Option<Placement>,
    pub channels: HashMap<String, String>,
    pub reactions: HashMap<String, u32>,
    pub sticker_uses: Vec<KeptSticker>,
    pub sticker_favorites: Vec<KeptSticker>,
    pub keybinds: Vec<Binding>,
    #[serde(flatten)]
    pub voice: Voice,
    #[serde(flatten)]
    pub prefs: Prefs,
}
