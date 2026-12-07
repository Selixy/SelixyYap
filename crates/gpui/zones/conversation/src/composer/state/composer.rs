use std::{cell::Cell, rc::Rc};

use gpui::{AppContext, Context, Entity, EventEmitter, Focusable, Pixels, Point, Window};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;
use selixyyap_gpui_words::WordBubble;

use crate::{
    composer::{Facts, files::Files, suggest::Suggest},
    conversation::PickerTab,
};

const MAX_LINES: usize = 12;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pick {
    pub tab: PickerTab,
    pub corner: Point<Pixels>,
    pub click: Option<Point<Pixels>>,
    pub inline: bool,
}

pub(crate) struct Composer {
    pub(in crate::composer) session: Entity<Session>,
    pub(in crate::composer) input: Entity<TextInput>,
    pub(in crate::composer) facts: Facts,
    pub(in crate::composer) files: Entity<Files>,
    pub(in crate::composer) suggest: Entity<Suggest>,
    pub(in crate::composer) words: Entity<WordBubble>,
    pub(in crate::composer) corner: Rc<Cell<Point<Pixels>>>,
    pub(in crate::composer) more: bool,
    pub(in crate::composer) inline: bool,
    pub(in crate::composer::state) decorated: (Option<String>, String),
}

impl EventEmitter<Pick> for Composer {}

impl Composer {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let menu = Session::text_menu(&session, true);
        let input = cx.new(|cx| {
            TextInput::new(cx)
                .multiline(MAX_LINES)
                .bare()
                .spelled()
                .formatting()
                .context_menu(menu)
        });
        cx.observe_in(&session, window, Self::sync).detach();
        cx.subscribe(&input, Self::typed).detach();
        cx.observe(&input, Self::decorate).detach();
        let suggest = cx.new(|cx| Suggest::new(session.clone(), input.clone(), cx));
        let lists = suggest.downgrade();
        let covered = move |cx: &gpui::App| {
            lists
                .upgrade()
                .is_some_and(|lists| lists.read(cx).listing(cx))
        };
        let words = cx.new(|cx| WordBubble::new(session.clone(), input.clone(), covered, cx));
        let files = cx.new(|cx| Files::new(session.clone(), window, cx));
        let mut composer = Self {
            session: session.clone(),
            input,
            facts: Facts::default(),
            files,
            suggest,
            words,
            corner: Rc::default(),
            more: false,
            inline: false,
            decorated: Default::default(),
        };
        composer.sync(session, window, cx);
        composer
    }

    pub(crate) fn inline(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let mut composer = Self::new(session.clone(), window, cx);
        composer.inline = true;
        composer
            .suggest
            .update(cx, |suggest, _| suggest.editing = true);
        composer.facts = Default::default();
        composer.sync(session, window, cx);
        composer
    }

    pub(crate) fn insert(&self, text: &str, window: &mut Window, cx: &mut Context<'_, Self>) {
        window.focus(&self.input.focus_handle(cx));
        self.input.update(cx, |input, cx| input.insert(text, cx));
    }

    pub(in crate::composer) fn pick(
        &self,
        tab: PickerTab,
        click: Option<Point<Pixels>>,
        cx: &mut Context<'_, Self>,
    ) {
        let corner = self.corner.get();
        let inline = self.inline;
        cx.emit(Pick {
            tab,
            corner,
            click,
            inline,
        });
    }
}
