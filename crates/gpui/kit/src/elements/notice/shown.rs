// Si un bandeau d'avis est affiché : la barre latérale en perd son coin arrondi.

use gpui::{App, Global};

#[derive(Default, PartialEq, Eq)]
struct NoticeShown(bool);

impl Global for NoticeShown {}

pub fn set_notice_shown(cx: &mut App, shown: bool) {
    if notice_shown(cx) != shown {
        cx.set_global(NoticeShown(shown));
        cx.refresh_windows();
    }
}

pub fn notice_shown(cx: &App) -> bool {
    cx.try_global::<NoticeShown>().is_some_and(|state| state.0)
}
