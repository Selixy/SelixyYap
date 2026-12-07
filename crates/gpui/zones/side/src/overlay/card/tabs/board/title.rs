use selixyyap_core::i18n::tr;

pub fn widget_title(title: &str) -> &str {
    match title {
        "Favorite Game" => tr("profile.full.favorite_game"),
        "Games I Like" => tr("profile.full.games_i_like"),
        "Games in Rotation" => tr("profile.full.games_in_rotation"),
        "Want to Play" => tr("profile.full.want_to_play"),
        other => other,
    }
}
