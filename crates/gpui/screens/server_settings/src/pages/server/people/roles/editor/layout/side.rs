use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};
use selixyyap_core::{
    application::{RoleInput, RolesPage},
    chat::RoleDetail,
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, Scrollbar, Scroller, metrics, pressed_wash};
use selixyyap_server_settings::role_colour;

use crate::common::{Ui, line};
use crate::pages::server::people::roles::send_role;

fn head(ui: Ui<'_>, may_create: bool) -> AnyElement {
    let ink = ui.ink(|theme| theme.text);
    let back = line()
        .id("roles-back")
        .w_auto()
        .gap(px(metrics::SPACE_XS))
        .cursor_pointer()
        .on_click(send_role(ui, RoleInput::Open(None)))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(metrics::ICON))
                .child(
                    Glyph::new(Icon::ArrowLeft)
                        .size(metrics::ICON_SMALL)
                        .color(ink),
                ),
        )
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::LINE_HEIGHT))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(ink)
                .child(tr("common.back")),
        );
    let create = may_create.then(|| {
        div()
            .id("roles-side-create")
            .cursor_pointer()
            .on_click(send_role(ui, RoleInput::Create))
            .child(
                Glyph::new(Icon::Plus)
                    .size(metrics::ICON_MEDIUM)
                    .color(ink),
            )
    });
    line()
        .justify_between()
        .pl(px(metrics::ROLE_SIDE_HEAD_INSET))
        .pr(px(metrics::SPACE_MD))
        .child(back)
        .children(create)
        .into_any_element()
}

fn row(ui: Ui<'_>, role: &RoleDetail, chosen: bool) -> AnyElement {
    let dot = div()
        .flex_none()
        .size(px(metrics::ROLE_DOT))
        .rounded_full()
        .bg(gpui::rgb(role_colour(role.color)));
    let name = div()
        .min_w_0()
        .truncate()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.text))
        .child(role.name.clone());
    let ground = if chosen {
        pressed_wash()
    } else {
        gpui::transparent_black()
    };
    let hover = ui.ink(|theme| theme.hover);
    line()
        .id(gpui::ElementId::Name(format!("roles-side-{}", role.id).into()))
        .h(px(metrics::ROLE_SIDE_ROW_HEIGHT))
        .flex_none()
        .px(px(metrics::SPACE_SM))
        .gap(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ground)
        .cursor_pointer()
        .when(!chosen, |row| row.hover(move |style| style.bg(hover)))
        .on_click(send_role(ui, RoleInput::Open(Some(role.id.clone()))))
        .child(dot)
        .child(name)
        .into_any_element()
}

pub(super) fn roles_side(
    ui: Ui<'_>,
    page: &RolesPage,
    open: &str,
    may_create: bool,
) -> AnyElement {
    let roles = page
        .order
        .iter()
        .filter_map(|id| page.role(id))
        .chain(page.everyone())
        .map(|role| row(ui, role, role.id == open));
    let list = Scroller::new("roles-side")
        .bar(Scrollbar::ThinFade)
        .flex_1()
        .pt(px(metrics::ROLE_SIDE_LIST_TOP))
        .pl(px(metrics::ROLE_SIDE_ROW_INSET))
        .pr(px(metrics::ROLE_SIDE_HEAD_INSET))
        .pb(px(metrics::SPACE_LG))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XXS))
                .children(roles),
        );
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(metrics::ROLE_SIDE_WIDTH))
        .h_full()
        .pt(px(metrics::LAYER_TOP))
        .border_r_1()
        .border_color(ui.ink(|theme| theme.border_normal))
        .child(head(ui, may_create))
        .child(list)
        .into_any_element()
}
