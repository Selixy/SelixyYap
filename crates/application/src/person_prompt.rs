use super::*;
use selixyyap_i18n::i18n::{self, tr};

pub struct PersonPrompt {
    pub title: String,
    pub text: String,
    pub heading: &'static str,
    pub options: Vec<String>,
    pub field: &'static str,
    pub confirm: &'static str,
    pub danger: bool,
}

pub fn person_prompt(state: &AppState, dialog: &PersonDialog) -> PersonPrompt {
    let name = &dialog.name;
    let me = state.relation(&dialog.user) == Relation::Me;
    let (title, text, field, confirm, danger) = match dialog.ask {
        PersonAsk::Note => (
            i18n::fill(tr("person_menu.note_on"), &[&name]),
            tr("person_menu.only_you_see_your_note_in_discord_too").to_owned(),
            tr("person_menu.note"),
            tr("common.save"),
            false,
        ),
        PersonAsk::Call => (
            tr("person_menu.ready_to_start_a_call").to_owned(),
            tr("person_menu.enjoy_this_moment_then_jump_in_when_you").to_owned(),
            "",
            tr("person_menu.start_call"),
            false,
        ),
        PersonAsk::Nickname => (
            i18n::fill(tr("person_menu.nickname_for"), &[&name]),
            tr("person_menu.only_you_see_the_nickname_you_give_a_fri").to_owned(),
            tr("person_menu.nickname"),
            tr("common.save"),
            false,
        ),
        PersonAsk::Unfriend => (
            i18n::fill(tr("person_menu.remove_as_a_friend"), &[&name]),
            i18n::fill(
                tr("person_menu.you_ll_need_to_send_a_friend_request_to"),
                &[&name],
            ),
            "",
            tr("common.remove_friend"),
            true,
        ),
        PersonAsk::Block => (
            i18n::fill(tr("person_menu.block"), &[&name]),
            i18n::fill(
                tr("person_menu.blocking_also_removes_them_as_a_friend_t"),
                &[&name],
            ),
            "",
            tr("common.block"),
            true,
        ),
        PersonAsk::Unblock => (
            tr("common.unblock").to_owned(),
            String::new(),
            "",
            tr("common.unblock"),
            false,
        ),
        PersonAsk::ServerNickname if me => (
            tr("person_menu.change_your_nickname").to_owned(),
            tr("person_menu.everyone_in_this_server_sees_it_leave_it").to_owned(),
            tr("person_menu.nickname"),
            tr("common.save"),
            false,
        ),
        PersonAsk::ServerNickname => (
            i18n::fill(tr("person_menu.change_s_nickname"), &[&name]),
            tr("person_menu.everyone_in_this_server_sees_it_leave_it_2").to_owned(),
            tr("person_menu.nickname"),
            tr("common.save"),
            false,
        ),
        PersonAsk::Timeout => (
            i18n::fill(tr("person_menu.time_out"), &[&name]),
            i18n::fill(
                tr("person_menu.until_it_ends_can_read_the_server_but_ca"),
                &[&name],
            ),
            tr("person_menu.reason_optional"),
            tr("common.time_out"),
            true,
        ),
        PersonAsk::Kick => (
            i18n::fill(tr("person_menu.kick_2"), &[&name]),
            i18n::fill(
                tr("person_menu.can_join_again_with_a_new_invite_the_rea"),
                &[&name],
            ),
            tr("person_menu.reason_optional"),
            tr("common.kick"),
            true,
        ),
        PersonAsk::Ban => (
            i18n::fill(tr("person_menu.ban_2"), &[&name]),
            i18n::fill(
                tr("person_menu.can_t_join_again_until_unbanned_the_reas"),
                &[&name],
            ),
            tr("person_menu.reason_optional"),
            tr("common.ban"),
            true,
        ),
    };
    let (heading, options) = match dialog.ask {
        PersonAsk::Timeout => (tr("common.duration"), TIMEOUT_TIMES.map(span).to_vec()),
        PersonAsk::Ban => (
            tr("person_menu.delete_their_messages_from"),
            BAN_HISTORY.map(history).to_vec(),
        ),
        _ => ("", Vec::new()),
    };
    PersonPrompt {
        title,
        text,
        heading,
        options,
        field,
        confirm,
        danger,
    }
}

fn history(seconds: u32) -> String {
    match seconds / 3600 {
        0 => tr("person_menu.don_t_delete_any").to_owned(),
        1 => tr("person_menu.the_last_hour").to_owned(),
        hours if hours <= 24 => i18n::fill(tr("person_menu.the_last_hours"), &[&hours]),
        hours => i18n::fill(tr("person_menu.the_last_days"), &[&(hours / 24)]),
    }
}

fn span(seconds: u32) -> String {
    let count = |per: u32| (seconds / per) as usize;
    match seconds {
        seconds if seconds % (7 * 86400) == 0 => {
            i18n::trn("{n} week", "{n} weeks", count(7 * 86400))
        }
        seconds if seconds % 86400 == 0 => i18n::trn("{n} day", "{n} days", count(86400)),
        seconds if seconds % 3600 == 0 => i18n::trn("{n} hour", "{n} hours", count(3600)),
        seconds if seconds % 60 == 0 && seconds > 60 => {
            i18n::trn("{n} minute", "{n} minutes", count(60))
        }
        seconds => i18n::trn("{n} second", "{n} seconds", seconds as usize),
    }
}
