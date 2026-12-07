use selixyyap_core::{
    application::Application,
    chat::{ChatMessage, Delivery, Reacts},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::conversation::overlay::menu) enum Choice {
    Resend,
    Discard,
    AddReaction,
    ViewReactions,
    Edit,
    Reply,
    Forward,
    Thread,
    CopyText,
    Pin { pinned: bool },
    MarkUnread,
    CopyLink,
    Report,
    Delete,
    CopyId,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Rights {
    pub writes: bool,
    pub reacts: bool,
    pub linked: bool,
    pub threads: bool,
    pub unread: bool,
    pub report: bool,
}

pub(in crate::conversation::overlay::menu) struct Choices {
    pub rows: Vec<Choice>,
    pub reacts: bool,
}

impl Choices {
    pub(in crate::conversation::overlay::menu) fn of(
        app: &Application,
        item: &str,
    ) -> Option<Self> {
        let state = &app.state;
        let message = state.message(item).filter(|message| !message.deleted)?;
        let room = state.room_of(item)?;
        let rights = Rights {
            writes: state.can_write_in(room),
            reacts: state.reacts_in(room) == Reacts::Any,
            linked: state.message_link(item).is_some(),
            threads: app.can_start_threads(),
            unread: app.marks_unread(item),
            report: !message.own && !state.preview,
        };
        Self::allowed(message, rights)
    }

    pub(super) fn allowed(message: &ChatMessage, rights: Rights) -> Option<Self> {
        let sent = message.delivery == Delivery::Sent;
        let writes = rights.writes;
        let failed = message.delivery == Delivery::Failed;
        let unsent = failed || message.delivery == Delivery::Waiting;
        let pin = Choice::Pin {
            pinned: message.pinned,
        };
        let reacts = message.can_react && sent && rights.reacts;
        let rows: Vec<Choice> = [
            (failed, Choice::Resend),
            (reacts, Choice::AddReaction),
            (!message.reactions.is_empty(), Choice::ViewReactions),
            (message.can_edit && writes, Choice::Edit),
            (message.can_reply && writes, Choice::Reply),
            (message.can_forward && sent, Choice::Forward),
            (rights.threads && sent, Choice::Thread),
            (!message.body.is_empty(), Choice::CopyText),
            (message.can_pin && sent, pin),
            (rights.unread, Choice::MarkUnread),
            (rights.linked, Choice::CopyLink),
            (message.can_delete && writes, Choice::Delete),
            (unsent, Choice::Discard),
            (rights.report, Choice::Report),
            (rights.linked, Choice::CopyId),
        ]
        .into_iter()
        .filter_map(|(allowed, choice)| allowed.then_some(choice))
        .collect();
        (reacts || !rows.is_empty()).then_some(Self { rows, reacts })
    }
}
