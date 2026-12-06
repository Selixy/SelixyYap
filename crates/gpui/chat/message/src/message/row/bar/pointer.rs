use gpui::{
    App, Context, Entity, HitboxBehavior, IntoElement, SharedString, Styled, Window, canvas,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::message::row) enum Part {
    Row,
    Bar,
}

#[derive(Default)]
pub(in crate::message::row) struct Pointer {
    on_row: bool,
    on_bar: bool,
}

impl Pointer {
    pub(in crate::message::row) fn over(&self) -> bool {
        self.on_row || self.on_bar
    }

    fn on(&self, part: Part) -> bool {
        match part {
            Part::Row => self.on_row,
            Part::Bar => self.on_bar,
        }
    }

    fn set(&mut self, part: Part, over: bool, cx: &mut Context<'_, Self>) {
        match part {
            Part::Row => self.on_row = over,
            Part::Bar => self.on_bar = over,
        }
        cx.notify();
    }
}

pub(in crate::message::row) fn pointer(
    key: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Pointer> {
    window.use_keyed_state(key, cx, |_, _| Pointer::default())
}

pub(in crate::message::row) fn watch(
    pointer: Entity<Pointer>,
    part: Part,
) -> impl IntoElement + use<> {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, cx| {
            let over = hitbox.is_hovered(window);
            if pointer.read(cx).on(part) != over {
                window.defer(cx, move |_, cx| {
                    pointer.update(cx, |state, cx| state.set(part, over, cx));
                });
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
