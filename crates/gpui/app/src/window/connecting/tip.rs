use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{App, Div, FontWeight, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{color, metrics, theme};

const TIPS: [&str; 46] = [
    "connecting.tip.pick_light_or_dark_theme_in",
    "connecting.tip.turn_off_animations_with_reduced_motion",
    "connecting.tip.change_text_to_speech_speed_in",
    "connecting.tip.make_images_accessible_to_everyone_add",
    "connecting.tip.make_roles_with_unique_colors_easier",
    "connecting.tip.adjust_color_saturation_in_accessibility_settings",
    "connecting.tip.scale_chat_font_size_in_accessibility",
    "connecting.tip.no_keyboard_enable_the_send_message",
    "connecting.tip.discord_was_almost_called_bonfire_before",
    "connecting.tip.discord_was_almost_called_wyvern_before",
    "connecting.tip.there_are_a_bunch_of_hidden",
    "connecting.tip.discord_started_as_a_game_company",
    "connecting.tip.discords_official_birthday_is_may_13",
    "connecting.tip.we_came_up_with_the_idea",
    "connecting.tip.our_mascot_wumpus_was_originally_created",
    "connecting.tip.in_discords_early_days_light_theme",
    "connecting.tip.in_the_ancient_days_discord_started",
    "connecting.tip.the_character_on_our_404_page",
    "connecting.tip.theres_a_very_small_and_we",
    "connecting.tip.our_old_partner_mascot_was_an",
    "connecting.tip.you_can_use_streamer_mode_to",
    "connecting.tip.you_can_type_tableflip_and_unflip",
    "connecting.tip.characters_like_and_will_narrow_quick",
    "connecting.tip.click_a_server_name_in_the",
    "connecting.tip.hover_a_gif_and_click_the",
    "connecting.tip.the_top_most_role_for_a",
    "connecting.tip.a_red_mic_icon_means_that",
    "connecting.tip.you_can_temporarily_mute_a_server",
    "connecting.tip.click_your_avatar_in_the_lower",
    "connecting.tip.group_dms_can_have_up_to",
    "connecting.tip.click_the_compass_in_your_server",
    "connecting.tip.drag_and_drop_servers_on_top",
    "connecting.tip.type_gif_anything_to_find_a",
    "connecting.tip.share_what_youre_playing_by_using",
    "connecting.tip.highlight_text_in_your_chat_bar",
    "connecting.tip.hide_muted_channels_in_a_server",
    "connecting.tip.customize_discords_appearance_in_the_user",
    "connecting.tip.link_your_favorite_social_media_accounts",
    "connecting.tip.you_can_create_channel_categories_to",
    "connecting.tip.you_can_join_up_to_100",
    "connecting.tip.you_can_drag_and_drop_files",
    "connecting.tip.change_each_participants_volume_by_right",
    "connecting.tip.right_click_to_pin_messages_in",
    "connecting.tip.type_a_plus_sign_before_an",
    "connecting.tip.you_can_type_nick_to_quickly",
    "connecting.tip.you_can_type_to_view_bot",
];

pub(super) fn pick() -> &'static str {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as usize;
    TIPS[now % TIPS.len()]
}

pub(super) fn tip(key: &'static str, cx: &App) -> Div {
    let colors = theme(cx);
    let title = div()
        .mb(px(metrics::SPACE_XS))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(colors.secondary))
        .child(tr("connecting.did_you_know"));
    let words = div()
        .line_height(px(metrics::CONNECTING_TIP_LINE_HEIGHT))
        .text_color(color(colors.text))
        .child(tr(key));
    div()
        .relative()
        .top(px(-metrics::CONNECTING_TEXT_LIFT))
        .flex()
        .flex_col()
        .items_center()
        .max_w(px(metrics::CONNECTING_TIP_WIDTH))
        .text_center()
        .text_size(px(metrics::TEXT_SIZE))
        .child(title)
        .child(words)
}
