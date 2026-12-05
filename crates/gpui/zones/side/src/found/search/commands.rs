use gpui::{Context, Entity, ListState};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

use crate::threads::near_end;

pub(super) fn load_on_scroll(session: &Entity<Session>, list: &ListState) {
    let target = session.clone();
    list.set_scroll_handler(move |event, _, cx| {
        if !near_end(event) {
            return;
        }
        let wants = target
            .read(cx)
            .state()
            .search_shown()
            .is_some_and(|search| search.more() && !search.loading);
        if wants {
            target.update(cx, |session, cx| session.dispatch(Action::MoreResults, cx));
        }
    });
}

pub(super) fn closing() -> Action {
    Action::Search(String::new())
}

pub(super) fn jump(session: &mut Session, item: String, cx: &mut Context<'_, Session>) {
    let room = session.state().search.as_ref().and_then(|search| {
        let hit = search.results.iter().find(|hit| {
            let replied = hit.message.reply.as_ref();
            hit.message.item == item
                || replied.is_some_and(|reply| reply.item.as_ref() == Some(&item))
        });
        hit.map(|hit| hit.room.clone())
    });
    let action = match room {
        Some(room) => Action::JumpInRoom { room, item },
        None => Action::Jump(item),
    };
    session.dispatch(action, cx);
}
