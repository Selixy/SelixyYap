use gpui::SharedString;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Anchor {
    Start,
    Middle,
    End,
}

pub(crate) struct Mark {
    pub(crate) label: SharedString,
    pub(crate) share: f32,
    pub(crate) anchor: Anchor,
    pub(crate) current: bool,
    pub(crate) tick: bool,
}

impl Mark {
    pub(crate) fn at(label: impl Into<SharedString>, share: f32) -> Self {
        Self {
            label: label.into(),
            share,
            anchor: Anchor::Middle,
            current: false,
            tick: false,
        }
    }

    pub(crate) fn current(mut self) -> Self {
        self.current = true;
        self
    }

    pub(crate) fn tick(mut self) -> Self {
        self.tick = true;
        self
    }

    pub(crate) fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }
}
