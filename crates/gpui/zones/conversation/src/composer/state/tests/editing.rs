use gpui::{AppContext, TestAppContext};
use selixyyap_core::application::Action;

use crate::composer::{Composer, state::tests::support::writing};

#[gpui::test]
fn editing_a_message_leaves_the_draft_in_the_bar(cx: &mut TestAppContext) {
    let field = writing(cx, None, &[]);
    let session = field.session.clone();
    let bar = field.composer.clone();
    field.cx.update(|_, cx| {
        session.update(cx, |session, cx| {
            session.dispatch(Action::SetDraft("brouillon".into()), cx);
            session.dispatch(Action::EditLast, cx);
        });
    });
    field.cx.run_until_parked();
    let editor = field.cx.update(|window, cx| {
        let session = session.clone();
        cx.new(|cx| Composer::inline(session, window, cx))
    });
    field.cx.run_until_parked();
    field.cx.read(|cx| {
        let edited = session
            .read(cx)
            .state()
            .edit()
            .expect("an edit")
            .text
            .clone();
        assert_eq!(bar.read(cx).input.read(cx).text(), "brouillon");
        assert_eq!(editor.read(cx).input.read(cx).text(), edited);
    });
}
