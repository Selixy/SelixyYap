use gpui::{AnyElement, Context, ElementId, Entity, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, NewPost as Post, POST_TAGS},
    i18n::tr,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, metrics};
use selixyyap_gpui_session::Session;

use super::NewPost;
use crate::common::{Host, clicked, labeled, note, stack};

pub(super) fn tags(
    post: &Post,
    session: &Entity<Session>,
    cx: &Context<'_, Host<NewPost>>,
) -> Option<AnyElement> {
    let app = session.read(cx).app();
    let offered = app.post_tags(&post.room);
    if offered.is_empty() {
        return None;
    }
    let required = app
        .forum_info(&post.room)
        .is_some_and(|info| info.require_tag);
    let label = if required {
        tr("forum.tags_required")
    } else {
        tr("forum.tags")
    };
    let chips = offered.into_iter().enumerate().map(|(index, tag)| {
        let chosen = post.tags.contains(&tag.id);
        let kind = if chosen {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        let enabled = !post.posting && (chosen || post.tags.len() < POST_TAGS);
        let id = tag.id.clone();
        let toggled = move |_: &mut NewPost| Some(Action::TogglePostTag(id.clone()));
        Button::new(ElementId::from(("post-tag", index)), tag.name)
            .kind(kind)
            .size(ButtonSize::Sm)
            .disabled(!enabled)
            .on_click(clicked(toggled, cx))
    });
    let chips = div()
        .flex()
        .flex_wrap()
        .gap(px(metrics::SPACE_XXS))
        .children(chips);
    let part = stack()
        .child(note(tr("forum.select_up_to_5_tags"), cx))
        .child(chips);
    Some(labeled(label, part).into_any_element())
}
