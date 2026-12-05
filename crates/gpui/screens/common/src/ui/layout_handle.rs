use std::path::Path;

use gpui::{App, ClickEvent, Context, Window};
use selixyyap_gpui_session::{Session, apply_motion};
use selixyyap_layout::Layout;
use serde::Serialize;

use super::Handle;

impl<S: 'static> Handle<S> {
    pub fn modify(
        &self,
        mutate: impl Fn(&mut Layout, &Path, &mut Context<'_, Session>) + Clone + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let session = self.session().clone();
        move |_, _, cx| {
            let mutate = mutate.clone();
            session.update(cx, |session, cx| {
                let root = session.root().to_path_buf();
                mutate(session.layout_mut(), &root, cx);
                apply_motion(cx, session.layout());
                cx.notify();
            });
        }
    }

    pub fn store(
        &self,
        key: &'static str,
        value: impl Serialize + Clone + 'static,
        apply: impl Fn(&mut Layout, &Path) + Clone + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        self.modify(move |layout, root, _| {
            apply(layout, root);
            selixyyap_layout::store(root, key, value.clone());
        })
    }
}
