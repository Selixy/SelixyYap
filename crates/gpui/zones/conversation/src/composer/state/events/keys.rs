use gpui::{Context, Div, InteractiveElement, KeyDownEvent, Window};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{CancelText, EraseText, MoveCursor, SubmitText, TextMotion};

use crate::{
    composer::{Banner, Composer, suggest::Key},
    conversation::PickerTab,
};

impl Composer {
    fn captured(&self, key: Key, cx: &mut Context<'_, Self>) {
        if self.suggest.update(cx, |suggest, cx| suggest.key(key, cx)) {
            cx.stop_propagation();
        } else if key == Key::Previous
            && self.input.read(cx).text().is_empty()
            && self.facts.banner != Some(Banner::Edit)
        {
            cx.stop_propagation();
            self.session.update(cx, |session, cx| {
                session.dispatch(Action::EditLast, cx);
            });
        }
    }

    fn moved(&mut self, action: &MoveCursor, _: &mut Window, cx: &mut Context<'_, Self>) {
        match action.motion {
            TextMotion::Up if !action.select => self.captured(Key::Previous, cx),
            TextMotion::Down if !action.select => self.captured(Key::Next, cx),
            _ => {}
        }
    }

    fn erased(&mut self, action: &EraseText, _: &mut Window, cx: &mut Context<'_, Self>) {
        if action.motion == TextMotion::Left {
            self.captured(Key::Erase, cx);
        }
    }

    fn pressed(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<'_, Self>) {
        let stroke = &event.keystroke;
        if self.more && stroke.key == "escape" {
            cx.stop_propagation();
            self.more = false;
            return cx.notify();
        }
        let command = stroke.modifiers.secondary() && !stroke.modifiers.alt;
        let tab = match stroke.key.as_str() {
            "tab" if !stroke.modifiers.control && !stroke.modifiers.alt => {
                let back = stroke.modifiers.shift;
                return self.captured(Key::Tab { back }, cx);
            }
            "e" if command => PickerTab::Emoji,
            "g" if command && self.facts.gifs => PickerTab::Gifs,
            _ => return,
        };
        cx.stop_propagation();
        self.pick(tab, None, cx);
    }

    pub(in crate::composer) fn keyed(field: Div, cx: &Context<'_, Self>) -> Div {
        field
            .capture_action(cx.listener(Self::moved))
            .capture_action(cx.listener(Self::erased))
            .capture_action(cx.listener(|composer, _: &SubmitText, _, cx| {
                composer.captured(Key::Accept, cx);
            }))
            .capture_action(cx.listener(|composer, _: &CancelText, _, cx| {
                composer.captured(Key::Dismiss, cx);
            }))
            .capture_key_down(cx.listener(Self::pressed))
    }
}
