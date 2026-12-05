use gpui::{AppContext, Context, Entity};
use selixyyap_core::application::ProfileText;
use selixyyap_gpui_kit::TextInput;

use crate::view::ProfileEditor;

const BIO_LINES: usize = 6;

pub struct Fields {
    pub texts: [(ProfileText, Entity<TextInput>); 6],
}

impl Fields {
    pub fn new(cx: &mut Context<'_, ProfileEditor>) -> Self {
        let texts = [
            ProfileText::Name,
            ProfileText::Pronouns,
            ProfileText::Bio,
            ProfileText::Colour,
            ProfileText::ThemeTop,
            ProfileText::ThemeBottom,
        ]
        .map(|field| {
            let input = cx.new(|cx| {
                let input = TextInput::new(cx);
                match field {
                    ProfileText::Bio => input.multiline(BIO_LINES).bare(),
                    ProfileText::Name | ProfileText::Pronouns => input.bare(),
                    _ => input,
                }
            });
            cx.subscribe(&input, move |editor, input, event, cx| {
                editor.typed(field, &input, event, cx);
            })
            .detach();
            (field, input)
        });
        Self { texts }
    }

    pub fn of(&self, wanted: ProfileText) -> Option<Entity<TextInput>> {
        self.texts
            .iter()
            .find(|(field, _)| *field == wanted)
            .map(|(_, input)| input.clone())
    }
}
