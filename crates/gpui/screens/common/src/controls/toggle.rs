use gpui::{AnyElement, App, ClickEvent, ElementId, IntoElement, SharedString, Styled, Window};
use selixyyap_gpui_kit::Switch;

use crate::{
    parts::{described, note, setting_row},
    ui::Ui,
};

pub struct Toggle {
    pub label: SharedString,
    pub about: Option<SharedString>,
    pub on: bool,
    pub locked: SharedString,
    pub under: Vec<AnyElement>,
}

impl Toggle {
    pub fn new(label: impl Into<SharedString>, on: bool) -> Self {
        Self {
            label: label.into(),
            about: None,
            on,
            locked: SharedString::default(),
            under: Vec::new(),
        }
    }

    pub fn about(mut self, about: impl Into<SharedString>) -> Self {
        self.about = Some(about.into());
        self
    }

    pub fn under(mut self, element: impl IntoElement) -> Self {
        self.under.push(element.into_any_element());
        self
    }

    pub fn locked(mut self, why: impl Into<SharedString>) -> Self {
        self.locked = why.into();
        self
    }

    pub fn row<S>(
        self,
        ui: Ui<'_, S>,
        id: impl Into<ElementId>,
        action: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    ) -> AnyElement {
        let switch = Switch::new(id, self.on);
        let switch = match action.filter(|_| self.locked.is_empty()) {
            Some(action) => switch.on_toggle(move |_, window, cx| {
                action(&ClickEvent::default(), window, cx);
            }),
            None => switch.disabled(true),
        };
        let mut under = self
            .about
            .map(|about| described(ui, about))
            .unwrap_or_default();
        under.extend(self.under);
        if !self.locked.is_empty() {
            let why = note(ui, self.locked).text_color(ui.ink(|theme| theme.muted));
            under.push(why.into_any_element());
        }
        setting_row(ui, self.label, under, Some(switch.into_any_element()))
    }
}
