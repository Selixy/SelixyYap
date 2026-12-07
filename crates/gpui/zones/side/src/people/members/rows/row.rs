use gpui::{App, Div, Entity, InteractiveElement, ParentElement, Styled, div, px};
use selixyyap_chat::{ChatContext, Surface};
use selixyyap_core::{application::Cosmetics, clock};
use selixyyap_gpui_kit::{SectionTitle, Theme, metrics, theme};
use selixyyap_gpui_session::Session;

use super::{
    member::{ROW_HEIGHT, ROW_MARGIN, member_row},
    parts::member_group,
};
use crate::people::members::roster::Row;

const GROUP_ABOVE: f32 = 20.;

pub struct RowLook {
    pub(in crate::people::members) chat: ChatContext,
    pub(super) colors: Theme,
    pub(super) cosmetics: Cosmetics,
    pub(super) plates: bool,
    pub(super) now: u64,
}

impl RowLook {
    pub fn of(session: &Entity<Session>, cx: &App) -> Self {
        let state = session.read(cx).state();
        Self {
            chat: Session::chat(session, Surface::default(), cx),
            colors: theme(cx),
            cosmetics: state.cosmetics,
            plates: !state.hide_nameplates,
            now: clock::now_ms(),
        }
    }
}

pub fn row(look: &RowLook, index: usize, row: Row<'_>) -> Div {
    let slot = div()
        .flex()
        .flex_col()
        .w_full()
        .h(px(ROW_HEIGHT))
        .overflow_hidden();
    match row {
        Row::Heading(text) => slot.justify_end().child(
            SectionTitle::new(("member-group", index), text.clone())
                .spacing(GROUP_ABOVE, metrics::SPACE_XXS),
        ),
        Row::Member(member) => slot
            .py(px(ROW_MARGIN))
            .group(member_group(member))
            .child(member_row(look, member)),
    }
}
