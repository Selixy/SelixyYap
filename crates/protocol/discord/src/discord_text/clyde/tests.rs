use selixyyap_i18n::i18n::Language;

use super::{SendError, reason::reason};
use crate::discord_text::open_channel::OpenChannel;

#[test]
fn an_unknown_refusal_points_to_the_list_of_reasons() {
    let text = reason(Language::ENGLISH, 50007, "@me").unwrap_or_default();
    assert!(text.starts_with("Your message could not be delivered."));
    assert!(text.ends_with("https://support.discord.com/hc/en-us/articles/360060145013"));
}

#[test]
fn slowmode_and_automod_bring_no_clyde() {
    for code in [20016, 200_000, 200_001] {
        assert_eq!(reason(Language::ENGLISH, code, "1"), None);
    }
}

#[test]
fn sensitive_content_names_the_place() {
    let direct = reason(Language::ENGLISH, 20009, "@me").unwrap_or_default();
    let server = reason(Language::ENGLISH, 20009, "1").unwrap_or_default();
    assert!(direct.ends_with("in this conversation."));
    assert!(server.ends_with("in this server."));
}

#[test]
fn a_lost_connection_brings_no_clyde() {
    let error = SendError::from("offline".to_owned());
    assert!(error.clyde("1", "@me").is_none());
}

#[test]
fn a_refused_send_gets_a_clyde_that_can_be_dismissed() {
    let mut open = OpenChannel::new("discord:@me:11").expect("a room");
    let error = SendError {
        text: "refused".to_owned(),
        code: Some(50007),
    };
    assert_eq!(open.sent("100", Err(error)), None);
    assert_eq!(open.clydes.len(), 1);
    assert!(open.dismiss("c:100"));
    assert!(open.clydes.is_empty());
}
