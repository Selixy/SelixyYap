use gpui::AnyElement;

use super::{
    blocked::blocked_section,
    games::games_section,
    privacy::{direct_section, friends_section, spam_section},
};
use crate::common::Ui;

pub(crate) fn messaging_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![
        spam_section(ui),
        direct_section(ui),
        friends_section(ui),
        games_section(ui),
        blocked_section(ui),
    ]
}
