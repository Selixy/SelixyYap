use gpui::{Context, ElementId, Entity, IntoElement, ParentElement};
use selixyyap_core::{
    application::{ChannelAsk, ChannelDialog},
    chat::ChannelKind,
    i18n::tr,
};
use selixyyap_dialogs::channel_words;
use selixyyap_gpui_kit::{ButtonKind, Icon, Switch};
use selixyyap_gpui_session::Session;

use super::Channel;
use crate::common::{
    FieldShape, Host, Radio, Sheet, clicked, closing, confirming, field, label, labeled, note,
    problem, stack,
};

pub(super) fn named(session: &Entity<Session>, cx: &mut Context<'_, Host<Channel>>) -> Channel {
    let asked = session.read(cx).app().state.channel_dialog.clone();
    let initial = asked
        .as_ref()
        .and_then(|asked| asked.settings.as_ref())
        .map_or_else(String::new, |settings| settings.name.clone());
    let placeholder = asked
        .as_ref()
        .and_then(|asked| channel_words(asked).field)
        .map_or_else(
            || tr("server_dialogs.new_channel"),
            |(_, placeholder)| placeholder,
        );
    Channel {
        name: field(
            (placeholder, FieldShape::Line),
            &initial,
            |_: &mut Channel, _| None,
            cx,
        ),
        kind: asked.as_ref().map_or(ChannelKind::Text, |asked| asked.kind),
        private: false,
        named: asked.is_some_and(|asked| !matches!(asked.ask, ChannelAsk::Delete(_))),
    }
}

fn kind_option(shown: &Channel, kind: ChannelKind, cx: &Context<'_, Host<Channel>>) -> Radio {
    let (id, icon, title, detail) = match kind {
        ChannelKind::Voice => (
            "channel-kind-voice",
            Icon::Volume2,
            tr("server_dialogs.voice"),
            tr("server_dialogs.voice_channel_detail"),
        ),
        ChannelKind::Forum => (
            "channel-kind-forum",
            Icon::MessageSquareText,
            tr("server_dialogs.forum"),
            tr("server_dialogs.forum_channel_detail"),
        ),
        ChannelKind::Announcement => (
            "channel-kind-announcement",
            Icon::Megaphone,
            tr("server_dialogs.announcement"),
            tr("server_dialogs.announcement_channel_detail"),
        ),
        ChannelKind::Text | ChannelKind::Category => (
            "channel-kind-text",
            Icon::Hash,
            tr("server_dialogs.text"),
            tr("server_dialogs.text_channel_detail"),
        ),
    };
    let pick = clicked(
        move |shown: &mut Channel| {
            shown.kind = kind;
            None
        },
        cx,
    );
    Radio::new(id, icon, title, detail)
        .on(shown.kind == kind)
        .on_click(pick)
}

fn kinds(shown: &Channel, community: bool, cx: &Context<'_, Host<Channel>>) -> impl IntoElement {
    let announcement = community.then(|| kind_option(shown, ChannelKind::Announcement, cx));
    stack()
        .child(label(tr("server_dialogs.channel_type")))
        .child(kind_option(shown, ChannelKind::Text, cx))
        .child(kind_option(shown, ChannelKind::Voice, cx))
        .child(kind_option(shown, ChannelKind::Forum, cx))
        .children(announcement)
}

fn private_row(
    shown: &Channel,
    category: bool,
    cx: &Context<'_, Host<Channel>>,
) -> impl IntoElement {
    let toggled = cx.listener(|host: &mut Host<Channel>, on: &bool, _, cx| {
        if let Some(shown) = host.shown() {
            shown.private = *on;
        }
        cx.notify();
    });
    let (title, detail) = if category {
        (
            tr("channel_settings.private_category"),
            tr("server_dialogs.private_detail"),
        )
    } else {
        (
            tr("channel_settings.private_channel"),
            tr("server_dialogs.private_detail"),
        )
    };
    stack()
        .child(Switch::new(ElementId::from("channel-private"), shown.private).on_toggle(toggled))
        .child(label(title))
        .child(note(detail, cx))
}

pub(super) fn body(
    shown: &Channel,
    asked: &ChannelDialog,
    cx: &Context<'_, Host<Channel>>,
) -> Sheet {
    let words = channel_words(asked);
    let kinds = words
        .choosing_kind
        .then(|| kinds(shown, asked.community, cx));
    let category = asked.kind == ChannelKind::Category;
    let private =
        matches!(asked.ask, ChannelAsk::Create { .. }).then(|| private_row(shown, category, cx));
    let kind = if words.deleting {
        ButtonKind::Danger
    } else {
        ButtonKind::Primary
    };
    let name = words
        .field
        .map(|(label, _)| labeled(label, shown.name.clone()));
    let sheet = Sheet::new("channel").title(words.title);
    let sheet = if words.detail.is_empty() {
        sheet
    } else {
        sheet.subtitle(words.detail)
    };
    sheet
        .children(kinds)
        .children(name)
        .children(private)
        .children(asked.error.clone().map(|error| problem(error, cx)))
        .footer(closing(tr("common.cancel"), cx))
        .footer(confirming(words.confirm, kind, !asked.saving, cx))
}
