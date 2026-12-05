use std::rc::Rc;

use gpui::{App, Context, Entity};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{TextMenu, TextMenuEntry};

use crate::session::Session;

const HELP_SPELLCHECK: &str = "https://support.discord.com/hc/articles/360000877191";

impl Session {
    fn keep_flag(&mut self, key: &str, on: bool, cx: &mut Context<'_, Self>) {
        let prefs = &mut self.layout.prefs;
        match key {
            "spellcheck" => prefs.spellcheck = Some(on),
            "slash_suggestions" => prefs.slash_suggestions = Some(on),
            _ => prefs.send_button = Some(on),
        }
        if key == "spellcheck" {
            prefs.apply_spelling();
        }
        let root = self.root().to_path_buf();
        selixyyap_layout::store(&root, key, on);
        cx.notify();
    }

    pub fn text_menu(session: &Entity<Self>, composing: bool) -> TextMenu {
        let session = session.clone();
        TextMenu {
            cut: tr("composer.cut").into(),
            copy: tr("common.copy").into(),
            paste: tr("composer.paste").into(),
            paste_plain: tr("composer.paste_plain").into(),
            groups: Rc::new(move |cx: &App| groups(&session, composing, cx)),
        }
    }
}

fn check(
    session: &Entity<Session>,
    key: &'static str,
    label: &str,
    on: impl Fn(&Session) -> bool,
    cx: &App,
) -> TextMenuEntry {
    let checked = on(session.read(cx));
    let session = session.clone();
    TextMenuEntry::Check {
        label: label.to_owned().into(),
        checked,
        toggle: Rc::new(move |cx: &mut App| {
            session.update(cx, |session, cx| session.keep_flag(key, !checked, cx));
        }),
    }
}

fn groups(session: &Entity<Session>, composing: bool, cx: &App) -> Vec<Vec<TextMenuEntry>> {
    let mut groups = Vec::new();
    if composing {
        let slash = check(
            session,
            "slash_suggestions",
            tr("composer.slash_commands"),
            Session::slash_suggestions,
            cx,
        );
        groups.push(vec![
            TextMenuEntry::Submenu {
                label: tr("composer.suggestions").into(),
                entries: vec![slash],
            },
            check(
                session,
                "send_button",
                tr("composer.send_message_button"),
                Session::send_button,
                cx,
            ),
        ]);
    }
    let spelling = |session: &Session| session.layout.prefs.spellcheck.unwrap_or(true);
    let mut spell = vec![check(
        session,
        "spellcheck",
        tr("composer.spellcheck"),
        spelling,
        cx,
    )];
    if spelling(session.read(cx)) {
        spell.push(TextMenuEntry::Link {
            label: tr("composer.spell_languages").into(),
            open: Rc::new(|cx: &mut App| cx.open_url(HELP_SPELLCHECK)),
        });
    }
    groups.push(spell);
    groups
}
