use std::sync::Arc;

use gpui::{
    AnyElement, App, ClickEvent, Div, InteractiveElement, ParentElement, Stateful, Styled, Window,
    div, px,
};
use selixyyap_chat::{
    ChatContext,
    text::{Look, RichText},
};
use selixyyap_core::{
    application::{AppState, ProfileView},
    i18n::tr,
};
use selixyyap_profile::frame_overflow;
use selixyyap_gpui_kit::{
    Button, ButtonKind, ButtonSize, Panel, Scroller, color, metrics, sheet_ground, theme,
};

use super::{
    ProfilePanel,
    cosmetic::{SHEET, effect_overlay, inset, wrap},
    sheet::{
        HeaderShape, activities, identity, last_seen, member_since, mutuals, progress, roles, top,
    },
};

mod buttons;
mod look;

pub use buttons::banner_buttons;
pub use look::SheetLook;

const WIDTH: f32 = 320.;
const CARD: f32 = WIDTH - 2. * metrics::SPACE_XS;

pub fn full_profile(
    id: &'static str,
    open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let button = Button::new(id, tr("profile.view_full_profile"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Lg)
        .on_click(open)
        .w_full();
    div().flex_none().p(px(metrics::SPACE_MD)).child(button)
}

impl ProfilePanel {
    pub fn sheet(
        &mut self,
        view: &Arc<ProfileView>,
        look: &SheetLook,
        games: Option<AnyElement>,
        cx: &App,
    ) -> Div {
        let profile = &view.profile;
        let bio = self.bio(view).map(|body| {
            let style = Look {
                size: metrics::SMALL_TEXT_SIZE,
                line_height: metrics::SMALL_LINE_HEIGHT,
                ink: color(theme(cx).text),
            };
            RichText::new("profile-bio", body, look.chat.clone(), style)
        });
        let since = look.dated.then(|| member_since(view, cx)).flatten();
        let played = activities(profile, &look.chat, cx);
        let cards = (games.is_some() || !played.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XS))
                .children(games)
                .children(played)
        });
        let body = div()
            .flex()
            .flex_col()
            .gap(px(metrics::PROFILE_SECTION_GAP))
            .px(px(metrics::SPACE_MD))
            .pt(px(metrics::SPACE_XS))
            .pb(px(metrics::SPACE_MD))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(metrics::SPACE_XS))
                    .child(identity(profile, look, cx))
                    .children(mutuals(profile, look, cx)),
            )
            .children(progress(view, cx))
            .children(bio)
            .children(last_seen(view, cx))
            .children(since)
            .children(cards)
            .children(roles(profile, cx));
        div()
            .flex()
            .flex_col()
            .w_full()
            .child(top(profile, look, HeaderShape::PANEL, cx))
            .child(body)
    }

    pub fn effect(&mut self, view: &Arc<ProfileView>, look: &SheetLook) -> Option<Stateful<Div>> {
        effect_overlay(&mut self.run, view, look)
    }

    pub fn panel(
        &mut self,
        view: &Arc<ProfileView>,
        state: &AppState,
        (silent, footer, buttons, games): (bool, Div, Div, Option<AnyElement>),
        room: f32,
        chat: ChatContext,
        cx: &App,
    ) -> Panel {
        let ground = match view.profile.theme {
            Some(_) => color(theme(cx).sidebar),
            None => color(sheet_ground(cx)),
        };
        let look = SheetLook::of(state, view, chat, ground, true, silent);
        let effect = self.effect(view, &look);
        let sheet = self.sheet(view, &look, games, cx);
        let body = div()
            .relative()
            .group(SHEET)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(Scroller::new("profile").child(sheet))
            .children(effect)
            .child(buttons);
        let inner = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(body)
            .child(footer);
        let card = if view.profile.theme.is_some() {
            wrap(&view.profile, inner, cx).flex_1().min_h_0()
        } else {
            inner.rounded(px(metrics::RADIUS_SM)).bg(ground)
        };
        let side = look
            .cosmetics
            .frame(view.profile.frame.as_deref())
            .map_or(0., |frame| frame_overflow(frame, CARD).side);
        let card = inset(&look, &view.profile, card.flex_1().min_h_0(), CARD, room);
        Panel::new(WIDTH + 2. * side)
            .p(px(metrics::SPACE_XS))
            .child(card)
    }
}
