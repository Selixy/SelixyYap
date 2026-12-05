use std::sync::Arc;

use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement};
use selixyyap_chat::people::{Avatar, Name};
use selixyyap_core::{
    application::{ProfileEditor as CoreProfileEditor, ProfileView},
    chat::ProfilePicture,
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;
use selixyyap_gpui_side::SheetLook;
use selixyyap_profile::SHOP;

use super::tile::{row, section, tile};
use crate::view::ProfileEditor;

impl ProfileEditor {
    pub(in crate::view) fn account_sections(
        &mut self,
        core: &CoreProfileEditor,
        view: &Arc<ProfileView>,
        look: &SheetLook,
        cx: &Context<'_, Self>,
    ) -> Vec<AnyElement> {
        let profile = &view.profile;
        let style = look.cosmetics.style(profile.style.as_deref()).copied();
        let name = |size: f32| {
            Name::new("editor-name", profile.name.clone(), look.chat.clone())
                .style(style)
                .effect(true)
                .looped(true)
                .size(size)
                .weight(FontWeight::MEDIUM)
        };
        let shop = |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut gpui::App| {
            cx.open_url(SHOP);
        };
        let picture = |decorated: bool| {
            let avatar = Avatar::new("editor-avatar", profile.name.clone(), look.chat.clone())
                .size(metrics::EDITOR_AVATAR_TILE)
                .picture(profile.avatar.as_deref());
            match decorated {
                true => avatar.decoration(look.cosmetics.decoration(profile.decoration.as_deref())),
                false => avatar,
            }
        };
        let plate = tile(
            "editor-plate",
            (
                metrics::EDITOR_PANEL_WIDTH - 2. * metrics::SPACE_MD,
                metrics::EDITOR_WIDE_TILE,
            ),
            shop,
            cx,
        )
        .child(name(metrics::SMALL_TEXT_SIZE + 2.));
        let can_pick = !core.loading() && core.may_picture(ProfilePicture::Avatar);
        let avatar = tile(
            "editor-avatar-tile",
            (metrics::EDITOR_TILE, metrics::EDITOR_TILE),
            cx.listener(move |editor, _, _, cx| {
                if can_pick {
                    editor.pick(ProfilePicture::Avatar, cx);
                }
            }),
            cx,
        )
        .child(picture(false));
        let decoration = tile(
            "editor-decoration-tile",
            (metrics::EDITOR_TILE, metrics::EDITOR_TILE),
            shop,
            cx,
        )
        .child(picture(true));
        let styled = tile(
            "editor-style-tile",
            (
                metrics::EDITOR_PANEL_WIDTH - 2. * metrics::SPACE_MD,
                metrics::EDITOR_WIDE_TILE,
            ),
            shop,
            cx,
        )
        .child(name(metrics::TITLE_TEXT_SIZE));
        vec![
            section(tr("profile.styles.nameplate"), plate, cx).into_any_element(),
            section(
                tr("profile.editor.avatar_decoration"),
                row().child(avatar).child(decoration),
                cx,
            )
            .into_any_element(),
            section(tr("profile.styles.display_name_style"), styled, cx).into_any_element(),
        ]
    }
}
