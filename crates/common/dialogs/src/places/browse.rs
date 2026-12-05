use selixyyap_core::{
    application::{BrowseChannels, BrowsedChannel, BrowsedKind},
    i18n::{later, tr},
};

pub const BROWSE_LOCKED: &str = later("browse_channels.you_must_unfollow_this_category_to_add_o");

pub enum BrowseLine<'a> {
    Category(&'a BrowsedChannel),
    Channel(&'a BrowsedChannel),
}

pub fn browse_lines<'a>(browse: &'a BrowseChannels, filter: &str) -> Vec<BrowseLine<'a>> {
    let query = filter.trim().to_lowercase();
    let mut lines = Vec::new();
    let mut heading = None;
    for channel in &browse.rows {
        if channel.kind == BrowsedKind::Category {
            heading = Some(channel);
            continue;
        }
        if !channel.name.to_lowercase().contains(&query) {
            continue;
        }
        if let Some(category) = heading.take() {
            lines.push(BrowseLine::Category(category));
        }
        lines.push(BrowseLine::Channel(channel));
    }
    lines
}

pub fn browse_empty(filter: &str) -> &'static str {
    if filter.trim().is_empty() {
        tr("browse_channels.there_are_no_channels_to_browse")
    } else {
        tr("browse_channels.no_channel_s_name_matches_that")
    }
}

pub fn browse_open_label(kind: BrowsedKind) -> &'static str {
    match kind {
        BrowsedKind::Voice => tr("common.join"),
        BrowsedKind::Forum => tr("common.open"),
        BrowsedKind::Category | BrowsedKind::Text | BrowsedKind::Announcement => tr("common.view"),
    }
}
