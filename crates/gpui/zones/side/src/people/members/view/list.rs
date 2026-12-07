use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, IntoElement, ListState, ParentElement, Styled, Window, div, list, px,
};
use selixyyap_core::{application::Action, clock, i18n::tr};
use selixyyap_gpui_kit::{
    Level, Panel, PanelEdge, Scrollbar, ScrollbarOverlay, color, metrics, theme,
};

use super::{ListSlot, Members};
use crate::people::members::{
    activity::{activity_card, activity_header, build_cards},
    rows::{RowLook, row},
};

const BOTTOM_PADDING: f32 = 10.;

fn note(text: &'static str, cx: &Context<'_, Members>) -> Div {
    div()
        .p(px(metrics::SPACE_MD))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme(cx).muted))
        .child(text)
}

fn sync_slots(
    scroll: &mut ListState,
    slots: &mut Rc<Vec<ListSlot>>,
    next: Vec<ListSlot>,
    moved: bool,
) {
    if moved {
        scroll.reset(next.len());
        *slots = Rc::new(next);
        return;
    }
    if **slots == next {
        return;
    }
    let shortest = slots.len().min(next.len());
    let start = slots
        .iter()
        .zip(&next)
        .take_while(|(old, new)| old == new)
        .count();
    let end = slots
        .iter()
        .rev()
        .zip(next.iter().rev())
        .take(shortest - start)
        .take_while(|(old, new)| old == new)
        .count();
    if start + end < slots.len() || slots.len() != next.len() {
        scroll.splice(start..slots.len() - end, next.len() - start - end);
    }
    *slots = Rc::new(next);
}

impl Members {
    pub(super) fn list(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let panel = Panel::new(metrics::MEMBERS_WIDTH)
            .level(Level::Low)
            .edge(PanelEdge::Start);
        let state = self.session.read(cx).state();
        let waiting = match &state.members {
            None => tr("members.loading_members"),
            Some(Err(error)) => error,
            Some(Ok(members)) if members.is_empty() => tr("members.no_one_else_has_joined_yet"),
            Some(Ok(members)) => {
                let moved = self.roster.follow(state.selected.as_deref(), members);
                if moved {
                    self.activity_expanded = false;
                }
                let cards = build_cards(state, members, clock::now_ms());
                let showing_cards = !cards.is_empty() && !state.activity_cards_hidden;
                let mut next = Vec::with_capacity(self.roster.len() + cards.len() + 1);
                if !cards.is_empty() {
                    next.push(ListSlot::ActivityHeader {
                        count: cards.len(),
                        hidden: state.activity_cards_hidden,
                        expanded: self.activity_expanded,
                    });
                }
                if showing_cards {
                    let limit = if self.activity_expanded {
                        cards.len()
                    } else {
                        metrics::ACTIVITY_MAX_SHOWN
                    };
                    next.extend(cards.into_iter().take(limit).map(ListSlot::ActivityCard));
                }
                next.extend((0..self.roster.len()).map(ListSlot::Roster));
                self.sync_tick(showing_cards, cx);
                sync_slots(&mut self.scroll, &mut self.slots, next, moved);
                let list = list(self.scroll.clone(), cx.processor(Self::slot))
                    .flex_1()
                    .w_full()
                    .pb(px(BOTTOM_PADDING));
                let bar = ScrollbarOverlay::new("members-bar", self.scroll.clone())
                    .kind(Scrollbar::ThinFade)
                    .on(list);
                return panel
                    .child(bar)
                    .children(self.activity_settings(cx))
                    .into_any_element();
            }
        };
        self.sync_tick(false, cx);
        panel.child(note(waiting, cx)).into_any_element()
    }

    fn slot(
        &mut self,
        index: usize,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> AnyElement {
        let Some(slot) = self.slots.get(index) else {
            return div().into_any_element();
        };
        match slot {
            ListSlot::ActivityHeader {
                count,
                hidden,
                expanded,
            } => {
                let hidden = *hidden;
                let session = self.session.clone();
                let on_expand = cx.listener(move |this, _, _, cx| {
                    if hidden {
                        session.update(cx, |session, cx| {
                            session.dispatch(Action::ActivityCardsHidden(false), cx);
                        });
                    } else {
                        this.activity_expanded = !this.activity_expanded;
                        cx.notify();
                    }
                });
                let on_settings = cx.listener(|this, _, _, cx| this.toggle_activity_menu(cx));
                activity_header(
                    (*count, hidden, *expanded),
                    &self.activity_gear,
                    on_settings,
                    on_expand,
                    cx,
                )
                .into_any_element()
            }
            ListSlot::ActivityCard(card) => {
                let look = RowLook::of(&self.session, cx);
                activity_card(card, index, &look, cx).into_any_element()
            }
            ListSlot::Roster(row_index) => {
                let look = RowLook::of(&self.session, cx);
                match self.roster.row(*row_index) {
                    Some(entry) => row(&look, *row_index, entry).into_any_element(),
                    None => div().into_any_element(),
                }
            }
        }
    }
}
