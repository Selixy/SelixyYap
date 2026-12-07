use super::{ChannelSettingsScreen, places};

fn left(topic: &str) -> i64 {
    let written = i64::try_from(topic.chars().count()).unwrap_or(i64::MAX);
    let limit = i64::try_from(places::CHANNEL_TOPIC_LIMIT).unwrap_or(i64::MAX);
    limit.saturating_sub(written)
}

impl ChannelSettingsScreen {
    pub fn topic_left(&self) -> Option<i64> {
        self.overview.as_ref().map(|(_, draft)| left(&draft.topic))
    }
}

#[cfg(test)]
mod tests {
    use super::left;

    #[test]
    fn a_topic_counts_down_from_the_limit_in_characters() {
        assert_eq!(left(""), 1024);
        assert_eq!(left("été"), 1021);
        assert_eq!(left(&"a".repeat(1030)), -6);
    }
}
