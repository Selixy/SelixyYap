use gpui::{App, Window};
use selixyyap_settings::set_volume;

use crate::common::Ui;

pub(super) fn on_volume(
    ui: Ui<'_>,
    input: bool,
) -> impl Fn(u32, bool, &mut Window, &mut App) + 'static {
    let session = ui.handle.session().clone();
    move |value, done, _, cx| {
        session.update(cx, |session, cx| {
            let (key, kept) = set_volume(&mut session.layout_mut().voice, input, value);
            if done && !session.offline() {
                selixyyap_layout::store(session.root(), key, kept);
            }
            cx.notify();
        });
    }
}
