use gpui::{
    AnyElement, AppContext, Context, Corners, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Render, Stateful, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_chat::{
    ChatContext, Surface,
    people::{Avatar, Name, PlateLook, plate, plate_color, rich},
};
use selixyyap_core::{application::Action, chat::NameStyle};
use selixyyap_gpui_call::{PopupHost, Popups, VoiceDock, dock_height, observe_prefs, popup_layer};
use selixyyap_gpui_kit::{Level, RichText, Separator, Theme, color, framed_ground, metrics, theme};
use selixyyap_gpui_session::Session;

use super::account::{Account, account};
use crate::common::{PANEL_HEIGHT, PANEL_SPACING, dispatch, panel_width};
use crate::resize::Width;

const INSET: f32 = metrics::SPACE_SM;
const CARD_HEIGHT: f32 = PANEL_HEIGHT;

pub struct AccountPanel {
    pub(super) session: Entity<Session>,
    dock: Entity<VoiceDock>,
    popups: Popups,
    hovered: bool,
}

impl PopupHost for AccountPanel {
    fn popups(&mut self) -> &mut Popups {
        &mut self.popups
    }
}

fn title(
    shown: &Account,
    style: Option<NameStyle>,
    (chat, hovered): (&ChatContext, bool),
) -> AnyElement {
    match style {
        Some(style) => Name::new("account-name", shown.name.clone(), chat.clone())
            .style(Some(style))
            .effect(true)
            .hovered(hovered)
            .looped(true)
            .into_any_element(),
        None => div()
            .truncate()
            .font_weight(FontWeight::MEDIUM)
            .child(RichText::new(shown.name.clone()))
            .into_any_element(),
    }
}

fn names(
    shown: Account,
    style: Option<NameStyle>,
    (chat, colors, hovered): (&ChatContext, &Theme, bool),
) -> Stateful<gpui::Div> {
    div()
        .id("account-names")
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::LINE_HEIGHT))
                .child(title(&shown, style, (chat, hovered))),
        )
        .child(
            div()
                .flex()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(metrics::TINY_LINE_HEIGHT))
                .text_color(color(colors.muted))
                .child(match shown.handle.filter(|_| hovered) {
                    Some(handle) => handle.into_any_element(),
                    None => rich(chat, shown.words).into_any_element(),
                }),
        )
}

impl AccountPanel {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        let width = Width::shared(&session, cx);
        cx.observe(&width, |_, _, cx| cx.notify()).detach();
        observe_prefs(cx).detach();
        Self {
            dock: cx.new(|cx| VoiceDock::new(session.clone(), window, cx)),
            session,
            popups: Popups::default(),
            hovered: false,
        }
    }
}

impl Render for AccountPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let popup = popup_layer(self, cx);
        let controls = self.controls(cx);
        let chat = Session::chat(&self.session, Surface::default(), cx);
        let colors = theme(cx);
        let panel_width = panel_width(cx);
        let state = self.session.read(cx).state();
        let calling = dock_height(state) > 0.0;
        let shown = account(state);
        let active = self.hovered || state.profile.as_ref().is_some_and(|view| view.account);
        let style = state
            .cosmetics
            .style(
                state
                    .account_profile
                    .as_ref()
                    .and_then(|profile| profile.style.as_deref()),
            )
            .cloned();
        let behind = state
            .account_nameplate
            .as_ref()
            .filter(|_| !state.hide_nameplates)
            .and_then(|worn| {
                Some(plate(PlateLook {
                    picture: chat.pictures.get(&worn.picture)?,
                    palette: plate_color(worn, colors.dark),
                    group: "account-card".into(),
                    selected: false,
                    account: true,
                    dim: 1.,
                    radius: metrics::RADIUS_SM,
                    size: (panel_width, CARD_HEIGHT),
                    at: (0., 0.),
                }))
            });
        let avatar = Avatar::new("account-face", shown.name.clone(), chat.clone())
            .size(metrics::ACCOUNT_AVATAR)
            .picture(state.account_avatar.as_deref())
            .decoration(
                state
                    .cosmetics
                    .decoration(state.account_decoration.as_deref()),
            )
            .status(shown.status)
            .moving(state.cosmetics.moving)
            .ground(color(colors.panel));
        let session = self.session.clone();
        let open = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
            dispatch(&session, Action::OpenAccountCard, cx);
        };
        let card = div()
            .group("account-card")
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .h(px(CARD_HEIGHT))
            .pl(px(INSET))
            .pr(px(metrics::SPACE_SM))
            .gap(px(metrics::SPACE_XS))
            .children(behind)
            .child(
                div()
                    .id("account-open")
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .pr(px(metrics::SPACE_XXS))
                    .gap(px(metrics::SPACE_XS))
                    .cursor_pointer()
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        this.hovered = *hovered;
                        cx.notify();
                    }))
                    .on_click(open)
                    .child(avatar)
                    .child(names(shown, style, (&chat, &colors, active))),
            )
            .child(controls);
        framed_ground(
            cx,
            Level::Highest,
            colors.panel,
            Corners::all(px(metrics::RADIUS_SM)),
            [0.0; 4],
        )
        .id("account-panel")
        .absolute()
        .left(px(PANEL_SPACING))
        .bottom(px(PANEL_SPACING))
        .flex()
        .flex_col()
        .w(px(panel_width))
        .rounded(px(metrics::RADIUS_SM))
        .occlude()
        .child(self.dock.clone())
        .when(calling, |panel| {
            let line = Separator::horizontal().bg(color(colors.outline_field));
            panel.child(line)
        })
        .child(card)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(px(metrics::RADIUS_SM))
                .border_1()
                .border_color(color(colors.outline_field)),
        )
        .children(popup)
    }
}
