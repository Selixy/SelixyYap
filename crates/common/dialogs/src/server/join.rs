use selixyyap_core::{
    application::JoinDialog,
    chat::InvitePreview,
    i18n::{self, tr},
};

pub const JOIN_PLACEHOLDER: &str = "https://discord.gg/hTKzmak";
const CROWD: u64 = 5;

pub struct JoinWords {
    pub title: &'static str,
    pub status: &'static str,
    pub confirm: Option<&'static str>,
    pub close: &'static str,
}

pub fn join_words(join: &JoinDialog) -> JoinWords {
    let confirm = if join.form.is_some() {
        Some(tr("server_dialogs.open_in_browser"))
    } else if join.member {
        Some(tr("server_dialogs.open_server"))
    } else if join.preview.is_some() {
        Some(tr("server_dialogs.join_server"))
    } else if join.from_link {
        None
    } else {
        Some(tr("server_dialogs.find_invite"))
    };
    JoinWords {
        title: if join.from_link {
            tr("server_dialogs.you_ve_been_invited_to_join_a_server")
        } else {
            tr("server_dialogs.join_a_server")
        },
        status: join_status(join),
        confirm,
        close: if join.form.is_some() || confirm.is_none() {
            tr("common.close")
        } else {
            tr("common.cancel")
        },
    }
}

fn join_status(join: &JoinDialog) -> &'static str {
    if join.form.is_some() {
        tr("server_dialogs.you_joined_this_server_asks_new_members")
    } else if join.captcha.is_some() {
        tr("server_dialogs.discord_asks_for_a_captcha_first_solve_i")
    } else if join.joining {
        tr("server_dialogs.joining")
    } else if join.resolving {
        tr("server_dialogs.looking_up_the_invite")
    } else if join.member {
        tr("server_dialogs.you_re_already_in_this_server")
    } else {
        ""
    }
}

pub fn invite_detail(preview: &InvitePreview) -> String {
    match (preview.members, preview.online) {
        (Some(members), Some(online)) if members >= CROWD || online > 0 => i18n::fill(
            tr("server_dialogs.0_online_1_members"),
            &[&online, &members],
        ),
        _ if preview.voice => preview.channel.clone(),
        _ => format!("#{}", preview.channel),
    }
}
