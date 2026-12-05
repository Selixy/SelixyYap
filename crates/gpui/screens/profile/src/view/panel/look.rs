use std::sync::Arc;

use gpui::{
    AnyElement, Context, IntoElement, ObjectFit, ParentElement, StatefulInteractiveElement, Styled,
    StyledImage, div, img, linear_color_stop, linear_gradient, px,
};
use selixyyap_core::{
    application::{Action, ProfileEditor as CoreProfileEditor, ProfileText, ProfileView},
    chat::ProfilePicture,
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, rgb_color, theme};
use selixyyap_gpui_side::SheetLook;
use selixyyap_profile::{SHOP, SWATCHES};

use super::tile::{row, section, tile};
use crate::{common::swatch, view::ProfileEditor};

impl ProfileEditor {
    pub(in crate::view) fn look_sections(
        &mut self,
        core: &CoreProfileEditor,
        view: &Arc<ProfileView>,
        look: &SheetLook,
        cx: &Context<'_, Self>,
    ) -> Vec<AnyElement> {
        let profile = &view.profile;
        let square = (metrics::EDITOR_TILE, metrics::EDITOR_TILE);
        let [top, bottom] = profile.theme.unwrap_or([0, 0]);
        let shop = |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut gpui::App| {
            cx.open_url(SHOP);
        };
        let theme_tile = tile("editor-theme-tile", square, shop, cx).bg(linear_gradient(
            180.,
            linear_color_stop(rgb_color(top), 0.),
            linear_color_stop(rgb_color(bottom), 1.),
        ));
        let can_pick = !core.loading() && core.may_picture(ProfilePicture::Banner);
        let art = profile
            .banner
            .as_deref()
            .and_then(|url| look.chat.pictures.get(url))
            .map(|picture| {
                img(gpui::ImageSource::Render(picture))
                    .size_full()
                    .object_fit(ObjectFit::Cover)
            });
        let banner_tile = tile(
            "editor-banner-tile",
            square,
            cx.listener(move |editor, _, _, cx| {
                if can_pick {
                    editor.pick(ProfilePicture::Banner, cx);
                }
            }),
            cx,
        )
        .children(art);
        let hex = |field| {
            self.fields
                .of(field)
                .map(|input| div().w(px(metrics::EDITOR_TILE)).child(input))
        };
        let hexes = row()
            .children(hex(ProfileText::ThemeTop))
            .children(hex(ProfileText::ThemeBottom));
        let swatches = SWATCHES.iter().enumerate().map(|(index, &rgb)| {
            let code = format!("#{rgb:06x}");
            let chosen = core.colour == code;
            swatch(("swatch", index), rgb_color(rgb), chosen, cx).on_click(cx.listener(
                move |editor, _, _, cx| {
                    let action = Action::WriteProfile {
                        field: ProfileText::Colour,
                        text: code.clone(),
                    };
                    editor.send(action, cx);
                },
            ))
        });
        let colours = div()
            .flex()
            .flex_wrap()
            .gap(px(metrics::SPACE_XXS))
            .children(swatches);
        let add = |id| {
            tile(id, square, shop, cx).child(
                Glyph::new(Icon::Plus)
                    .size(metrics::ICON)
                    .color(color(theme(cx).text)),
            )
        };
        vec![
            section(
                tr("profile.styles.theme_banner"),
                div()
                    .flex()
                    .flex_col()
                    .gap(px(metrics::SPACE_XS))
                    .child(row().child(theme_tile).child(banner_tile))
                    .child(hexes)
                    .child(colours),
                cx,
            )
            .into_any_element(),
            section(
                tr("profile.editor.effect_frame"),
                row()
                    .child(add("editor-effect-tile"))
                    .child(add("editor-frame-tile")),
                cx,
            )
            .into_any_element(),
        ]
    }
}
