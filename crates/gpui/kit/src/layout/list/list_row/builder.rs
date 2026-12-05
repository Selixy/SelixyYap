// La ligne haute d'une liste de personnes : avant, deux lignes de texte, actions, filet au-dessus.

use gpui::{AnyElement, ClickEvent, ElementId, IntoElement};

use crate::Listener;

#[derive(IntoElement)]
pub struct ListRow {
    pub(super) id: ElementId,
    pub(super) leading: Option<AnyElement>,
    pub(super) label: Option<AnyElement>,
    pub(super) sublabel: Option<AnyElement>,
    pub(super) actions: Vec<AnyElement>,
    pub(super) click: Option<Listener<ClickEvent>>,
}

impl ListRow {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            leading: None,
            label: None,
            sublabel: None,
            actions: Vec::new(),
            click: None,
        }
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn label(mut self, label: impl IntoElement) -> Self {
        self.label = Some(label.into_any_element());
        self
    }

    pub fn sublabel(mut self, sublabel: impl IntoElement) -> Self {
        self.sublabel = Some(sublabel.into_any_element());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }
}
