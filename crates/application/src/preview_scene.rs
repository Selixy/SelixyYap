use selixyyap_i18n::i18n::tr;
use selixyyap_model::chat::{Poll, PollAnswer, Presence, VoicePerson};

use super::*;

pub(super) const YOU: &str = "You";

pub(super) struct Line {
    pub author: &'static str,
    pub body: &'static str,
    pub reactions: &'static [(&'static str, usize, bool)],
    pub reply: Option<usize>,
    pub poll: Option<Poll>,
    pub picture: bool,
}

fn line(author: &'static str, body: &'static str) -> Line {
    Line {
        author,
        body,
        reactions: &[],
        reply: None,
        poll: None,
        picture: false,
    }
}

pub(super) fn shown_name(name: &'static str) -> &'static str {
    if name == YOU { tr("preview.you") } else { name }
}

pub(super) fn name_color(name: &str) -> Option<u32> {
    match name {
        "Sam" => Some(0x9b8cff),
        "Riley" => Some(0x3ba55d),
        "Morgan" => Some(0xf0b232),
        _ => None,
    }
}

pub(super) fn presence(name: &str) -> Presence {
    match name {
        "Riley" => Presence::Idle,
        "Morgan" => Presence::DoNotDisturb,
        _ => Presence::Online,
    }
}

pub(super) fn in_voice(names: &[&'static str]) -> Vec<VoicePerson> {
    names
        .iter()
        .map(|name| VoicePerson {
            id: format!("@{}:preview.local", name.to_lowercase()),
            name: (*name).into(),
            muted: *name == "Riley",
            ..Default::default()
        })
        .collect()
}

fn game_poll() -> Poll {
    let answer = |id, text: &'static str, votes, mine| PollAnswer {
        id,
        text: text.into(),
        emoji: None,
        votes,
        mine,
    };
    Poll {
        question: tr("preview.poll.question").into(),
        answers: vec![
            answer(1, tr("preview.poll.campaign"), 3, true),
            answer(2, tr("preview.poll.racing"), 1, false),
            answer(3, tr("preview.poll.something_new"), 1, false),
        ],
        ..Default::default()
    }
}

pub(super) fn scene() -> Vec<(&'static str, Vec<Line>)> {
    vec![
        (
            "announcements",
            vec![line("Riley", tr("preview.message.welcome"))],
        ),
        (
            "looking-for-group",
            vec![line("Sam", tr("preview.message.one_more"))],
        ),
        (
            "general",
            vec![
                line("Sam", tr("preview.message.anyone_around")),
                Line {
                    reactions: &[("👍", 3, true)],
                    ..line("Sam", tr("preview.message.after_nine"))
                },
                line("Riley", tr("preview.message.free_after_dinner")),
                Line {
                    reactions: &[("🍕", 2, false), ("😂", 1, false)],
                    ..line("Morgan", tr("preview.message.snacks"))
                },
                Line {
                    picture: true,
                    reactions: &[("😍", 2, true)],
                    ..line("Riley", tr("preview.message.view"))
                },
                Line {
                    reply: Some(0),
                    ..line(YOU, tr("preview.message.game_going"))
                },
                Line {
                    poll: Some(game_poll()),
                    ..line("Riley", "")
                },
                line("Sam", tr("preview.message.voice_open")),
            ],
        ),
        (
            "games",
            vec![
                line("Riley", tr("preview.message.playing_next")),
                line("Sam", tr("preview.message.suggestions")),
                line("Sam", tr("preview.message.local_preview")),
            ],
        ),
        (
            "sam",
            vec![
                line("Sam", tr("preview.message.sample_dm")),
                line(YOU, tr("preview.message.got_it")),
                Line {
                    reactions: &[("👋", 1, true)],
                    ..line("Sam", tr("preview.message.see_you"))
                },
            ],
        ),
        (
            "party",
            vec![
                line("Riley", tr("preview.message.friday")),
                line("Sam", tr("preview.message.count_me_in")),
            ],
        ),
    ]
}
