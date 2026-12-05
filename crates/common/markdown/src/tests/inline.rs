use super::helpers::*;
use crate::*;

#[test]
fn emoji_link_to_their_cards_out_of_code_and_links() {
    let custom = vec![selixyyap_core::chat::CustomEmoji {
        text: ":pog:".into(),
        id: "42".into(),
        animated: false,
        usable: true,
        picture: "https://cdn.discordapp.com/emojis/42.png".into(),
    }];
    let mut body = parse(
        "so 😭 :sob: `😭` [😭](https://example.com) :pog: :nope:",
        &[],
        0x00a8fc,
        "m",
        |_| false,
    );
    with_emoji(&mut body, &custom);
    link_emoji(&mut body, &custom, |_| true);
    let runs = &body.parts[0].runs;
    let linked: Vec<(&str, &str)> = runs
        .iter()
        .filter_map(|run| Some((run.text.as_str(), run.link.as_deref()?)))
        .collect();
    assert_eq!(
        linked,
        [
            ("😭", "selixyyap:emoji/1f62d"),
            ("😭", "selixyyap:emoji/1f62d"),
            ("😭", "selixyyap:leave/https://example.com"),
            ("\u{2003}", "selixyyap:emoji/c/42"),
        ]
    );
    assert!(
        runs.iter().any(|run| run.code && run.text == "😭"),
        "code keeps its emoji as typed"
    );
    assert!(body.plain().ends_with(" :nope:"), "no such shortcode");
    let mut body = parse("😭", &[], 0x00a8fc, "m", |_| false);
    link_emoji(&mut body, &[], |_| false);
    assert!(body.parts[0].runs.iter().all(|run| run.link.is_none()));
}

#[test]
fn inline_styles_come_apart_into_runs() {
    let runs = runs("**bold** _it_ ~~gone~~ `code` __under__");
    let find = |text: &str| runs.iter().find(|run| run.text == text).unwrap().clone();
    assert!(find("bold").bold);
    assert!(find("it").italic);
    assert!(find("gone").strike);
    assert!(find("code").code);
    assert!(find("under").bold);
}

#[test]
fn every_line_break_and_blank_line_shows() {
    let body = parse("one\ntwo\n\n\nthree", &[], 0, "m", |_| false);
    assert_eq!(body.plain(), "one\ntwo\n\n\nthree");
}

#[test]
fn lists_show_bullets_and_numbers() {
    let body = parse("- a\n- b\n\n1. x\n2. y", &[], 0, "m", |_| false);
    assert_eq!(body.plain(), "• a\n• b\n\n1. x\n2. y");
}

#[test]
fn syntax_discord_lacks_shows_as_typed() {
    let body = parse("a\n---\n#### four", &[], 0, "m", |_| false);
    assert_eq!(body.plain(), "a\n---\n#### four");
}
