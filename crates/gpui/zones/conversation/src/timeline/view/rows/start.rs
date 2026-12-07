use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::i18n::{self, tr};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use super::{Scene, guild::server_intro};
use crate::timeline::model::Intro;

const FACE: f32 = 80.0;
const CIRCLE: f32 = 64.0;
const CIRCLE_ICON: f32 = 32.0;
const TITLE_SIZE: f32 = 32.0;
const TITLE_LINE: f32 = 40.0;

fn face(intro: &Intro, ctx: &ChatContext, cx: &App) -> AnyElement {
    if intro.direct {
        return Avatar::new("start-avatar", intro.name.clone(), ctx.clone())
            .size(FACE)
            .picture(intro.avatar.as_deref())
            .into_any_element();
    }
    let theme = theme(cx);
    let icon = intro.icon.unwrap_or(Icon::Hash);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(CIRCLE))
        .rounded_full()
        .bg(color(theme.raised))
        .child(Glyph::new(icon).size(CIRCLE_ICON).color(color(theme.secondary)))
        .into_any_element()
}

fn title(intro: &Intro) -> String {
    if intro.direct || intro.thread || intro.bridged {
        intro.name.clone()
    } else {
        i18n::fill(tr("timeline.view.welcome_to_3"), &[&intro.name])
    }
}

fn sentence(intro: &Intro, empty: bool) -> String {
    if let Some(network) = intro.unavailable {
        let key = tr("timeline.view.earlier_history_unavailable_on_this_devi");
        return i18n::fill(key, &[&network.label()]);
    }
    if empty && intro.bridged {
        return tr("timeline.view.history_not_available_only_new_messages").to_owned();
    }
    let key = match (intro.direct, intro.thread, empty) {
        (true, _, _) => tr("timeline.view.this_is_the_beginning_of_your_messages_w"),
        (false, true, true) => tr("timeline.view.this_is_the_start_of_the_thread_no_messa"),
        (false, true, false) => tr("common.this_is_the_start_of_the_thread"),
        (false, false, true) => tr("timeline.view.this_is_the_start_of_no_messages_here_ye"),
        (false, false, false) => tr("timeline.view.this_is_the_start_of_the_channel"),
    };
    i18n::fill(key, &[&intro.name])
}

pub(in crate::timeline::view) fn start(scene: &Scene, empty: bool, cx: &App) -> AnyElement {
    let intro = &scene.marks.intro;
    if let Some(name) = intro.guild.as_deref() {
        return server_intro(name, cx);
    }
    let theme = theme(cx);
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_XS))
        .p(px(metrics::MESSAGE_MARGIN))
        .child(face(intro, &scene.ctx, cx))
        .child(
            div()
                .text_size(px(TITLE_SIZE))
                .line_height(px(TITLE_LINE))
                .font_weight(FontWeight::BOLD)
                .text_color(color(theme.text))
                .child(title(intro)),
        )
        .children(intro.owner.as_deref().map(|owner| {
            div()
                .text_color(color(theme.secondary))
                .child(i18n::started_by(owner))
        }))
        .child(
            div()
                .text_color(color(theme.secondary))
                .child(sentence(intro, empty)),
        )
        .into_any_element()
}
