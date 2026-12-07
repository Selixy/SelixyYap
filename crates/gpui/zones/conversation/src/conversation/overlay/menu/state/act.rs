use gpui::{ClipboardItem, Context, Window};
use selixyyap_core::application::{Action, AppState, ThreadFrom, network_id};

use super::{AddReaction, Choice, MessageMenu};

fn copied(state: &AppState, item: &str, choice: Choice) -> Option<String> {
    match choice {
        Choice::CopyId => Some(network_id(item).to_owned()),
        Choice::CopyText => state.message(item).map(|message| {
            message
                .source
                .as_deref()
                .unwrap_or(&message.body)
                .to_owned()
        }),
        Choice::CopyLink => state.message_link(item).map(|(link, _)| link),
        _ => None,
    }
}

fn action(item: String, choice: Choice, shift: bool) -> Option<Action> {
    match choice {
        Choice::Edit => Some(Action::Edit(item)),
        Choice::Reply => Some(Action::Reply(item)),
        Choice::Pin { .. } => Some(Action::PinMessage(item)),
        Choice::Delete if shift => Some(Action::DeleteNow(item)),
        Choice::Delete => Some(Action::RequestDelete(item)),
        Choice::Resend => Some(Action::Retry(item)),
        Choice::Discard => Some(Action::CancelSend(item)),
        Choice::Forward => Some(Action::StartForward(item)),
        Choice::Thread => Some(Action::NewThread {
            message: Some(item),
            from: ThreadFrom::Message,
        }),
        Choice::MarkUnread => Some(Action::MarkUnread(item)),
        Choice::Report => Some(Action::ReportMessage),
        Choice::ViewReactions => Some(Action::ShowReactions { item, key: None }),
        Choice::AddReaction | Choice::CopyText | Choice::CopyLink | Choice::CopyId => None,
    }
}

impl MessageMenu {
    pub(in crate::conversation::overlay::menu) fn choose(
        &mut self,
        choice: Choice,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if choice == Choice::AddReaction {
            return self.add_reaction(window, cx);
        }
        let Some(item) = self.open.as_ref().map(|open| open.item.clone()) else {
            return;
        };
        if let Some(text) = copied(self.session.read(cx).state(), &item, choice) {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
        self.close(window, cx);
        if let Some(action) = action(item, choice, shift) {
            self.session
                .update(cx, |session, cx| session.dispatch(action, cx));
        }
    }

    pub(in crate::conversation::overlay::menu) fn react(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(item) = self.open.as_ref().map(|open| open.item.clone()) else {
            return;
        };
        self.close(window, cx);
        let key = key.to_owned();
        self.session.update(cx, |session, cx| {
            session.dispatch(Action::React { item, key }, cx);
        });
    }

    pub(in crate::conversation::overlay::menu) fn add_reaction(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = &self.open else {
            return;
        };
        let event = AddReaction {
            item: open.item.clone(),
            position: open.position,
        };
        self.close(window, cx);
        cx.emit(event);
    }
}
