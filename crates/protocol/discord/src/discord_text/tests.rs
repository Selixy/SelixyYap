use super::{open_channel::*, render::*, *};
use selixyyap_discord::ready::Deletes;

fn message(id: &str, nonce: Option<&str>) -> Message {
    Message {
        id: id.into(),
        channel_id: "11".into(),
        nonce: nonce.map(Into::into),
        author_id: "1".into(),
        content: id.into(),
        ..Default::default()
    }
}

#[test]
fn unavailable_discord_fails_the_interaction_with_its_nonce() {
    let (events, mut received) = tokio::sync::mpsc::unbounded_channel();
    without(
        Command::Discord(DiscordCommand::Interact(Box::new(
            selixyyap_model::chat::Interaction::Modal {
                nonce: "click".into(),
                guild: None,
                channel: "1".into(),
                application: "2".into(),
                id: "3".into(),
                custom_id: "form".into(),
                components: serde_json::json!([]),
                files: Vec::new(),
            },
        ))),
        "Offline",
        &events,
    );
    assert!(
        matches!(received.try_recv(), Ok(Event::InteractionFailed { nonce, reason }) if nonce == "click" && reason == "Offline")
    );
}

#[test]
fn answers_discord_commands_while_discord_is_away() {
    let (events, mut received) = tokio::sync::mpsc::unbounded_channel();
    let why = "Discord couldn't start: the credential store is locked";
    for command in [
        DiscordCommand::AddFriend {
            username: "ann".into(),
        },
        DiscordCommand::SetCustomStatus(None),
        DiscordCommand::Profile {
            room: "discord:10:11".into(),
            user: "2".into(),
            effect: false,
            frame: false,
        },
    ] {
        without(Command::Discord(command), why, &events);
    }
    assert!(matches!(
        received.try_recv(),
        Ok(Event::FriendAdded(Err(error))) if error == why
    ));
    assert!(matches!(
        received.try_recv(),
        Ok(Event::CustomStatusSet(Err(error))) if error == why
    ));
    assert!(matches!(
        received.try_recv(),
        Ok(Event::Profile { result: Err(error), .. }) if error == why
    ));
    without(
        Command::Around {
            room: "discord:10:11".into(),
            item: "d:5".into(),
        },
        why,
        &events,
    );
    assert!(matches!(received.try_recv(), Ok(Event::RoomError { .. })));
    assert!(matches!(
        received.try_recv(),
        Ok(Event::HistoryLoaded {
            direction: Direction::Around,
            history: History::Failed,
            ..
        })
    ));
}

#[test]
fn live_events_echoes_and_failed_sends() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(
        Load::Latest,
        shown(vec![message("3", None), message("5", None)]),
    );
    assert!(
        open.shown.complete,
        "a short first page is the whole channel"
    );
    assert!(open.live(&Live::Created(message("7", None))));
    assert!(!open.live(&Live::Created(Message {
        channel_id: "12".into(),
        ..message("8", None)
    })));
    assert!(open.live(&Live::Reaction {
        channel: "11".into(),
        message: "7".into(),
        key: "👍".into(),
        emoji: "👍".into(),
        me: true,
        added: true,
    }));
    let edited = Message {
        content: "changed".into(),
        edited: true,
        ..message("7", None)
    };
    open.edited(edited);
    let seven = &open.shown.messages[&7];
    assert_eq!(
        (seven.content.as_str(), seven.reactions.len()),
        ("changed", 1)
    );
    assert!(open.live(&Live::Deleted {
        channel: "11".into(),
        id: "3".into()
    }));
    let order: Vec<_> = open.shown.messages.keys().copied().collect();
    assert_eq!(order, [5, 7]);

    for nonce in ["100", "101"] {
        open.sent.insert(nonce.into());
        open.pending.push(Pending {
            nonce: nonce.into(),
            body: "hi".into(),
            reply: None,
            options: Default::default(),
            files: vec![],
            ..Default::default()
        });
    }
    assert!(!open.cancel("n:100"), "still sending");
    assert_eq!(
        open.sent("100", Err("refused".to_owned().into())),
        Some("refused".into())
    );
    assert!(open.cancel("n:100"));
    assert!(open.live(&Live::Created(message("9", Some("101")))));
    assert!(open.pending.is_empty());
    assert_eq!(sent_id("d:9"), Some("9"));
    assert_eq!(sent_id("n:101"), None);
}

fn ids(open: &OpenChannel) -> Vec<u64> {
    open.shown.messages.keys().copied().collect()
}

fn shown(messages: Vec<Message>) -> Page {
    Page {
        oldest: messages.first().map(Message::order),
        full: messages.len() >= selixyyap_discord::api::PAGE,
        newest: false,
        messages,
    }
}

fn page(ids: impl IntoIterator<Item = u64>) -> Vec<Message> {
    ids.into_iter()
        .map(|id| message(&id.to_string(), None))
        .collect()
}

#[test]
fn the_latest_page_fits_what_was_kept() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(page(1050..1100)));
    open.loaded(Load::Earlier, shown(page(1000..1050)));
    assert!(!open.shown.complete);

    let mut latest = page((1060..1110).filter(|&id| id != 1060));
    latest.insert(0, message("1059", None));
    latest
        .iter_mut()
        .find(|message| message.id == "1099")
        .unwrap()
        .content = "edited".into();
    open.loaded(Load::Latest, shown(latest));
    assert_eq!(
        ids(&open),
        (1000..1110).filter(|&id| id != 1060).collect::<Vec<_>>()
    );
    assert_eq!(open.shown.messages[&1099].content, "edited");

    open.loaded(Load::Latest, shown(page(2000..2050)));
    assert_eq!(ids(&open), (2000..2050).collect::<Vec<_>>());
    assert!(!open.shown.complete);

    open.loaded(Load::Latest, shown(page([2010, 2049])));
    assert_eq!(ids(&open), [2010, 2049]);
    assert!(open.shown.complete);
    open.loaded(Load::Latest, shown(vec![]));
    assert!(ids(&open).is_empty(), "every message deleted");
}

#[test]
fn messages_selixyyap_does_not_show_still_fill_a_page() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    let boosted = |messages| Page {
        messages,
        oldest: Some(1050),
        full: true,
        newest: false,
    };
    open.loaded(Load::Latest, boosted(page(1051..1100)));
    assert!(
        !open.shown.complete,
        "a full page with a boost isn't the start"
    );
    assert_eq!(
        open.earliest(),
        Some(1050),
        "earlier ones load from before the boost"
    );

    open.loaded(
        Load::Earlier,
        Page {
            messages: vec![],
            oldest: Some(1000),
            full: true,
            newest: false,
        },
    );
    assert!(!open.shown.complete);
    assert_eq!(open.earliest(), Some(1000));
    open.loaded(Load::Earlier, shown(page(990..1000)));
    assert!(open.shown.complete);
    assert_eq!(open.earliest(), Some(990));

    open.loaded(Load::Latest, boosted(page(1051..1100)));
    assert_eq!(open.earliest(), Some(990));
}

#[test]
fn closed_channels_keep_metadata_without_pinning_previews() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    let with_image = |id: u64| Message {
        attachments: vec![selixyyap_discord::message::Attachment {
            id: None,
            name: "a.png".into(),
            size: None,
            url: "".into(),
            image: true,
            dimensions: None,
            preview_url: Some(format!("preview/{id}")),
            view_url: None,
            still_url: None,
            video_url: None,
            shown: Shown::Message,
            link_url: None,
            animated: false,
            spoiler: false,
            description: None,
        }],
        ..message(&id.to_string(), None)
    };
    let total = KEPT_MESSAGES as u64 + 50;
    open.loaded(
        Load::Latest,
        shown((total - 50..total).map(with_image).collect()),
    );
    for start in (0..(total - 50) / 50).rev().map(|page| page * 50) {
        open.loaded(Load::Earlier, shown(page(start..start + 50)));
    }
    for id in total - 50..total {
        let url = format!("preview/{id}");
        open.requested.insert(url.clone());
        open.picture(url, None);
    }
    open.shelve();
    assert_eq!(ids(&open), (50..total).collect::<Vec<_>>());
    assert!(!open.shown.complete, "the oldest went, so they load again");
    assert!(
        open.pictures.is_empty(),
        "closed channels do not own decoded pixels"
    );
    open.picture(format!("preview/{}", total - 30), None);
    assert!(
        open.pictures.is_empty(),
        "a preview it gave up arrives late"
    );
}

#[test]
fn changes_render_again_only_the_messages_they_change() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    let with_image = Message {
        attachments: vec![selixyyap_discord::message::Attachment {
            id: None,
            name: "a.png".into(),
            size: None,
            url: "".into(),
            image: true,
            dimensions: None,
            preview_url: Some("preview/9".into()),
            view_url: None,
            still_url: None,
            video_url: None,
            shown: Shown::Message,
            link_url: None,
            animated: false,
            spoiler: false,
            description: None,
        }],
        ..message("9", None)
    };
    open.loaded(
        Load::Latest,
        shown([page([3, 5, 7]), vec![with_image]].concat()),
    );
    let show = |open: &mut OpenChannel| {
        for order in [3, 5, 7, 9] {
            open.rendered.insert(order, Arc::default());
        }
    };
    let kept = |open: &OpenChannel| {
        let mut kept: Vec<u64> = open.rendered.keys().copied().collect();
        kept.sort();
        kept
    };
    show(&mut open);
    open.live(&Live::Reaction {
        channel: "11".into(),
        message: "5".into(),
        key: "👍".into(),
        emoji: "👍".into(),
        me: false,
        added: true,
    });
    assert_eq!(kept(&open), [3, 7, 9]);
    show(&mut open);
    open.edited(Message {
        content: "changed".into(),
        ..message("7", None)
    });
    open.live(&Live::Created(message("11", None)));
    assert_eq!(kept(&open), [3, 5, 9], "an edit, and a new message");
    show(&mut open);
    open.requested.insert("preview/9".into());
    open.picture("preview/9".into(), None);
    assert_eq!(kept(&open), [3, 5, 7], "its preview arrived");
    open.live(&Live::Names);
    assert_eq!(kept(&open), [3, 5, 7], "publishing checks for new names");
    open.shelve();
    assert!(open.rendered.is_empty(), "closed, it keeps fewer previews");
}

#[test]
fn votes_count_live_and_last_through_an_update_without_them() {
    use selixyyap_discord::message::{Poll, PollAnswer};
    let poll = |counted, votes: [usize; 2]| Poll {
        question: "Lunch?".into(),
        answers: votes
            .iter()
            .zip(1..)
            .map(|(votes, id)| PollAnswer {
                id,
                votes: *votes,
                ..Default::default()
            })
            .collect(),
        counted,
        ..Default::default()
    };
    let asked = |poll| Message {
        poll: Some(poll),
        ..message("5", None)
    };
    let votes = |open: &OpenChannel| -> Vec<(usize, bool)> {
        open.shown.messages[&5]
            .poll
            .as_ref()
            .unwrap()
            .answers
            .iter()
            .map(|answer| (answer.votes, answer.me))
            .collect()
    };
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(vec![asked(poll(true, [1, 0]))]));
    let vote = |answer, me, added| Live::Vote {
        channel: "11".into(),
        message: "5".into(),
        answer,
        me,
        added,
    };
    assert!(open.live(&vote(2, true, true)));
    assert!(open.live(&vote(1, false, false)));
    assert_eq!(votes(&open), [(0, false), (1, true)]);
    assert!(open.live(&Live::Updated(asked(poll(false, [0, 0])))));
    assert_eq!(votes(&open), [(0, false), (1, true)]);
    assert!(open.live(&Live::Updated(asked(poll(true, [4, 2])))));
    assert_eq!(votes(&open), [(4, false), (2, false)]);
}

#[test]
fn a_vote_shows_before_discord_answers_and_its_echo_counts_once() {
    use selixyyap_discord::message::{Poll, PollAnswer};
    let answer = |id, votes| PollAnswer {
        id,
        votes,
        ..Default::default()
    };
    let asked = Message {
        poll: Some(Poll {
            answers: vec![answer(1, 1), answer(2, 0)],
            counted: true,
            ..Default::default()
        }),
        ..message("5", None)
    };
    let votes = |open: &OpenChannel| -> Vec<(usize, bool)> {
        let poll = open.shown.messages[&5].poll.as_ref().unwrap();
        let answers = poll.answers.iter();
        answers.map(|answer| (answer.votes, answer.me)).collect()
    };
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(vec![asked]));
    open.vote_shown("5", &[2]);
    assert_eq!(votes(&open), [(1, false), (1, true)]);
    open.live(&Live::Vote {
        channel: "11".into(),
        message: "5".into(),
        answer: 2,
        me: true,
        added: true,
    });
    assert_eq!(votes(&open), [(1, false), (1, true)]);
    open.vote_shown("5", &[]);
    assert_eq!(votes(&open), [(1, false), (0, false)]);
}

#[test]
fn a_refused_vote_takes_itself_back_and_says_why() {
    use selixyyap_discord::message::{Poll, PollAnswer};
    let asked = Message {
        poll: Some(Poll {
            answers: vec![PollAnswer {
                id: 1,
                ..Default::default()
            }],
            counted: true,
            ..Default::default()
        }),
        ..message("5", None)
    };
    let mut channels = Channels::default();
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(vec![asked]));
    open.vote_shown("5", &[1]);
    channels.open = Some(open);
    let (done, _) = tokio::sync::mpsc::unbounded_channel();
    let (events, mut received) = tokio::sync::mpsc::unbounded_channel();
    finished(
        Done::VoteRefused {
            room: "discord:10:11".into(),
            id: "5".into(),
            before: vec![],
            reason: Some("Poll has expired".into()),
        },
        None,
        &mut channels,
        &done,
        &events,
    );
    let open = channels.open.as_ref().unwrap();
    let poll = open.shown.messages[&5].poll.as_ref().unwrap();
    assert_eq!((poll.answers[0].votes, poll.answers[0].me), (0, false));
    assert!(matches!(
        received.try_recv(),
        Ok(Event::VoteRefused { reason: Some(reason) }) if reason == "Poll has expired"
    ));
}

#[test]
fn a_reply_keeps_its_original_through_an_update_that_leaves_it_out() {
    use selixyyap_discord::message::Reply;
    let reply = |reply, content: &str| Message {
        reply: Some(reply),
        content: content.into(),
        ..message("5", None)
    };
    let original = Reply::Message {
        id: "4".into(),
        author_id: "2".into(),
        author: "ann".into(),
        content: "lunch?".into(),
    };
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(vec![reply(original.clone(), "a gif")]));
    let unknown = Reply::Unknown { id: "4".into() };
    assert!(open.live(&Live::Updated(reply(unknown, "a gif, previewed"))));
    assert_eq!(open.shown.messages[&5].reply, Some(original));
    assert_eq!(open.shown.messages[&5].content, "a gif, previewed");
    assert!(open.live(&Live::Updated(reply(Reply::Deleted, "a gif, previewed"))));
    assert_eq!(open.shown.messages[&5].reply, Some(Reply::Deleted));
}

#[test]
fn a_reply_on_screen_looks_its_original_up_once() {
    use selixyyap_discord::message::Reply;
    let unknown = |id: &str, original: &str| Message {
        reply: Some(Reply::Unknown {
            id: original.into(),
        }),
        ..message(id, None)
    };
    let shows = |open: &OpenChannel, order: u64| open.shown.messages[&order].reply.clone();
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(
        Load::Latest,
        shown(vec![
            message("4", None),
            unknown("5", "4"),
            unknown("6", "1"),
            unknown("7", "1"),
            unknown("8", "2"),
            unknown("9", ""),
        ]),
    );
    assert!(open.originals_wanted().is_empty());
    open.visible(["5", "6", "7"].map(|id| format!("d:{id}")).to_vec());
    assert_eq!(open.originals_wanted(), ["1"]);
    assert!(matches!(shows(&open, 5), Some(Reply::Message { id, .. }) if id == "4"));
    assert!(open.originals_wanted().is_empty(), "asked once");
    let original = Reply::Message {
        id: "1".into(),
        author_id: "2".into(),
        author: "ann".into(),
        content: "lunch?".into(),
    };
    open.original("1", Ok(Some(original.clone())));
    assert_eq!(shows(&open, 6), Some(original.clone()));
    assert_eq!(shows(&open, 7), Some(original));
    assert_eq!(shows(&open, 8), Some(Reply::Unknown { id: "2".into() }));
    assert!(open.live(&Live::Created(unknown("10", "1"))));
    open.visible(["10"].map(|id| format!("d:{id}")).to_vec());
    assert_eq!(open.originals_wanted(), ["1"]);
    open.original("1", Err("refused".into()));
    open.visible(["8", "9"].map(|id| format!("d:{id}")).to_vec());
    assert_eq!(open.originals_wanted(), ["2"], "not one with no id");
    open.original("2", Err("refused".into()));
    assert_eq!(shows(&open, 8), Some(Reply::Unknown { id: "2".into() }));
    assert!(open.originals_wanted().is_empty());
    open.original("2", Ok(None));
    assert_eq!(shows(&open, 8), Some(Reply::Deleted));
}

#[test]
fn messages_render_again_once_what_they_show_changes() {
    use selixyyap_discord::marked::{ChannelMarks, MarkedServer, ServerMarks};
    let server = |name: &str, unread: bool| {
        let server = selixyyap_discord::ready::Server {
            id: "10".into(),
            text_channels: vec![selixyyap_discord::ready::Channel {
                id: "11".into(),
                name: name.into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        Some(MarkedServer::marked(server, ServerMarks::default(), |_| {
            ChannelMarks {
                unread,
                ..Default::default()
            }
        }))
    };
    let rendering = |names: u64, server| Rendering {
        names,
        me: "1".into(),
        blocked: vec![].into(),
        server,
        may_pin: false,
        may_forward: false,
        deletes: Deletes::Own,
    };
    let shown = rendering(1, server("general", false));
    assert!(
        shown.alike(&rendering(1, server("general", true))),
        "unread"
    );
    assert!(
        !shown.alike(&rendering(1, server("chat", false))),
        "renamed"
    );
    let mut roles = shown.server.clone().unwrap();
    Arc::make_mut(&mut roles.marks).roles = vec!["20".into()];
    assert!(!shown.alike(&rendering(1, Some(roles))), "roles");
    assert!(
        !shown.alike(&rendering(2, server("general", false))),
        "names"
    );
    assert!(!shown.alike(&Rendering {
        blocked: vec!["2".into()].into(),
        ..rendering(1, server("general", false))
    }));
    assert!(
        !shown.alike(&Rendering {
            may_pin: true,
            ..rendering(1, server("general", false))
        }),
        "may pin"
    );
    assert!(
        !shown.alike(&Rendering {
            may_forward: true,
            ..rendering(1, server("general", false))
        }),
        "may forward"
    );
    assert!(
        !shown.alike(&Rendering {
            deletes: Deletes::Any,
            ..rendering(1, server("general", false))
        }),
        "may delete others' messages"
    );
}

#[test]
fn channels_go_to_disk_once_they_change() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    assert!(open.take_changes().is_none(), "nothing to save yet");
    open.loaded(Load::Latest, shown(page(1..=3)));
    let (channel, saved) = open.take_changes().unwrap();
    assert_eq!(channel, "11");
    assert_eq!(saved.len(), 3);
    assert!(open.take_changes().is_none(), "saved, and unchanged since");
    assert!(!open.live(&Live::Deleted {
        channel: "11".into(),
        id: "9".into()
    }));
    assert!(open.take_changes().is_none(), "a message it didn't have");
    open.deleted("2");
    let (_, saved) = open.take_changes().unwrap();
    assert_eq!(
        saved
            .iter()
            .map(|message| message.id.as_str())
            .collect::<Vec<_>>(),
        ["1", "3"]
    );
}

#[test]
fn an_answer_only_this_account_sees_stays_off_disk_and_goes_when_dismissed() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(page(1..=3)));
    open.take_changes();
    let ephemeral = |id: &str, loading: bool| Message {
        ephemeral: true,
        loading,
        content: if loading {
            String::new()
        } else {
            "Noted".into()
        },
        ..message(id, None)
    };
    assert!(open.live(&Live::Created(ephemeral("4", true))));
    assert!(open.live(&Live::Updated(ephemeral("4", false))));
    let (_, saved) = open.take_changes().unwrap();
    assert_eq!(
        saved
            .iter()
            .map(|message| message.id.as_str())
            .collect::<Vec<_>>(),
        ["1", "2", "3"],
        "never on disk"
    );
    open.loaded(Load::Latest, shown(page([1, 2, 3, 5])));
    assert!(open.message(4).is_some_and(|kept| kept.content == "Noted"));
    assert!(!open.dismiss("d:3"), "only an ephemeral one is dismissed");
    assert!(open.dismiss("d:4"));
    assert!(open.message(4).is_none());
    assert!(!open.live(&Live::Updated(ephemeral("4", false))));
    assert!(open.message(4).is_none());
}

#[test]
fn a_page_asked_for_before_a_delete_doesnt_bring_the_message_back() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(page(1..=3)));
    open.live(&Live::Deleted {
        channel: "11".into(),
        id: "2".into(),
    });
    open.deleted("3");
    open.loaded(Load::Latest, shown(page(1..=4)));
    assert!(open.shown.messages.keys().eq(&[1, 4]));
}

#[test]
fn a_pin_marks_its_message_and_goes_to_disk() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(page(1..=3)));
    open.take_changes();
    open.pinned("2", true);
    assert!(open.message(2).unwrap().pinned);
    let (_, saved) = open.take_changes().unwrap();
    assert!(
        saved
            .iter()
            .any(|message| message.id == "2" && message.pinned)
    );
    open.pinned("2", true);
    assert!(open.take_changes().is_none(), "pinned already");
    open.pinned("2", false);
    assert!(!open.message(2).unwrap().pinned);
}

#[test]
fn closed_channels_follow_live_events_and_open_again() {
    let mut channels = Channels::default();
    let mut first = OpenChannel::new("discord:10:11").unwrap();
    first.loaded(Load::Latest, shown(page([3, 5])));
    channels.open = Some(first);
    channels.close();
    assert!(channels.open.is_none());
    channels.follow(&Live::Created(message("7", None)));
    assert!(channels.get_mut("discord:10:11").is_some());
    let again = channels.reopen("discord:10:11").unwrap();
    assert_eq!(ids(&again), [3, 5, 7]);
    assert!(again.loaded);
    assert!(channels.reopen("discord:10:11").is_none(), "taken out");
    for channel in 0..=KEPT_CHANNELS as u64 {
        channels.open = OpenChannel::new(&format!("discord:10:{channel}"));
        channels.close();
    }
    assert_eq!(channels.recent.len(), KEPT_CHANNELS);
    assert!(
        channels.get_mut("discord:10:0").is_none(),
        "the oldest went"
    );
}

#[test]
fn a_busy_closed_channel_keeps_only_its_newest_messages() {
    let mut channels = Channels::default();
    let mut busy = OpenChannel::new("discord:10:11").unwrap();
    busy.loaded(Load::Latest, shown(page([1, 2])));
    channels.open = Some(busy);
    channels.close();
    let total = KEPT_MESSAGES as u64 + 50;
    for id in 3..=total {
        channels.follow(&Live::Created(message(&id.to_string(), None)));
    }
    let busy = channels.reopen("discord:10:11").unwrap();
    assert_eq!(ids(&busy), (51..=total).collect::<Vec<_>>());
    assert!(!busy.shown.complete, "the oldest went, so they load again");
}

#[test]
fn a_busy_open_channel_lets_go_of_messages_well_above_the_view() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(page([1, 2])));
    let view = |open: &mut OpenChannel, from: u64, to: u64| {
        open.visible((from..=to).map(|id| format!("d:{id}")).collect());
    };
    let come = |open: &mut OpenChannel, ids: std::ops::RangeInclusive<u64>| {
        for id in ids {
            open.live(&Live::Created(message(&id.to_string(), None)));
            open.let_go_above_view();
        }
    };
    come(&mut open, 3..=400);
    assert_eq!(open.shown.messages.len(), 400);
    view(&mut open, 390, 400);
    come(&mut open, 401..=401);
    assert_eq!(ids(&open), (202..=401).collect::<Vec<_>>());
    assert!(!open.shown.complete, "the oldest went, so they load again");
    come(&mut open, 402..=500);
    assert_eq!(open.shown.messages.len(), 299, "not each time one comes");
    view(&mut open, 220, 230);
    come(&mut open, 501..=600);
    assert_eq!(ids(&open).first(), Some(&202));
    view(&mut open, 400, 410);
    come(&mut open, 601..=601);
    assert_eq!(ids(&open).first(), Some(&350));
}

#[test]
fn a_window_of_older_messages_shows_in_place_of_the_newest_until_it_reaches_them() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    let newest = |open: &OpenChannel| -> Vec<u64> {
        open.latest
            .as_ref()
            .map(|latest| latest.messages.keys().copied().collect())
            .unwrap_or_default()
    };
    assert!(!open.synced);
    open.loaded(Load::Latest, shown(page(1000..1050)));
    assert!(open.synced, "the latest page came");
    assert!(open.reaches(1020) && open.reaches(1000));
    assert!(!open.reaches(999));
    open.loaded(Load::Around(900), shown(page(875..925)));
    assert!(!open.reaches(900), "not while a window shows");
    assert!(open.detached());
    assert!(!open.shown.complete, "a whole half before the snowflake");
    assert_eq!(ids(&open), (875..925).collect::<Vec<_>>());
    assert_eq!(newest(&open), (1000..1050).collect::<Vec<_>>(), "kept");

    assert!(!open.live(&Live::Created(message("1050", None))));
    assert_eq!(newest(&open).last(), Some(&1050));
    assert_eq!(ids(&open).last(), Some(&924));
    assert!(open.live(&Live::Updated(Message {
        content: "edited".into(),
        ..message("900", None)
    })));
    assert_eq!(open.shown.messages[&900].content, "edited");
    let (_, saved) = open.take_changes().unwrap();
    assert_eq!(
        saved.last().map(|message| message.id.as_str()),
        Some("1050"),
        "the newest go to disk, not the window"
    );

    for start in [825, 775, 725, 675] {
        open.loaded(Load::Earlier, shown(page(start..start + 50)));
    }
    assert_eq!(ids(&open), (675..875).collect::<Vec<_>>());
    open.loaded(Load::Later, shown(page(875..925)));
    open.loaded(Load::Later, shown(page(925..975)));
    assert_eq!(ids(&open), (675..975).collect::<Vec<_>>());
    assert!(open.detached());
    open.loaded(Load::Later, shown(page(975..1025)));
    assert!(!open.detached());
    assert_eq!(ids(&open).last(), Some(&1050));
    assert_eq!(open.shown.messages[&1050].content, "1050");
    assert!(open.live(&Live::Created(message("1051", None))));

    open.loaded(Load::Around(500), shown(page(475..525)));
    let generation = open.generation;
    open.present();
    assert!(!open.detached());
    assert_eq!(ids(&open).first(), Some(&675), "the window went");
    assert_ne!(
        open.generation, generation,
        "pages for the window are dropped"
    );

    let mut fresh = OpenChannel::new("discord:10:11").unwrap();
    fresh.loaded(Load::Around(10), shown(page(5..15)));
    assert!(fresh.detached());
    assert!(
        fresh.shown.complete,
        "too few before the snowflake: the start"
    );
    fresh.loaded(Load::Later, shown(page(15..20)));
    assert!(!fresh.detached());
    assert_eq!(ids(&fresh), (5..20).collect::<Vec<_>>());

    let mut opened = OpenChannel::new("discord:10:11").unwrap();
    opened.loaded(Load::Latest, shown(page(100..150)));
    opened.loaded(
        Load::Around(130),
        Page {
            newest: true,
            ..shown(page(105..140))
        },
    );
    assert!(!opened.detached());
    assert_eq!(ids(&opened), (100..150).collect::<Vec<_>>());

    fresh.loaded(Load::Latest, shown(page(100..150)));
    fresh.loaded(Load::Around(7), shown(page(5..55)));
    assert!(fresh.detached());
    fresh.shelve();
    assert!(!fresh.detached());
    assert_eq!(ids(&fresh), (100..150).collect::<Vec<_>>());
}

#[test]
fn pages_for_what_showed_before_are_dropped() {
    let mut channels = Channels::default();
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(Load::Latest, shown(page(100..150)));
    open.loading_earlier = true;
    open.present();
    open.generation += 1;
    channels.open = Some(open);
    let (done, _) = tokio::sync::mpsc::unbounded_channel();
    let (events, mut received) = tokio::sync::mpsc::unbounded_channel();
    finished(
        Done::History {
            room: "discord:10:11".into(),
            load: Load::Earlier,
            generation: 0,
            result: Ok(shown(page(50..100))),
        },
        None,
        &mut channels,
        &done,
        &events,
    );
    assert!(received.try_recv().is_err(), "nothing is said of it");
    assert_eq!(
        ids(channels.open.as_ref().unwrap()),
        (100..150).collect::<Vec<_>>()
    );
}

#[test]
fn spoilers_go_to_discord_named_as_spoilers() {
    assert_eq!(upload_name("cat.png", true), "SPOILER_cat.png");
    assert_eq!(upload_name("SPOILER_cat.png", true), "SPOILER_cat.png");
    assert_eq!(upload_name("cat.png", false), "cat.png");
}

#[test]
fn changing_the_view_drops_old_previews_and_ignores_late_downloads() {
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.loaded(
        Load::Latest,
        shown(vec![
            Message {
                attachments: vec![selixyyap_discord::message::Attachment {
                    id: None,
                    name: "a.png".into(),
                    size: None,
                    url: "image".into(),
                    image: true,
                    dimensions: Some((1, 1)),
                    preview_url: Some("preview".into()),
                    view_url: None,
                    still_url: None,
                    video_url: None,
                    shown: Shown::Message,
                    link_url: None,
                    animated: false,
                    spoiler: false,
                    description: None,
                }],
                ..message("1", None)
            },
            message("2", None),
        ]),
    );
    assert!(open.visible(vec!["d:1".into()]));
    assert!(!open.visible(vec!["d:1".into()]));
    open.requested.insert("preview".into());
    let picture = Arc::new(Picture {
        width: 1,
        height: 1,
        rgba: selixyyap_model::chat::Pixels::new(1, 1, vec![0; 4]),
        ..Default::default()
    });
    let weak = Arc::downgrade(&picture);
    open.picture("preview".into(), Some(picture));
    assert!(open.pictures["preview"].is_some());
    open.rendered.insert(1, Arc::default());
    open.rendered.insert(2, Arc::default());
    assert!(open.visible(vec!["d:2".into()]));
    assert!(open.pictures.is_empty() && open.requested.is_empty());
    assert_eq!(
        open.rendered.keys().collect::<Vec<_>>(),
        [&2],
        "a row without a preview shows the same anywhere"
    );
    open.picture("preview".into(), Some(Arc::new(Picture::default())));
    assert!(
        open.pictures.is_empty(),
        "a late download cannot repopulate old rows"
    );
    let cached = open.previews.lock().unwrap().get("preview").unwrap();
    assert!(Arc::ptr_eq(&cached, &weak.upgrade().unwrap()));
    drop(cached);
    assert_eq!(
        weak.strong_count(),
        1,
        "only the shared cache owns the decoded pixels"
    );
    open.shelve();
    assert_eq!(weak.strong_count(), 1);
}
