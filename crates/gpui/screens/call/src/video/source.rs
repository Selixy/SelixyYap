use std::sync::Arc;

use gpui::RenderImage;
use selixyyap_core::{frames::Frames, picture::Feed};

use super::{rendered, taken};

#[derive(Clone)]
pub(crate) enum Source {
    Feed(Feed),
    Frames(Arc<Frames>),
}

impl Source {
    pub(crate) fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Feed(one), Self::Feed(two)) => one == two,
            (Self::Frames(one), Self::Frames(two)) => Arc::ptr_eq(one, two),
            _ => false,
        }
    }

    pub(crate) fn show(&self, size: Option<(u32, u32)>, large: bool) {
        if let Self::Feed(feed) = self {
            feed.show_at(size);
            feed.show_large(large);
        }
    }

    pub(crate) fn take(&self) -> Option<Arc<RenderImage>> {
        let (width, height, rgba) = match self {
            Self::Feed(feed) => feed.take(taken).flatten()?,
            Self::Frames(frames) => {
                frames.take(|width, height, pixels| (width, height, pixels.to_vec()))?
            }
        };
        rendered(width, height, rgba)
    }
}
