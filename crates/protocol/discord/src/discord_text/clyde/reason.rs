use selixyyap_discord::ready::PRIVATE;
use selixyyap_i18n::i18n::{Language, fill, tr_in};

const SILENT: [u64; 3] = [20016, 200_000, 200_001];
const EXPLICIT: u64 = 20009;
const DELIVERY_ARTICLE: &str = "360060145013";
const HARMFUL_LINKS: &str = "https://dis.gd/phish";
const ATTACHMENTS_MB: u32 = 500;

pub(super) fn reason(language: Language, code: u64, guild: &str) -> Option<String> {
    if SILENT.contains(&code) {
        return None;
    }
    let text = |key| tr_in(language, key).to_owned();
    let filled = |key, value: &dyn std::fmt::Display| fill(tr_in(language, key), &[value]);
    Some(match code {
        EXPLICIT if guild == PRIVATE => text("clyde.explicit_conversation"),
        EXPLICIT => text("clyde.explicit_server"),
        50278 => filled("clyde.friend_request_first", &article(language)),
        160_006 => text("clyde.too_many_threads"),
        160_007 => text("clyde.too_many_announcement_threads"),
        240_000 => filled("clyde.harmful_link", &HARMFUL_LINKS),
        240_001 => text("clyde.harmful_url"),
        40002 => text("clyde.verification_required"),
        400_005 => text("clyde.server_too_busy"),
        40003 => text("clyde.too_many_direct_messages"),
        40004 => text("clyde.temporarily_disabled"),
        50251 => text("clyde.game_friend"),
        50252 => text("clyde.provisional_offline"),
        30053 => filled("clyde.attachments_too_large", &ATTACHMENTS_MB),
        50146 => text("clyde.upload_not_found"),
        50013 => text("clyde.no_permission"),
        _ => filled("clyde.not_delivered", &article(language)),
    })
}

fn article(language: Language) -> String {
    let locale = match language.code() {
        "en" => "en-us".to_owned(),
        code => code.replace('_', "-").to_lowercase(),
    };
    format!("https://support.discord.com/hc/{locale}/articles/{DELIVERY_ARTICLE}")
}
