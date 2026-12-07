use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};
use selixyyap_core::{
    application::{Action, UserSettingsPage},
    i18n::{language, tr},
};
use selixyyap_gpui_kit::link_text_color;
use selixyyap_gpui_session::Session;

fn article(locale: &str) -> String {
    let locale = locale.to_ascii_lowercase();
    format!("https://support.discord.com/hc/{locale}/articles/22045487931799")
}

fn link(
    id: &'static str,
    words: &'static str,
    press: impl Fn(&mut App) + 'static,
    cx: &App,
) -> AnyElement {
    div()
        .id(id)
        .cursor_pointer()
        .text_color(link_text_color(cx))
        .hover(Styled::underline)
        .on_click(move |_, _, cx| press(cx))
        .child(tr(words))
        .into_any_element()
}

pub(super) fn privacy_link(session: &Entity<Session>, cx: &App) -> AnyElement {
    let session = session.clone();
    let press = move |cx: &mut App| {
        let page = Some(UserSettingsPage::ActivityPrivacy);
        session.update(cx, |session, cx| {
            session.dispatch(Action::ShowUserSettingsPage(page), cx);
        });
    };
    link("activity-privacy", "members.activity_privacy", press, cx)
}

pub(super) fn learn_more_link(cx: &App) -> AnyElement {
    let press = |cx: &mut App| cx.open_url(&article(language().code()));
    link("activity-learn-more", "members.learn_more", press, cx)
}

#[cfg(test)]
mod tests {
    use super::article;

    #[test]
    fn learning_more_opens_discords_article_in_the_windows_language() {
        assert_eq!(
            article("fr"),
            "https://support.discord.com/hc/fr/articles/22045487931799"
        );
        assert_eq!(
            article("en-US"),
            "https://support.discord.com/hc/en-us/articles/22045487931799"
        );
    }
}
