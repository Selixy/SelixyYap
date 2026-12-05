// L'onglet Ajouter : le champ du nom d'utilisateur, l'envoi de la demande et son résultat.

use gpui::{Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{application::Action, i18n::tr, network::Network};
use selixyyap_dialogs::{Outcome, befriend, request_outcome};
use selixyyap_gpui_kit::{Button, ButtonSize, color, metrics, theme};

use crate::common::{note, problem, send_on_click};
use crate::pages::friends::Friends;

fn outcome(friends: &Friends, cx: &Context<'_, Friends>) -> Option<Div> {
    let state = friends.session.read(cx).state();
    Some(match request_outcome(state.add_friend.as_ref()?)? {
        Outcome::Sending(words) => note(words, cx),
        Outcome::Sent(words) => note(words, cx).text_color(color(theme(cx).live)),
        Outcome::Failed(words) => problem(words, cx),
    })
}

pub(in crate::pages::friends) fn add_friend(
    friends: &Friends,
    cx: &Context<'_, Friends>,
) -> impl IntoElement {
    let colors = theme(cx);
    let typed = friends.name.read(cx).text().to_owned();
    let sending = friends
        .session
        .read(cx)
        .state()
        .add_friend
        .as_ref()
        .is_some_and(|ask| ask.sending);
    let action = befriend(Network::Discord, &typed);
    let send = Button::new("friends-add-send", tr("contacts.request.send_request"))
        .size(ButtonSize::Sm)
        .disabled(action.is_none() || sending)
        .on_click(send_on_click(&friends.session, move || {
            Action::AddFriend(typed.clone())
        }));
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .pt(px(metrics::ADD_FORM_TOP))
        .pl(px(metrics::ADD_FORM_INSET))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XS))
                .w(px(metrics::ADD_FORM_WIDTH))
                .child(
                    div()
                        .text_size(px(metrics::TITLE_TEXT_SIZE))
                        .line_height(px(metrics::TITLE_LINE_HEIGHT))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color(colors.text))
                        .child(tr("common.add")),
                )
                .child(
                    div()
                        .w(px(metrics::ADD_DESCRIPTION_WIDTH))
                        .line_height(px(metrics::ICON_MEDIUM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color(colors.text))
                        .child(tr("contacts.add.description")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(metrics::SPACE_XS))
                        .mt(px(metrics::SPACE_MD - metrics::SPACE_XS))
                        .h(px(metrics::ADD_ROW_HEIGHT))
                        .px(px(metrics::SPACE_SM))
                        .rounded(px(metrics::RADIUS_LG))
                        .border_1()
                        .border_color(color(colors.outline_field))
                        .child(div().flex_1().child(friends.name.clone()))
                        .child(send),
                )
                .children(outcome(friends, cx)),
        )
}
