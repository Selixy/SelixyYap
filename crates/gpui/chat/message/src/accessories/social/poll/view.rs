use selixyyap_chat_core::{ChatContext, PollPick, PollStage, Surface};
use selixyyap_core::chat::{ChatMessage, Poll, PollAnswer};
use selixyyap_gpui_kit::PollInk;

pub(super) struct View<'a> {
    pub(super) message: &'a ChatMessage,
    pub(super) ctx: &'a ChatContext,
    pub(super) poll: &'a Poll,
    pub(super) pick: PollPick,
    pub(super) stage: PollStage,
    pub(super) total: usize,
    pub(super) now: u64,
    pub(super) interactive: bool,
}

impl<'a> View<'a> {
    pub(super) fn of(
        message: &'a ChatMessage,
        ctx: &'a ChatContext,
        poll: &'a Poll,
        now: u64,
    ) -> Self {
        let pick = ctx.picks.get(&message.item).cloned().unwrap_or_default();
        Self {
            message,
            ctx,
            poll,
            stage: PollStage::of(poll.closed(now), poll.voted(), pick.results),
            pick,
            total: poll.answers.iter().map(|answer| answer.votes).sum(),
            now,
            interactive: ctx.surface != Surface::Search,
        }
    }

    pub(super) fn percent(&self, answer: &PollAnswer) -> usize {
        let total = self.total.max(1);
        (answer.votes * 200 + total) / (total * 2)
    }

    pub(super) fn victor(&self, answer: &PollAnswer) -> bool {
        let top = self.poll.answers.iter().map(|found| found.votes).max();
        self.stage == PollStage::Closed && answer.votes > 0 && Some(answer.votes) == top
    }

    pub(super) fn ink(&self, answer: &PollAnswer) -> PollInk {
        if self.victor(answer) {
            PollInk::Victor
        } else if self.stage == PollStage::Voted && answer.mine {
            PollInk::Voted
        } else {
            PollInk::Normal
        }
    }
}
