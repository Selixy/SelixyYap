// Le bloc « Collection de jeux » d'une fiche : les icônes des jeux de ses widgets.
use gpui::{
    AnyElement, App, Entity, ImageSource, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, StatefulInteractiveElement, Styled, StyledImage, black, div, img, px, white,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::{Action, ProfileTab},
    chat::{Profile, ProfileGame},
    i18n::tr,
};
use selixyyap_gpui_kit::{card_block_color, color, metrics, theme};
use selixyyap_gpui_session::Session;

fn tile(game: &ProfileGame, chat: &ChatContext, more: Option<usize>) -> AnyElement {
    let art = game
        .icon
        .as_deref()
        .and_then(|url| chat.pictures.get(url))
        .map(|picture| {
            img(ImageSource::Render(picture))
                .size_full()
                .rounded(px(metrics::RADIUS_XS))
                .object_fit(ObjectFit::Cover)
        });
    let count = more.map(|more| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(metrics::RADIUS_XS))
            .bg(black().opacity(metrics::GAME_COUNT_SHADE))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(format!("+{more}"))
    });
    div()
        .relative()
        .flex_none()
        .size(px(metrics::ICON))
        .rounded(px(metrics::RADIUS_XS))
        .bg(white().opacity(metrics::GAME_TILE_WASH))
        .children(art)
        .children(count)
        .into_any_element()
}

pub fn game_collection(
    profile: &Profile,
    chat: &ChatContext,
    (size, line): (f32, f32),
    open: impl Fn(&mut App) + 'static,
    cx: &App,
) -> Option<AnyElement> {
    let mut seen = std::collections::HashSet::new();
    let games = profile
        .widgets
        .iter()
        .flat_map(|widget| &widget.games)
        .filter(|game| seen.insert(game.id.as_str()))
        .collect::<Vec<_>>();
    if games.is_empty() {
        return None;
    }
    let shown = metrics::GAME_COLLECTION_SHOWN;
    let more = games.len().saturating_sub(shown);
    let tiles = games.iter().take(shown).enumerate().map(|(index, game)| {
        let last = index + 1 == shown && more > 0;
        tile(game, chat, last.then_some(more))
    });
    let theme = theme(cx);
    Some(
        div()
            .id("account-game-collection")
            .flex()
            .items_center()
            .justify_between()
            .h(px(metrics::GAME_COLLECTION_HEIGHT))
            .px(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_SM))
            .bg(card_block_color())
            .cursor_pointer()
            .text_size(px(size))
            .line_height(px(line))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(color(theme.text))
            .on_click(move |_, _, cx| open(cx))
            .child(tr("profile.face.game_collection"))
            .child(div().flex().gap(px(metrics::SPACE_XXS)).children(tiles))
            .into_any_element(),
    )
}

pub fn card_games(
    session: &Entity<Session>,
    profile: &Profile,
    chat: &ChatContext,
    cx: &App,
) -> Option<AnyElement> {
    let session = session.clone();
    let board = move |cx: &mut App| {
        session.update(cx, |session, cx| {
            session.dispatch(Action::EnlargeProfile, cx);
            session.dispatch(Action::OpenProfileTab(ProfileTab::Board), cx);
        });
    };
    let label = (metrics::TIME_TEXT_SIZE, metrics::TINY_LINE_HEIGHT);
    game_collection(profile, chat, label, board, cx)
}
