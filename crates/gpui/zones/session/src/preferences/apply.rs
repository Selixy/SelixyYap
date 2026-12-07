use std::path::Path;

use gpui::{App, SmoothScrolling};
use selixyyap_client::client::Client;
use selixyyap_core::{application::Action, discord::set_custom_games};
use selixyyap_gpui_kit::set_theme;
use selixyyap_layout::{Animate, Layout, Themes, load_translations};

pub fn apply_language(root: &Path) {
    let layout = read(root);
    load_translations(root, layout.prefs.active_plugins());
    layout.prefs.apply_language();
}

pub fn apply_preferences(cx: &mut App, root: &Path) {
    let layout = read(root);
    load_translations(root, layout.prefs.active_plugins());
    layout.prefs.apply_language();
    set_theme(cx, Themes::read(&layout).palette().1);
    apply_motion(cx, &layout);
}

pub fn apply_motion(cx: &mut App, layout: &Layout) {
    cx.set_global(SmoothScrolling(layout.prefs.animate != Animate::Never));
}

pub(crate) fn restore(client: &mut Client) -> Layout {
    let layout = read(client.root());
    for action in layout.actions() {
        if client.started || !needs_backend(&action) {
            client.dispatch(action);
        }
    }
    layout.remember(&mut client.app);
    layout.voice.apply();
    set_custom_games(&layout.prefs.game_executables);
    client.share_typing = layout.prefs.share_typing.unwrap_or(true);
    layout
}

pub(crate) fn needs_backend(action: &Action) -> bool {
    matches!(action, Action::ProtectMedia(_))
}

fn read(root: &Path) -> Layout {
    let mut layout = Layout::read(root);
    layout.prefs.settle_clock();
    layout
}
