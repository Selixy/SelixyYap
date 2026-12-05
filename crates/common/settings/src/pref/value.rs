use std::path::PathBuf;

use selixyyap_core::selixyyap_discord::display_settings::Edit;

#[derive(Clone, Debug)]
pub enum Pref {
    Language(usize),
    HourCycle(usize),
    Seconds(bool),
    DateFormat(usize),
    TextSize(usize),
    GroupSpacing(usize),
    Zoom(usize),
    UnderlineLinks(bool),
    ShowReactions(bool),
    ReducedMotion(bool),
    Display(Edit),
    LinkPreviews(bool),
    CollapseLong(bool),
    BoostGems(bool),
    SourceLogos(bool),
    ContactMain(bool),
    ServerSources(bool),
    ShareTyping(bool),
    Spellcheck(bool),
    PluginAdd(String),
    PluginActive(String, bool),
    PluginPick,
    PluginImported(PathBuf),
    PluginQuery(String),
    PluginMenu(bool),
    SpellLanguage(String, bool),
    ReplyPing(bool),
    StripTracking(bool),
    ProtectMedia(bool),
    Notifications(bool),
    NotificationText(bool),
    FlashTaskbar(bool),
    MessageSound(bool),
    RingSound(bool),
    SelectedChannelSound(bool),
    DisableAllSounds(bool),
    UnreadBadge(bool),
    AdvancedNotifications(bool),
    MobileDelay(usize),
    SoundSet(usize),
    SoundVolume(u32, bool),
    AdjustEach(bool),
    EachSound(usize, u32, bool),
    PlaySound(usize),
    GpuRendering(bool),
    GpuEncoding(bool),
    CloseToTray(bool),
    MultipleWindows(bool),
    DeveloperMode(bool),
    ShowHiddenChannels(bool),
    SyncReads(bool),
    ShowIdle(bool),
    HideBlocked(bool),
    CheckUpdates(bool),
    Nightlies(bool),
    StartOnSignIn(bool),
    DiscordLinks(bool),
    SystemTitleBar(bool),
}

pub const TEXT_SIZES: [i32; 7] = [12, 14, 15, 16, 18, 20, 24];

pub const GROUP_SPACINGS: [i32; 5] = [0, 4, 8, 16, 24];

pub const ZOOMS: [f32; 11] = [
    0.5, 0.65, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.7, 2.0,
];
