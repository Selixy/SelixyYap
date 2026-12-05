use gpui::{AnyElement, IntoElement, ParentElement, Styled, px};
use selixyyap_core::{
    application::{ChannelSection, ChannelSettingsScreen},
    chat::ChannelKind,
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use super::{
    list::overwrite_list,
    notice::{private_switch, sync_notice},
    rows::permission_rows,
};
use crate::common::{Ui, heading, intro, line, page, title};

pub(crate) fn permissions_page(ui: Ui<'_>, core: &ChannelSettingsScreen) -> AnyElement {
    let category = core.kind == ChannelKind::Category;
    let may_edit = ui
        .app
        .channel_sections(&core.room)
        .contains(&ChannelSection::Permissions);
    let ready = may_edit && !core.saving;
    let (head, about) = if category {
        (
            tr("channel_settings.category_settings"),
            tr("channel_settings.use_permissions_to_customize_who_can_do"),
        )
    } else {
        (
            tr("channel_settings.channel_permissions"),
            tr("channel_settings.use_permissions_to_customize_who_can_do_2"),
        )
    };
    let notice = sync_notice(ui, core, ready).filter(|_| !category);
    page()
        .flex_1()
        .min_h_0()
        .child(title(ui, head))
        .child(intro(ui, about))
        .children(notice)
        .child(private_switch(ui, core, ready))
        .child(heading(ui, tr("channel_settings.advanced_permissions")))
        .child(
            line()
                .flex_1()
                .min_h_0()
                .items_start()
                .gap(px(metrics::SPACE_MD))
                .child(overwrite_list(ui, core, ready))
                .child(permission_rows(ui, core, ready)),
        )
        .into_any_element()
}
