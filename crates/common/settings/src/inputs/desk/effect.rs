#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    Clock,
    Language,
    Rows,
    Roster,
    Sidebar,
    Keybinds,
    Idle,
    Theme,
    Noise,
    Spelling,
    LookForUpdates,
    TitleBar(bool),
    Zoom(f32),
}
