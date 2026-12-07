use std::rc::Rc;

use gpui::{AnyElement, AnyView, App, Entity, IntoElement, ParentElement, Styled, div};
use selixyyap_chat::{ChatContext, Divider, Message};
use selixyyap_gpui_session::Session;

use super::edge::edge;
use crate::timeline::model::{Marks, Row};

pub(in crate::timeline::view) struct Scene {
    pub ctx: ChatContext,
    pub marks: Rc<Marks>,
    pub session: Entity<Session>,
    pub flash: Option<(String, u64)>,
    pub editor: Option<AnyView>,
}

fn divider(row: &Row) -> Option<Divider> {
    if row.day {
        Some(Divider::day(row.message.timestamp).with_unread(row.unread))
    } else {
        row.unread.then(Divider::unread)
    }
}

pub(in crate::timeline::view) fn item(
    rows: &[Row],
    index: usize,
    scene: &Scene,
    cx: &App,
) -> AnyElement {
    let Some(row) = rows.get(index) else {
        return div().into_any_element();
    };
    let message = Message::new(row.message.clone(), scene.ctx.clone())
        .grouped(row.grouped)
        .fresh(row.fresh)
        .replying(row.replying)
        .editor(scene.editor.clone().filter(|_| row.editing))
        .flash(
            scene
                .flash
                .as_ref()
                .filter(|(item, _)| *item == row.message.item)
                .map(|(_, sequence)| *sequence),
        );
    let mut whole = div().flex().flex_col().w_full();
    if let Some(above) = row.above {
        whole = whole.child(edge(above, false, scene, cx));
    }
    whole = whole.children(divider(row)).child(message);
    if let Some(below) = row.below {
        whole = whole.child(edge(below, true, scene, cx));
    }
    whole.into_any_element()
}
