use std::sync::Arc;

use gpui::{AppContext, Entity, Focusable, TestAppContext, VisualTestContext};
use selixyyap_client::client::Client;
use selixyyap_core::{application::Action, runtime::BackgroundRuntime};
use selixyyap_gpui_session::Session;

use super::{Fake, install};
use crate::composer::Composer;

pub(crate) const FRENCH: &str = "de\nle\nbien\nété\nenfants\nenfer\nenfermer\nquestion\nque\n\
orthographe\nbonjour\nbonne\nbonheur\nbonsoir\n";

pub(crate) struct Writing<'a> {
    pub composer: Entity<Composer>,
    pub session: Entity<Session>,
    pub cx: &'a mut VisualTestContext,
    _folder: tempfile::TempDir,
}

pub(crate) fn writing<'a>(
    cx: &'a mut TestAppContext,
    plugin: Option<bool>,
    lists: &[(&'static str, &'static str)],
) -> Writing<'a> {
    let folder = tempfile::tempdir().expect("a folder");
    if let Some(active) = plugin {
        install(folder.path(), active);
    }
    selixyyap_spell::configure(selixyyap_spell::Settings {
        enabled: false,
        languages: lists.iter().map(|(code, _)| (*code).to_owned()).collect(),
        words: Vec::new(),
    });
    let runtime = Arc::new(BackgroundRuntime::new().expect("a runtime"));
    let mut client = Client::new(runtime, folder.path().to_path_buf());
    client.dispatch(Action::Preview);
    let session = cx.new(|cx| Session::new(client, cx));
    let words = session.read_with(cx, |session, _| session.words());
    words.lock().install("fake", Box::new(Fake::with(lists)));
    let shared = session.clone();
    let (composer, cx) = cx.add_window_view(|window, cx| Composer::new(shared, window, cx));
    cx.update(|window, cx| {
        let input = composer.read(cx).input.focus_handle(cx);
        window.focus(&input);
    });
    cx.run_until_parked();
    Writing {
        composer,
        session,
        cx,
        _folder: folder,
    }
}

impl Writing<'_> {
    pub fn write(&mut self, text: &str) {
        self.cx.simulate_input(text);
        self.cx.run_until_parked();
    }

    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    pub fn text(&self) -> String {
        let composer = &self.composer;
        self.cx
            .read(|cx| composer.read(cx).input.read(cx).text().to_owned())
    }

    pub fn words(&self) -> Vec<String> {
        let composer = &self.composer;
        self.cx
            .read(|cx| composer.read(cx).words.read(cx).words().to_vec())
    }
}
