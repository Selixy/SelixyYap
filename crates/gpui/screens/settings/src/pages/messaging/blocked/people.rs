use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat::people::Avatar;
use selixyyap_core::{
    application::Action,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Glyph, Icon, metrics};

use crate::{
    common::{Ui, line, note, setting_label, stack},
    root::ROWS_STEP,
};

const FACE: f32 = 40.0;

pub(super) struct Person {
    pub id: String,
    pub name: String,
    pub username: Option<String>,
    pub avatar: Option<String>,
}

pub(super) struct Group {
    pub id: &'static str,
    pub title: &'static str,
    pub undo: &'static str,
    pub people: Vec<Person>,
}

fn count(total: usize) -> String {
    let words = if total == 1 {
        tr("settings.blocked.accounts_one")
    } else {
        tr("settings.blocked.accounts_other")
    };
    fill(words, &[&total])
}

fn head(ui: Ui<'_>, title: &'static str, total: usize) -> AnyElement {
    let icon = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(FACE))
        .rounded(px(FACE))
        .bg(ui.ink(|theme| theme.sunken))
        .child(
            Glyph::new(Icon::EyeOff)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.secondary)),
        );
    line()
        .gap(px(metrics::SPACE_SM))
        .child(icon)
        .child(
            stack()
                .gap(px(0.))
                .child(setting_label(ui, title))
                .child(note(ui, count(total))),
        )
        .px(px(metrics::SPACE_MD))
        .py(px(metrics::SPACE_MD))
        .bg(ui.ink(|theme| theme.hover))
        .into_any_element()
}

fn row(
    ui: Ui<'_>,
    group: (&'static str, &'static str),
    person: Person,
    press: impl Fn(String) -> Action + 'static,
) -> AnyElement {
    let (id, undo) = group;
    let avatar = Avatar::new(
        SharedString::from(format!("{id}-face-{}", person.id)),
        SharedString::from(person.name.clone()),
        ui.chat.clone(),
    )
    .size(FACE)
    .picture(person.avatar.as_deref());
    let target = person.id.clone();
    let button = Button::new(SharedString::from(format!("{id}-undo-{}", person.id)), undo)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Md)
        .on_click(ui.handle.send(move || press(target.clone())));
    let names = stack()
        .flex_1()
        .min_w_0()
        .gap(px(0.))
        .child(setting_label(ui, person.name))
        .children(person.username.map(|username| note(ui, username)));
    line()
        .gap(px(metrics::SPACE_SM))
        .child(avatar)
        .child(names)
        .child(button)
        .px(px(metrics::SPACE_MD))
        .py(px(metrics::SPACE_MD))
        .into_any_element()
}

pub(super) fn group(
    ui: Ui<'_>,
    group: Group,
    press: impl Fn(String) -> Action + Clone + 'static,
) -> AnyElement {
    let total = group.people.len();
    let shown = ui.screen.rows_shown;
    let more = (total > shown).then(|| {
        Button::new(
            SharedString::from(format!("{}-more", group.id)),
            fill(tr("settings.blocked.see_more"), &[&(total - shown)]),
        )
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm)
        .on_click(ui.handle.act(|screen, _, _| screen.rows_shown += ROWS_STEP))
    });
    let rows = group
        .people
        .into_iter()
        .take(shown)
        .map(|person| row(ui, (group.id, group.undo), person, press.clone()));
    stack()
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.raised))
        .child(head(ui, group.title, total))
        .children(rows)
        .children(more)
        .into_any_element()
}
