use gpui::{App, Context, Div, Entity, InteractiveElement, KeyDownEvent, Keystroke};
use selixyyap_gpui_kit::CancelText;

use crate::WordBubble;

impl WordBubble {
    pub fn keyed(bubble: &Entity<Self>, field: Div, cx: &App) -> Div {
        if bubble.read(cx).listening.is_none() {
            return field;
        }
        let (escaped, pressed) = (bubble.clone(), bubble.clone());
        field
            .capture_action(move |_: &CancelText, _, cx| {
                escaped.update(cx, |bubble, cx| bubble.dismiss(cx));
            })
            .capture_key_down(move |event: &KeyDownEvent, _, cx| {
                pressed.update(cx, |bubble, cx| bubble.pressed(&event.keystroke, cx));
            })
    }

    fn open(&self, cx: &Context<'_, Self>) -> bool {
        !self.bubble.words().is_empty() && !(self.covered)(cx)
    }

    fn dismiss(&mut self, cx: &mut Context<'_, Self>) {
        if self.open(cx) {
            cx.stop_propagation();
            let text = self.input.read(cx).text().to_owned();
            self.bubble.dismiss(&text);
            self.show(cx);
        }
    }

    fn pressed(&mut self, stroke: &Keystroke, cx: &mut Context<'_, Self>) {
        if !self.open(cx) {
            return;
        }
        let held = stroke.modifiers;
        let plain = !held.shift && !held.control && !held.alt && !held.platform;
        let languages = selixyyap_spell::languages();
        let switching = held.alt && languages.len() > 1;
        match stroke.key.as_str() {
            "tab" if plain => self.take(self.bubble.lit(), cx),
            "up" if held.alt => self.bubble.step(-1),
            "down" if held.alt => self.bubble.step(1),
            "left" | "right" if switching => {
                let by = if stroke.key == "left" { -1 } else { 1 };
                self.bubble.ring(&languages, by);
                self.seen = None;
                self.follow(cx);
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn take(&mut self, index: usize, cx: &mut Context<'_, Self>) {
        let by = index as i32 - self.bubble.lit() as i32;
        self.bubble.step(by);
        let text = self.input.read(cx).text().to_owned();
        if let Some((range, word)) = self.bubble.take(&text) {
            self.input
                .update(cx, |input, cx| input.replace(range, &word, cx));
            self.show(cx);
        }
    }
}
