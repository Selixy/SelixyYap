use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{ChannelSection, ChannelSettingsScreen},
    chat::ChannelKind,
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use super::{
    list::overwrite_list,
    notice::sync_notice,
    private::private_switch,
    rows::permission_rows,
};
use crate::common::{Ui, intro, line, rule, stack, title};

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
    let head = stack()
        .gap_0()
        .child(title(ui, head))
        .child(intro(ui, about).font_weight(FontWeight::NORMAL));
    let columns = line()
        .items_start()
        .mt(px(metrics::SPACE_LG))
        .gap(px(metrics::PERMISSION_COLUMN_GAP))
        .child(overwrite_list(ui, core, ready))
        .child(permission_rows(ui, core, ready));
    stack()
        .gap(px(metrics::SPACE_MD))
        .child(head)
        .children(notice)
        .child(private_switch(ui, core, ready))
        .child(
            div()
                .w_full()
                .mt(px(metrics::SPACE_LG))
                .mb(px(metrics::SPACE_MD))
                .child(rule()),
        )
        .child(
            stack()
                .gap_0()
                .child(title(ui, tr("channel_settings.advanced_permissions")))
                .child(columns),
        )
        .into_any_element()
}
