use gpui::{
    AnyElement, App, ClickEvent, Context, Corner, IntoElement, ParentElement, Window, point, px,
};
use selixyyap_core::{
    application::{Action, ThreadFrom},
    i18n::tr,
};
use selixyyap_gpui_kit::{Icon, Menu, MenuItem, Popout, metrics};

use crate::composer::{Composer, files::pick};

fn sends(
    composer: &Composer,
    action: impl Fn() -> Action + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let session = composer.session.clone();
    move |_, _, cx| {
        session.update(cx, |session, cx| session.dispatch(action(), cx));
    }
}

fn entries(composer: &Composer, cx: &mut Context<'_, Composer>) -> Menu {
    let facts = &composer.facts;
    let session = composer.session.clone();
    let upload = MenuItem::new("composer-upload", tr("composer.upload_a_file"))
        .icon(Icon::FileUpload)
        .disabled(!facts.attach)
        .on_click(move |_, _, cx| pick(session.clone(), cx));
    let thread = facts.threads.then(|| {
        let start = sends(composer, || Action::NewThread {
            message: None,
            from: ThreadFrom::PlusButton,
        });
        MenuItem::new("composer-thread", tr("common.create_thread"))
            .icon(Icon::Thread)
            .on_click(start)
    });
    let poll = facts.polls.then(|| {
        MenuItem::new("composer-poll", tr("composer.create_poll"))
            .icon(Icon::Poll)
            .on_click(sends(composer, || Action::OpenPollDraft))
    });
    let apps = facts.apps.then(|| {
        let start = cx.listener(|composer, _: &ClickEvent, window, cx| {
            composer.insert("/", window, cx);
        });
        MenuItem::new("composer-apps", tr("composer.use_apps"))
            .icon(Icon::Apps)
            .on_click(start)
    });
    [Some(upload), thread, poll, apps]
        .into_iter()
        .flatten()
        .fold(Menu::new("composer-more-menu"), Menu::item)
}

pub(in crate::composer::files) fn menu(
    composer: &Composer,
    cx: &mut Context<'_, Composer>,
) -> AnyElement {
    let close = cx.entity();
    let menu = entries(composer, cx).on_dismiss(move |_, cx| {
        close.update(cx, |composer, cx| {
            composer.more = false;
            cx.notify();
        });
    });
    Popout::new("composer-more-popout", point(px(0.0), px(-metrics::SPACE_XS)))
        .anchor(Corner::BottomLeft)
        .local()
        .bare()
        .child(menu)
        .into_any_element()
}
