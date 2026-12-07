use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_core::{chat::Profile, selixyyap_discord::activity};
use selixyyap_gpui_kit::{color, lone_emoji, metrics, only_emoji, theme};

fn custom_status(profile: &Profile) -> Option<Div> {
    let line = profile.activity.as_deref()?;
    if activity::subline(&profile.activities, Some(line))
        .name
        .is_some()
    {
        return None;
    }
    let words = div()
        .flex()
        .min_w_0()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT));
    Some(if only_emoji(line) {
        words.child(lone_emoji(line.to_owned(), metrics::PROFILE_STATUS_EMOJI))
    } else {
        words.child(line.to_owned())
    })
}

fn puff(size: f32, (left, top): (f32, f32), cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .size(px(size))
        .rounded_full()
        .border_1()
        .border_color(color(theme.line))
        .bg(color(theme.raised))
}

pub(super) fn status_bubble(profile: &Profile, left: f32, cx: &App) -> Option<Div> {
    let words = custom_status(profile)?;
    let theme = theme(cx);
    let content = div()
        .relative()
        .flex()
        .justify_center()
        .overflow_hidden()
        .px(px(metrics::SPACE_SM))
        .py(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_LG))
        .bg(color(theme.raised))
        .text_color(color(theme.text))
        .child(words);
    let puffs = [
        puff(
            metrics::PROFILE_STATUS_PUFF,
            (
                metrics::PROFILE_STATUS_PUFF_LEFT,
                metrics::PROFILE_STATUS_PUFF_TOP,
            ),
            cx,
        ),
        puff(
            metrics::PROFILE_STATUS_DOT,
            (
                metrics::PROFILE_STATUS_DOT_LEFT,
                metrics::PROFILE_STATUS_DOT_TOP,
            ),
            cx,
        ),
    ];
    Some(
        div()
            .absolute()
            .top(px(metrics::PROFILE_STATUS_TOP))
            .left(px(left))
            .min_w(px(metrics::PROFILE_STATUS_MIN_WIDTH))
            .max_w(px(metrics::PROFILE_STATUS_MAX_WIDTH))
            .rounded(px(metrics::RADIUS_LG))
            .border_1()
            .border_color(color(theme.line))
            .bg(color(theme.raised))
            .children(puffs)
            .child(content),
    )
}
