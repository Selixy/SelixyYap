use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, PictureEdit},
    chat::ServerPicture,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Glyph, Icon, metrics};

use super::typing::submit_emoji;
use crate::{
    common::{Ui, button, entry, group, line, note, picked, picture, stack},
    pages::server::people::roles::{EMOJI, Edit},
};

const BOX: f32 = 64.0;
const SHOWN: f32 = 48.0;
const FIELD: f32 = 110.0;
const EMOJI_SIZE: f32 = 36.0;

fn shown(ui: Ui<'_>, edit: &Edit<'_>, emoji: Option<&str>) -> AnyElement {
    let frame = (SHOWN, SHOWN, metrics::RADIUS_XS);
    match &edit.draft.icon {
        PictureEdit::New(new) => return picked(ui, &new.preview, frame),
        PictureEdit::Keep if edit.role.icon.is_some() => {
            return picture(ui, edit.role.icon.as_deref(), frame, None);
        }
        _ => {}
    }
    match emoji {
        Some(emoji) => div()
            .text_size(px(EMOJI_SIZE))
            .child(emoji.to_owned())
            .into_any_element(),
        None => Glyph::new(Icon::Image)
            .size(metrics::ICON)
            .color(ui.ink(|theme| theme.muted))
            .into_any_element(),
    }
}

fn side(ui: Ui<'_>, edit: &Edit<'_>, has_icon: bool) -> AnyElement {
    let reading = edit.core.reading.is_some();
    let unlocked = edit.page.original.role_icons;
    let usable = edit.editable && edit.page.icon_editable(edit.rules);
    let kind = ServerPicture::RoleIcon;
    let choose = button(
        "role-icon-choose",
        tr("server_settings.editor.choose_image"),
        ButtonKind::Secondary,
        (usable && !reading).then(|| ui.handle.act(move |screen, _, cx| screen.pick(kind, cx))),
    );
    let remove = has_icon.then(|| {
        button(
            "role-icon-remove",
            tr("common.remove_icon"),
            ButtonKind::Secondary,
            usable.then(|| ui.handle.send(move || Action::RemoveServerPicture(kind))),
        )
    });
    let typed = !ui.screen.local.emoji.is_empty();
    let use_emoji = button(
        "role-emoji-use",
        tr("server_settings.editor.use_emoji"),
        ButtonKind::Secondary,
        (usable && typed).then(|| ui.handle.act(|screen, _, cx| submit_emoji(screen, "", cx))),
    );
    stack()
        .children((!unlocked).then(|| note(ui, tr("server_settings.editor.unlocks_at_level_2"))))
        .children(reading.then(|| note(ui, tr("common.reading_the_picture"))))
        .child(line().child(choose).children(remove))
        .child(
            line()
                .child(div().w(px(FIELD)).child(entry(ui, (EMOJI, ""), "", usable)))
                .child(use_emoji),
        )
        .into_any_element()
}

pub(super) fn role_icon(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let kept = matches!(edit.draft.icon, PictureEdit::Keep);
    let emoji = edit
        .draft
        .emoji
        .as_deref()
        .or(kept.then_some(edit.role.unicode_emoji.as_deref()).flatten());
    let has_icon = match &edit.draft.icon {
        PictureEdit::New(_) => true,
        PictureEdit::Keep => edit.role.icon.is_some() || emoji.is_some(),
        PictureEdit::Reset => emoji.is_some(),
    };
    let face = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(BOX))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.sunken))
        .child(shown(ui, edit, emoji));
    let row = line().child(face).child(side(ui, edit, has_icon));
    group(
        ui,
        tr("server_settings.editor.role_icon"),
        Some(tr("server_settings.editor.upload_an_image_under_256_kb_or_use_an_e").into()),
        row,
    )
}
