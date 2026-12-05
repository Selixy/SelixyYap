use gpui::{AnyElement, Context, ElementId, IntoElement, ParentElement};
use selixyyap_core::{
    application::{Action, AppState, NewPost as Post},
    i18n::tr,
};
use selixyyap_gpui_kit::{Button, ButtonKind, Icon};

use super::NewPost;
use crate::common::{Host, attached, pick_files, stack};

pub(super) fn attachments(
    post: &Post,
    state: &AppState,
    cx: &Context<'_, Host<NewPost>>,
) -> AnyElement {
    let posting = post.posting;
    let files = state.staged().iter().enumerate().map(|(index, staged)| {
        let removed = move |_: &mut NewPost| Some(Action::Unstage(index));
        let id = ElementId::from(("post-file", index));
        attached(id, &staged.path, (!posting).then_some(removed), cx)
    });
    let add = (state.can_attach() && !posting).then(|| {
        Button::new("post-attach", tr("common.attach_files"))
            .kind(ButtonKind::Secondary)
            .icon(Icon::CirclePlus)
            .on_click(cx.listener(|_, _, _, cx| {
                pick_files(tr("common.attach_files"), Action::Stage, cx);
            }))
    });
    stack().children(files).children(add).into_any_element()
}
