use super::helpers::*;
use crate::*;

#[test]
fn addresses_link_and_spoilers_cover_until_revealed() {
    let runs = runs("see https://example.com and ||secret||");
    let link = runs.iter().find(|run| run.link.is_some()).unwrap();
    assert_eq!(link.text, "https://example.com");
    let secret = runs.iter().find(|run| run.text == "secret").unwrap();
    assert!(secret.hidden);
    let shown = parse("||secret||", &[], 0, "m", |_| true);
    assert!(!shown.parts[0].runs[0].hidden);
}

#[test]
fn headings_quotes_and_code_are_parts_of_their_own() {
    let body = parse("# Title\n> quoted\n```\nlet x;\n```", &[], 0, "m", |_| {
        false
    });
    let shapes: Vec<_> = body
        .parts
        .iter()
        .map(|part| (part.shape, part.quoted))
        .collect();
    assert_eq!(
        shapes,
        [
            (Shape::Heading(1), false),
            (Shape::Text, true),
            (Shape::Code, false)
        ]
    );
    assert_eq!(body.parts[2].plain(), "let x;");
}

#[test]
fn a_channel_link_shows_as_its_name_on_a_pill() {
    let link = "https://discord.com/channels/10/11/12";
    let text = format!("c'est lui {link} et [mots]({link})");
    let mut body = parse(&text, &[], 0xff0000, "", |_| true);
    with_places(&mut body, 0xff0000, &|found| {
        (found == link).then(|| Placed {
            pieces: vec![
                Piece::Icon(PlaceIcon::Channel),
                Piece::Text("staff".to_owned()),
                Piece::Icon(PlaceIcon::Chevron),
                Piece::Icon(PlaceIcon::Message),
            ],
            italic: false,
        })
    });
    assert_eq!(body.parts[0].plain(), "c'est lui #staff › 💬 et mots");
    let pilled_runs = body.parts[0]
        .runs
        .iter()
        .filter(|run| Class::of(run) == Class::Mention)
        .count();
    assert_eq!(
        pilled_runs, 4,
        "the masked link keeps its words and its look"
    );
}
