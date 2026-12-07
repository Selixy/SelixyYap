use std::sync::Arc;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div,
    px,
};
use selixyyap_core::{
    application::{ProfileText, ProfileView},
    i18n::tr,
};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_gpui_side::{Acts, Fields, Foot, SHEET, SheetLook, face};

use crate::{common::heading, view::ProfileEditor};

impl ProfileEditor {
    fn input(&self, field: ProfileText) -> AnyElement {
        match self.fields.of(field) {
            Some(input) => input.into_any_element(),
            None => div().into_any_element(),
        }
    }

    fn small(&self, field: ProfileText) -> AnyElement {
        div()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .child(self.input(field))
            .into_any_element()
    }

    fn extras(&self, cx: &Context<'_, Self>) -> Vec<AnyElement> {
        let muted = color(theme(cx).secondary);
        let note = div()
            .italic()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(muted)
            .child(tr("common.click_to_add_a_note"));
        let add = div()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted)
            .child(tr("profile.card.add_connection"));
        vec![
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XS))
                .child(heading(tr("common.connections"), false, cx))
                .child(add)
                .into_any_element(),
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XS))
                .child(heading(tr("common.note_only_visible_to_you"), false, cx))
                .child(note)
                .into_any_element(),
        ]
    }

    pub(in crate::view) fn card(
        &mut self,
        view: &Arc<ProfileView>,
        look: &SheetLook,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let name = div()
            .text_size(px(metrics::TITLE_TEXT_SIZE + 4.))
            .line_height(px(metrics::TITLE_LINE_HEIGHT + 8.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.input(ProfileText::Name))
            .into_any_element();
        let acts = Acts {
            games: None,
            friends_since: None,
            foot: Foot::Idle,
            enlarge: None,
            fields: Some(Fields {
                name,
                pronouns: self.small(ProfileText::Pronouns),
                bio: self.small(ProfileText::Bio),
                extras: self.extras(cx),
            }),
        };
        let card = face(
            &mut self.sheet,
            view,
            look,
            acts,
            metrics::PROFILE_FULL_WIDTH,
            cx,
        );
        let effect = self.sheet.effect(view, look);
        div()
            .relative()
            .group(SHEET)
            .flex_none()
            .child(card)
            .children(effect)
            .into_any_element()
    }
}
