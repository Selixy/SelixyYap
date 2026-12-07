use std::collections::HashMap;

use gpui::{AppContext, Context, Entity, Focusable, Subscription, Window};
use selixyyap_gpui_kit::{TextInput, TextInputEvent};

use super::Want;
use crate::root::ServerSettings;

struct Held {
    input: Entity<TextInput>,
    seen: String,
    _watch: Subscription,
}

#[derive(Default)]
pub(crate) struct Fields {
    held: HashMap<String, Held>,
}

impl Fields {
    pub fn input(&self, key: &str, item: &str) -> Option<Entity<TextInput>> {
        let name = format!("{key} {item}");
        self.held.get(&name).map(|held| held.input.clone())
    }

    pub fn sync(
        screen: &mut ServerSettings,
        wants: Vec<Want>,
        window: &mut Window,
        cx: &mut Context<'_, ServerSettings>,
    ) {
        let mut before = std::mem::take(&mut screen.fields.held);
        for want in wants {
            let name = format!("{} {}", want.key, want.item);
            let held = match before.remove(&name) {
                Some(mut held) => {
                    held.follow(want.value, cx);
                    held
                }
                None => {
                    let focus = want.focus;
                    let held = Held::new(want, cx);
                    if focus {
                        window.focus(&held.input.focus_handle(cx));
                    }
                    held
                }
            };
            screen.fields.held.insert(name, held);
        }
    }
}

impl Held {
    fn new(want: Want, cx: &mut Context<'_, ServerSettings>) -> Self {
        let input = cx.new(|cx| {
            let mut input = TextInput::new(cx)
                .sunken()
                .placeholder(want.placeholder.clone());
            if let Some(icon) = want.leading {
                input = input.leading(icon);
            }
            if want.small {
                input = input.small();
            }
            if let Some(height) = want.area {
                input = input.area(height);
            }
            let mut input = match want.lines {
                0 | 1 => input,
                lines => input.multiline(lines),
            };
            input.set_text(&want.value, cx);
            input
        });
        let (typed, submitted, item) = (want.typed, want.submitted, want.item);
        let watch = cx.subscribe(&input, move |screen, input, event, cx| match event {
            TextInputEvent::Changed => {
                let text = input.read(cx).text().to_owned();
                typed(screen, &item, text, cx);
            }
            TextInputEvent::Submitted => {
                if let Some(submitted) = submitted {
                    submitted(screen, &item, cx);
                }
            }
            TextInputEvent::Cancelled => screen.escape(cx),
        });
        Self {
            input,
            seen: want.value,
            _watch: watch,
        }
    }

    fn follow(&mut self, value: String, cx: &mut Context<'_, ServerSettings>) {
        if value == self.seen {
            return;
        }
        if self.input.read(cx).text() != value {
            self.input
                .update(cx, |input, cx| input.set_text(&value, cx));
        }
        self.seen = value;
    }
}
