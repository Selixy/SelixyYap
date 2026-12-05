use gpui::{Context, ScrollStrategy};
use selixyyap_suggest::{Choice, Dispatcher, Kind};

use super::Suggest;
use crate::{composer::written, conversation::common::live};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::composer) enum Key {
    Previous,
    Next,
    Accept,
    Dismiss,
    Tab { back: bool },
    Erase,
}

impl Suggest {
    fn open(&self, cx: &Context<'_, Self>) -> Option<Kind> {
        let app = self.session.read(cx).app();
        self.found
            .shown(app, self.commands_listed(cx))
            .map(|shown| shown.kind())
            .filter(|kind| *kind != Kind::Commands(0))
    }

    pub(in crate::composer) fn key(&mut self, key: Key, cx: &mut Context<'_, Self>) -> bool {
        let Some(kind) = self.open(cx) else {
            return self.command_key(key, cx);
        };
        match key {
            Key::Previous => self.step(-1, kind, cx),
            Key::Next => self.step(1, kind, cx),
            Key::Accept | Key::Tab { .. } => self.choose(kind, cx),
            Key::Dismiss => {
                let found = &mut self.found;
                live(&self.session, cx, |live| found.dismiss(live, kind));
                cx.notify();
            }
            Key::Erase => return false,
        }
        true
    }

    fn step(&mut self, by: i32, kind: Kind, cx: &mut Context<'_, Self>) {
        let (Kind::Commands(count) | Kind::Mentions(count) | Kind::Emoji(count)) = kind;
        self.found.step(by, count);
        if matches!(kind, Kind::Commands(_)) {
            self.list
                .scroll_to_item(self.found.lit(count), ScrollStrategy::Top);
        }
        cx.notify();
    }

    fn choose(&mut self, kind: Kind, cx: &mut Context<'_, Self>) {
        let text = self.input.read(cx).text().to_owned();
        let editing = self.editing;
        let found = &mut self.found;
        let choice = live(&self.session, cx, |live| {
            let choice = found.choose(live, kind, &text);
            if let Choice::Edit { text, .. } = &choice {
                live.send(written(editing, text.clone()));
            }
            choice
        });
        match choice {
            Choice::None => {}
            Choice::Command => self.list.scroll_to_item(0, ScrollStrategy::Top),
            Choice::Edit { text, caret } => self.input.update(cx, |input, cx| {
                let all = 0..input.text().len();
                input.replace(all, &text, cx);
                input.move_to(caret, cx);
            }),
        }
        cx.notify();
    }

    pub(in crate::composer::suggest) fn pick(&mut self, index: usize, cx: &mut Context<'_, Self>) {
        self.found.set_index(index);
        if let Some(kind) = self.open(cx) {
            self.choose(kind, cx);
        }
    }
}
