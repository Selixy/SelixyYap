use gpui::{ListState, Pixels, ScrollHandle, point, px};

#[derive(Clone)]
pub enum ScrollSource {
    Handle(ScrollHandle),
    List(ListState),
}

impl ScrollSource {
    pub(super) fn travelled(&self) -> Pixels {
        match self {
            Self::Handle(handle) => -handle.offset().y,
            Self::List(list) => -list.scroll_px_offset_for_scrollbar().y,
        }
    }

    pub(super) fn hidden(&self) -> Pixels {
        match self {
            Self::Handle(handle) => handle.max_offset().height,
            Self::List(list) => list.max_offset_for_scrollbar().height,
        }
    }

    pub(super) fn travel(&self, to: Pixels) {
        let to = to.clamp(px(0.), self.hidden());
        match self {
            Self::Handle(handle) => handle.set_offset(point(handle.offset().x, -to)),
            Self::List(list) => list.set_offset_from_scrollbar(point(px(0.), -to)),
        }
    }

    pub(super) fn grabbed(&self, held: bool) {
        if let Self::List(list) = self {
            if held {
                list.scrollbar_drag_started();
            } else {
                list.scrollbar_drag_ended();
            }
        }
    }
}
