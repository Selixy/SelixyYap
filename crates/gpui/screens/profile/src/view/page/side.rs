use std::sync::Arc;

use gpui::{
    AnyElement, Context, FontWeight, ImageSource, IntoElement, ObjectFit, ParentElement, Styled,
    StyledImage, div, img, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::{ProfileEditor as CoreProfileEditor, ProfileView},
    chat::Wishlist,
    i18n::tr,
};
use selixyyap_gpui_kit::{Tab, color, metrics, theme};

use crate::view::ProfileEditor;

const TILE: f32 = 133.;

fn widget_title(title: &str) -> String {
    match title {
        "Favorite Game" => tr("profile.full.favorite_game"),
        "Games in Rotation" => tr("profile.full.games_in_rotation"),
        "Want to Play" => tr("profile.full.want_to_play"),
        other => other,
    }
    .to_owned()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Board,
    Activity,
    Wishlist,
}

impl ProfileEditor {
    fn bar_of_tabs(&self, cx: &Context<'_, Self>) -> AnyElement {
        let labels = [
            (Pane::Board, tr("common.board")),
            (Pane::Activity, tr("common.activity")),
            (Pane::Wishlist, tr("common.wishlist")),
        ];
        div()
            .flex()
            .gap(px(metrics::SPACE_XS))
            .children(labels.into_iter().map(|(pane, label)| {
                Tab::new(("editor-tab", pane as usize), label)
                    .selected(self.pane == pane)
                    .on_click(cx.listener(move |editor, _, _, cx| {
                        editor.pane = pane;
                        cx.notify();
                    }))
            }))
            .into_any_element()
    }

    fn cards(
        &self,
        core: &CoreProfileEditor,
        view: &Arc<ProfileView>,
        chat: &ChatContext,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let card = |title: String| {
            div()
                .p(px(metrics::SPACE_MD))
                .rounded(px(metrics::RADIUS_MD))
                .bg(color(theme(cx).raised))
                .font_weight(FontWeight::MEDIUM)
                .child(title)
        };
        let list = div().flex().flex_col().gap(px(metrics::SPACE_SM));
        match self.pane {
            Pane::Board => list
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(tr("profile.full.your_widgets")),
                )
                .children(
                    view.profile
                        .widgets
                        .iter()
                        .map(|widget| card(widget_title(&widget.title))),
                )
                .into_any_element(),
            Pane::Activity => list
                .children(
                    view.profile
                        .recent
                        .iter()
                        .map(|entry| card(entry.title.clone())),
                )
                .into_any_element(),
            Pane::Wishlist => match &core.wishlist {
                Wishlist::Loaded(items) => div()
                    .flex()
                    .flex_wrap()
                    .gap(px(metrics::SPACE_MD))
                    .children(items.iter().map(|item| {
                        let art = item
                            .picture
                            .as_deref()
                            .and_then(|url| chat.pictures.get(url))
                            .map(|picture| {
                                img(ImageSource::Render(picture))
                                    .size_full()
                                    .object_fit(ObjectFit::Cover)
                            });
                        div()
                            .size(px(TILE))
                            .rounded(px(metrics::RADIUS_MD))
                            .overflow_hidden()
                            .bg(color(theme(cx).raised))
                            .children(art)
                    }))
                    .into_any_element(),
                _ => list.into_any_element(),
            },
        }
    }

    pub(in crate::view) fn side(
        &mut self,
        core: &CoreProfileEditor,
        view: &Arc<ProfileView>,
        chat: &ChatContext,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(metrics::EDITOR_SIDE_WIDTH))
            .gap(px(metrics::SPACE_MD))
            .child(self.bar_of_tabs(cx))
            .child(self.cards(core, view, chat, cx))
            .into_any_element()
    }
}
