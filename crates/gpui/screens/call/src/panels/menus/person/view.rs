use gpui::{
    Context, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Separator, floating_surface, metrics};

use super::{PersonMenu, choices::choice_item};

const WIDTH: f32 = 240.0;

impl Render for PersonMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let place = (self.room.as_str(), self.person.as_str());
        let items: Vec<_> = session
            .app()
            .voice_person_choices(&self.room, &self.person)
            .into_iter()
            .filter_map(|choice| choice_item(&self.session, place, choice, session))
            .collect();
        let name = div()
            .px(px(metrics::SPACE_XS))
            .truncate()
            .font_weight(FontWeight::BOLD)
            .child(self.name.clone());
        let sliders = self.sliders.iter().map(|slider| {
            div()
                .px(px(metrics::SPACE_XS))
                .py(px(metrics::SPACE_XXS))
                .child(slider.clone())
        });
        let divided = !items.is_empty() && !self.sliders.is_empty();
        floating_surface(cx)
            .w(px(WIDTH))
            .flex()
            .flex_col()
            .p(px(metrics::SPACE_XS))
            .gap(px(metrics::SPACE_XXS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .child(name)
            .children(sliders)
            .when(divided, |menu| menu.child(Separator::horizontal()))
            .children(items)
    }
}
