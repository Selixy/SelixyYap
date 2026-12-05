use gpui::{App, Entity, FocusHandle, Global, Modifiers, WeakEntity, Window};
use selixyyap_core::keybinds::{Key, Recorder};
use selixyyap_gpui_session::Session;

use crate::root::Settings;

pub(super) struct Capture {
    focus: FocusHandle,
    row: Option<usize>,
    recorder: Recorder,
    held: Modifiers,
}

impl Global for Capture {}

pub(crate) struct Heard {
    pub key: Key,
    pub pressed: bool,
    pub escape: bool,
}

pub(crate) fn current(cx: &App) -> Option<(FocusHandle, Option<(usize, String)>)> {
    let capture = cx.try_global::<Capture>()?;
    let shown = capture.row.map(|row| (row, capture.recorder.shown()));
    Some((capture.focus.clone(), shown))
}

pub(crate) fn toggle(row: usize, screen: &WeakEntity<Settings>, window: &mut Window, cx: &mut App) {
    if !cx.has_global::<Capture>() {
        let focus = cx.focus_handle();
        cx.set_global(Capture {
            focus,
            row: None,
            recorder: Recorder::default(),
            held: Modifiers::default(),
        });
    }
    let capture = cx.global_mut::<Capture>();
    let on = capture.row != Some(row);
    capture.row = on.then_some(row);
    capture.recorder = Recorder::default();
    capture.held = Modifiers::default();
    let focus = capture.focus.clone();
    if on {
        window.on_next_frame(move |window, _| window.focus(&focus));
    }
    screen.update(cx, |_, cx| cx.notify()).ok();
}

pub(crate) fn cancel(cx: &mut App) {
    if cx.has_global::<Capture>() {
        cx.global_mut::<Capture>().row = None;
    }
}

pub(crate) fn swap_held(held: Modifiers, cx: &mut App) -> Modifiers {
    if !cx.has_global::<Capture>() {
        return held;
    }
    std::mem::replace(&mut cx.global_mut::<Capture>().held, held)
}

pub(crate) fn heard(
    heard: Heard,
    session: &Entity<Session>,
    screen: &WeakEntity<Settings>,
    cx: &mut App,
) {
    if !cx.has_global::<Capture>() {
        return;
    }
    let capture = cx.global_mut::<Capture>();
    let Some(row) = capture.row else {
        return;
    };
    let done = if heard.escape && heard.pressed && capture.recorder.is_empty() {
        capture.row = None;
        None
    } else {
        capture.recorder.key(heard.key, heard.pressed)
    };
    if let Some(keys) = done {
        capture.row = None;
        session.update(cx, |session, cx| {
            let root = session.root().to_path_buf();
            let layout = session.layout_mut();
            if let Some(binding) = layout.keybinds.get_mut(row) {
                binding.keys = Some(keys);
                selixyyap_layout::store(&root, "keybinds", &layout.keybinds);
            }
            cx.notify();
        });
    }
    screen.update(cx, |_, cx| cx.notify()).ok();
}
