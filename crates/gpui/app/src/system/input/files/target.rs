use gpui::{
    AnyView, App, AppContext, Context, Entity, ExternalPaths, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window, div,
};
use selixyyap_gpui_kit::PasteText;

use super::FileDrops;

struct FileTarget {
    drops: Entity<FileDrops>,
    child: AnyView,
    aside: bool,
}

pub fn file_target(
    drops: &Entity<FileDrops>,
    child: AnyView,
    aside: bool,
    cx: &mut App,
) -> AnyView {
    let drops = drops.clone();
    cx.new(|_| FileTarget {
        drops,
        child,
        aside,
    })
    .into()
}

impl Render for FileTarget {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let aside = self.aside;
        let (pasting, dropping) = (self.drops.clone(), self.drops.clone());
        let target = div()
            .flex()
            .h_full()
            .capture_action(move |_: &PasteText, window, cx| {
                pasting.update(cx, |drops, cx| drops.paste(aside, window, cx));
            })
            .on_drop(move |files: &ExternalPaths, _, cx| {
                dropping.update(cx, |drops, cx| drops.dropped(aside, files.paths(), cx));
            })
            .child(self.child.clone());
        if aside {
            target.flex_none().track_focus(&self.drops.read(cx).aside)
        } else {
            target.flex_1().min_w_0()
        }
    }
}
