use selixyyap_core::{
    application::LeaveDialog,
    i18n::{self, tr},
};

pub struct LeaveWords {
    pub title: String,
    pub question: String,
    pub confirm: String,
    pub can_silence: bool,
}

pub fn leave_words(leave: &LeaveDialog) -> LeaveWords {
    let (what, question) = if leave.community {
        (
            tr("server_dialogs.community"),
            tr("server_dialogs.are_you_sure_you_want_to_leave_you_will"),
        )
    } else if leave.group {
        (
            tr("server_dialogs.group"),
            tr("server_dialogs.are_you_sure_you_want_to_leave_you_won_t"),
        )
    } else {
        (
            tr("server_dialogs.server"),
            tr("server_dialogs.are_you_sure_you_want_to_leave_you_won_t_2"),
        )
    };
    LeaveWords {
        title: i18n::fill(tr("server_dialogs.leave"), &[&leave.name]),
        question: i18n::fill(question, &[&leave.name]),
        confirm: i18n::fill(tr("server_dialogs.leave_2"), &[&what]),
        can_silence: leave.group && !leave.bridged,
    }
}
