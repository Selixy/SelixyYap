use gpui::{AnyElement, ClickEvent, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat::people::Avatar;
use selixyyap_core::{
    application::Action,
    discord::parse_server,
    i18n::{fill, tr},
    selixyyap_discord::privacy::Change,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Switch, metrics};

use crate::{
    common::{Ui, line, note, setting_label, stack},
    root::ROWS_STEP,
};

const FACE: f32 = 48.0;

struct Guild {
    id: String,
    name: String,
    icon: Option<String>,
}

fn guilds(ui: Ui<'_>) -> Vec<Guild> {
    ui.handle
        .session()
        .read(ui.cx)
        .state()
        .servers
        .iter()
        .filter_map(|server| {
            parse_server(&server.id).map(|id| Guild {
                id: id.to_owned(),
                name: server.name.clone(),
                icon: server.icon.clone(),
            })
        })
        .collect()
}

fn count(total: usize) -> String {
    let words = if total == 1 {
        tr("settings.activity.servers_one")
    } else {
        tr("settings.activity.servers_other")
    };
    fill(words, &[&total])
}

fn head(ui: Ui<'_>, total: usize, some_hidden: bool) -> AnyElement {
    let toggle_all = if some_hidden {
        tr("settings.activity.toggle_all_on")
    } else {
        tr("settings.activity.toggle_all_off")
    };
    let all: Vec<String> = guilds(ui).into_iter().map(|guild| guild.id).collect();
    let button = Button::new("share-everywhere", toggle_all)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm)
        .on_click(ui.handle.send(move || {
            let hidden = if some_hidden { Vec::new() } else { all.clone() };
            Action::ChangePrivacy(Change::ActivityHiddenIn(hidden))
        }));
    line()
        .justify_between()
        .child(
            stack()
                .gap(px(metrics::SPACE_XXS))
                .child(setting_label(ui, tr("settings.activity.servers")))
                .child(note(ui, count(total))),
        )
        .child(button)
        .into_any_element()
}

fn row(ui: Ui<'_>, guild: Guild, on: bool) -> AnyElement {
    let avatar = Avatar::new(
        SharedString::from(format!("share-face-{}", guild.id)),
        SharedString::from(guild.name.clone()),
        ui.chat.clone(),
    )
    .size(FACE)
    .picture(guild.icon.as_deref());
    let id = guild.id.clone();
    let send = ui
        .handle
        .send(move || Action::ChangePrivacy(Change::ActivityIn(id.clone(), !on)));
    let switch = Switch::new(SharedString::from(format!("share-in-{}", guild.id)), on)
        .on_toggle(move |_, window, cx| send(&ClickEvent::default(), window, cx));
    line()
        .gap(px(metrics::SPACE_SM))
        .child(avatar)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(setting_label(ui, guild.name)),
        )
        .child(switch)
        .into_any_element()
}

pub(super) fn servers_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let guilds = guilds(ui);
    if guilds.is_empty() {
        return Vec::new();
    }
    let hidden = ui
        .handle
        .session()
        .read(ui.cx)
        .state()
        .discord_privacy
        .hidden_in();
    let total = guilds.len();
    let some_hidden = guilds.iter().any(|guild| hidden.contains(&guild.id));
    let shown = ui.screen.rows_shown;
    let more = (total > shown).then(|| {
        Button::new(
            "share-more",
            fill(
                tr("settings.activity.show_more_servers"),
                &[&(total - shown)],
            ),
        )
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm)
        .on_click(ui.handle.act(|screen, _, _| screen.rows_shown += ROWS_STEP))
        .into_any_element()
    });
    let list = guilds.into_iter().take(shown).map(|guild| {
        let on = !hidden.contains(&guild.id);
        row(ui, guild, on)
    });
    let mut rows = vec![head(ui, total, some_hidden)];
    rows.extend(list);
    rows.extend(more);
    rows
}
