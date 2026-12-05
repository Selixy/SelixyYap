use gpui::{Entity, ScrollHandle};
use selixyyap_core::application::{Action, AppState};
use selixyyap_dialogs::{Found, switcher_found};
use selixyyap_gpui_kit::{Icon, TextInput};

use crate::common::room_icon;

pub(crate) struct Switcher {
    pub(super) input: Entity<TextInput>,
    pub(super) places: Vec<Found<Icon>>,
    pub(super) chosen: usize,
    pub(super) scroll: ScrollHandle,
    pub(super) made_for: Option<(String, u64)>,
}

impl Switcher {
    pub(super) fn refresh(&mut self, state: &AppState) {
        let made_for = state
            .switcher
            .as_ref()
            .map(|query| (query.clone(), state.list_changes));
        if self.made_for != made_for {
            self.places = switcher_found(state, room_icon);
            self.made_for = made_for;
        }
    }

    pub(super) fn step(&mut self, by: isize) {
        let count = self.places.len() as isize;
        if count > 0 {
            let at = (self.chosen as isize).min(count - 1) + by;
            self.chosen = at.rem_euclid(count) as usize;
            self.scroll.scroll_to_item(self.chosen);
        }
    }

    pub(super) fn go(&self) -> Option<Action> {
        let last = self.places.len().checked_sub(1)?;
        let place = &self.places[self.chosen.min(last)];
        Some(Action::SwitchTo(place.id.clone()))
    }
}
