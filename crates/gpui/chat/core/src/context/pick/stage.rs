#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollStage {
    Choosing,
    Peeking,
    Voted,
    Closed,
}

impl PollStage {
    pub fn of(closed: bool, voted: bool, results: bool) -> Self {
        if closed {
            Self::Closed
        } else if voted {
            Self::Voted
        } else if results {
            Self::Peeking
        } else {
            Self::Choosing
        }
    }

    pub fn counts_shown(self) -> bool {
        self != Self::Choosing
    }
}
