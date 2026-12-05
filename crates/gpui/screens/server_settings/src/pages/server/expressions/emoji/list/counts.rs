use selixyyap_core::application::EmojiPage;

#[derive(Clone, Copy)]
pub(super) struct Counts {
    still: usize,
    animated: usize,
}

pub(super) enum Slot {
    Heading(bool),
    Emoji(bool, usize),
}

fn section(count: usize) -> usize {
    if count > 0 { count + 1 } else { 0 }
}

impl Counts {
    pub(super) fn of(page: &EmojiPage) -> Self {
        Self {
            still: page.count(false),
            animated: page.count(true),
        }
    }

    pub(super) fn len(self) -> usize {
        section(self.still) + section(self.animated)
    }

    pub(super) fn at(self, index: usize) -> Slot {
        let first = section(self.still);
        let (animated, index) = match index < first {
            true => (false, index),
            false => (true, index - first),
        };
        match index {
            0 => Slot::Heading(animated),
            index => Slot::Emoji(animated, index - 1),
        }
    }
}
