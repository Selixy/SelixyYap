use gpui::{App, Entity, Global, KeyBinding, WeakEntity, actions};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

actions!(dialogs, [QuickSwitcher]);

const QUICK_SWITCHER: &str = "secondary-k";

struct Asked(WeakEntity<Session>);

impl Global for Asked {}

pub(super) fn bind(session: &Entity<Session>, cx: &mut App) {
    let bound = cx.has_global::<Asked>();
    cx.set_global(Asked(session.downgrade()));
    if bound {
        return;
    }
    cx.bind_keys([KeyBinding::new(QUICK_SWITCHER, QuickSwitcher, None)]);
    cx.on_action(toggle);
}

fn toggle(_: &QuickSwitcher, cx: &mut App) {
    let session = cx.global::<Asked>().0.clone();
    session
        .update(cx, |session, cx| {
            session.dispatch(Action::ToggleSwitcher, cx);
        })
        .ok();
}
