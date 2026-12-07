use gpui::{AppContext, Context, Entity};
use selixyyap_gpui_kit::{Icon, TextInput, TextInputEvent};

pub struct Query {
    pub input: Entity<TextInput>,
    sent: bool,
}

impl Query {
    pub fn new<V>(placeholder: &'static str, cx: &mut Context<'_, V>) -> Self {
        Self {
            input: cx.new(|cx| {
                TextInput::new(cx)
                    .placeholder(placeholder)
                    .leading(Icon::Search)
                    .small()
            }),
            sent: false,
        }
    }

    pub fn bare<V>(placeholder: &'static str, cx: &mut Context<'_, V>) -> Self {
        Self {
            input: cx.new(|cx| TextInput::new(cx).placeholder(placeholder).bare()),
            sent: false,
        }
    }

    pub fn heard<V>(&mut self, event: &TextInputEvent, cx: &mut Context<'_, V>) -> Option<String> {
        let text = self.input.read(cx).text().to_owned();
        match event {
            TextInputEvent::Submitted => {
                self.sent = !text.is_empty();
                Some(text)
            }
            TextInputEvent::Changed if text.is_empty() && self.sent => {
                self.sent = false;
                Some(text)
            }
            TextInputEvent::Cancelled if !text.is_empty() || self.sent => {
                let sent = self.sent;
                self.reset(cx);
                sent.then(String::new)
            }
            TextInputEvent::Changed | TextInputEvent::Cancelled => None,
        }
    }

    pub fn reset<V>(&mut self, cx: &mut Context<'_, V>) {
        self.sent = false;
        self.input.update(cx, |input, cx| input.clear(cx));
    }

    pub fn is_empty<V>(&self, cx: &Context<'_, V>) -> bool {
        self.input.read(cx).text().is_empty()
    }
}
