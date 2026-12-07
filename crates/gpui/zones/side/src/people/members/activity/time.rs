// Calcul du sous-titre horaire d'une carte d'activité à la minute près.

use selixyyap_core::{
    chat::{FeedEntry, FeedKind},
    i18n::{self, tr},
};

const MINUTE_MS: u64 = 60_000;
const DAY_MINUTES: u64 = 24 * 60;
const WEEK_SECS: u64 = 7 * 86_400;
const MONTH_SECS: u64 = 30 * 86_400;

fn live_elapsed(started_ms: u64, now_ms: u64) -> String {
    let minutes = now_ms.saturating_sub(started_ms) / MINUTE_MS;
    if minutes < 1 {
        return tr("members.just_started").to_owned();
    }
    if minutes < 60 {
        return i18n::fill(tr("members.for_min"), &[&minutes.to_string()]);
    }
    if minutes < DAY_MINUTES {
        return i18n::fill(tr("members.for_hr"), &[&(minutes / 60).to_string()]);
    }
    i18n::fill(tr("members.for_d"), &[&(minutes / DAY_MINUTES).to_string()])
}

fn ago(at_ms: u64, now_ms: u64) -> String {
    let secs = now_ms.saturating_sub(at_ms) / 1_000;
    if secs < 60 {
        return i18n::fill(tr("common.s_ago"), &[&secs.max(1).to_string()]);
    }
    if secs < 3_600 {
        return i18n::fill(tr("common.m_ago"), &[&(secs / 60).to_string()]);
    }
    if secs < 86_400 {
        return i18n::fill(tr("common.h_ago"), &[&(secs / 3_600).to_string()]);
    }
    if secs < WEEK_SECS {
        return i18n::fill(tr("common.d_ago"), &[&(secs / 86_400).to_string()]);
    }
    if secs < MONTH_SECS {
        return i18n::fill(tr("members.w_ago"), &[&(secs / WEEK_SECS).to_string()]);
    }
    i18n::fill(tr("members.mo_ago"), &[&(secs / MONTH_SECS).to_string()])
}

pub fn subtitle(entry: &FeedEntry, started_ms: u64, now_ms: u64) -> String {
    if entry.live_at(now_ms) {
        return live_elapsed(started_ms, now_ms);
    }
    if entry.kind == FeedKind::TopGame
        && let Some(hours) = entry.hours
    {
        return i18n::fill(tr("members.most_played_h"), &[&hours.to_string()]);
    }
    if entry.kind == FeedKind::TopArtist
        && let Some(tracks) = entry.tracks
    {
        return i18n::fill(tr("members.tracks_this_week"), &[&tracks.to_string()]);
    }
    ago(entry.at_ms, now_ms)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn formats_live_past_and_top_subtitles() {
        assert_eq!(live_elapsed(1_000_000, 1_030_000), "just started");
        assert_eq!(live_elapsed(1_000_000, 1_720_000), "for 12 min");
        assert_eq!(live_elapsed(1_000_000, 8_200_000), "for 2 hr");
        assert_eq!(live_elapsed(1_000_000, 173_800_000), "for 2 d");
        let mut entry = FeedEntry {
            author: Arc::from("1"),
            kind: FeedKind::Game,
            title: Box::from("Game"),
            picture: None,
            live: false,
            expires_ms: None,
            at_ms: 1_000_000,
            hours: None,
            tracks: None,
        };
        assert_eq!(subtitle(&entry, 0, 11_800_000), "3h ago");
        entry.kind = FeedKind::TopGame;
        entry.hours = Some(13);
        assert_eq!(subtitle(&entry, 0, 11_800_000), "Most played: 13h");
        entry.kind = FeedKind::TopArtist;
        entry.tracks = Some(31);
        assert_eq!(subtitle(&entry, 0, 11_800_000), "31 tracks this week");
    }
}
