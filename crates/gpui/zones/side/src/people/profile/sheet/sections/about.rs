use gpui::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::{application::ProfileView, i18n::tr};
use selixyyap_gpui_kit::{Spinner, color, metrics, theme};

pub fn titled(title: impl Into<SharedString>, large: bool, cx: &App) -> Div {
    let weight = if large {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    div().flex().flex_col().gap(px(metrics::SPACE_XS)).child(
        div()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .font_weight(weight)
            .text_color(color(theme(cx).text))
            .child(title.into()),
    )
}

fn small(text: String, cx: &App) -> Div {
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme(cx).secondary))
        .child(text)
}

pub fn progress(view: &ProfileView, cx: &App) -> Option<Div> {
    if view.loading {
        let words = small(tr("profile.look.loading_the_profile").to_owned(), cx);
        return Some(
            div()
                .flex()
                .items_center()
                .gap(px(metrics::SPACE_XS))
                .child(Spinner::new("profile-loading"))
                .child(words),
        );
    }
    view.note.clone().map(|note| small(note, cx))
}

pub fn last_seen(view: &ProfileView, cx: &App) -> Option<Div> {
    let seen = &view.profile.last_seen;
    (!seen.is_empty())
        .then(|| titled(tr("profile.body.last_seen"), view.large, cx).child(small(seen.clone(), cx)))
}

pub fn member_since(view: &ProfileView, cx: &App) -> Option<Div> {
    let profile = &view.profile;
    if profile.created.is_none() && profile.joined.is_none() {
        return None;
    }
    let joined = profile.joined.as_ref().map(|joined| {
        let server = [profile.server_name.as_str(), joined.as_str()];
        let parts: Vec<&str> = server.into_iter().filter(|part| !part.is_empty()).collect();
        small(parts.join(" \u{2022} "), cx)
    });
    Some(
        titled(tr("common.member_since"), view.large, cx)
            .children(
                profile
                    .created
                    .clone()
                    .map(|created| small(created, cx).text_color(color(theme(cx).text))),
            )
            .children(joined),
    )
}
