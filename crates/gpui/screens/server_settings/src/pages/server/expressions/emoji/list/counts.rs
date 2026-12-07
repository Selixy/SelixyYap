use selixyyap_core::application::EmojiPage;

#[derive(Clone, Copy)]
pub(super) struct Counts {
    still: usize,
    animated: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Heading(bool),
    Columns,
    Emoji(bool, usize),
}

fn section(count: usize) -> usize {
    if count > 0 { count + 2 } else { 1 }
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
            1 => Slot::Columns,
            index => Slot::Emoji(animated, index - 2),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_section_keeps_its_heading_alone() {
        let counts = Counts {
            still: 0,
            animated: 1,
        };
        assert_eq!(counts.len(), 4);
        assert_eq!(counts.at(0), Slot::Heading(false));
        assert_eq!(counts.at(1), Slot::Heading(true));
        assert_eq!(counts.at(2), Slot::Columns);
        assert_eq!(counts.at(3), Slot::Emoji(true, 0));
    }
}
