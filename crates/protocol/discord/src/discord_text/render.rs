use super::{channels::SharedPreviews, mutual_servers::mutual_servers, source::kept_source, *};
use selixyyap_discord::message::MentionTarget;
use selixyyap_discord::ready::Access;

pub(super) fn notification(
    discord: &Discord,
    guild: Option<&str>,
    message: &Message,
) -> Notification {
    let snapshot = discord.snapshots().borrow().clone();
    let server = guild.and_then(|guild| snapshot.servers.iter().find(|server| server.id == guild));
    let author = discord
        .name(
            guild.unwrap_or(selixyyap_discord::ready::PRIVATE),
            &message.author_id,
        )
        .unwrap_or_else(|| message.author.clone());
    let text = match message.content.as_str() {
        "" => message
            .components
            .iter()
            .flat_map(selixyyap_discord::components::Card::texts)
            .next()
            .unwrap_or_default(),
        content => content,
    };
    let mut body = selixyyap_model::chat::notification_text(&selixyyap_model::spoiler::hide(
        &discord.render(server.map(|server| &*server.server), text),
    ));
    if body.is_empty() {
        body = if message
            .attachments
            .iter()
            .any(|attachment| attachment.shown == Shown::Sticker)
        {
            "Sent a sticker".into()
        } else if message
            .attachments
            .iter()
            .any(|attachment| attachment.image)
        {
            "Sent a picture".into()
        } else if !message.attachments.is_empty() {
            "Sent a file".into()
        } else if let Some(poll) = &message.poll {
            format!("[poll] {}", poll.question)
        } else if let Some(title) = message.embeds.iter().find_map(|embed| embed.title.clone()) {
            title
        } else {
            "Sent a message".into()
        };
    }
    Notification {
        room: crate::discord::room_id(
            guild.unwrap_or(selixyyap_discord::ready::PRIVATE),
            &message.channel_id,
        ),
        author,
        body,
        avatar: Some(discord.avatar(guild, &message.author_id)),
        mention: message.mentions_me(
            snapshot.user_id.as_deref().unwrap_or_default(),
            server.map(|server| &*server.marks),
        ),
    }
}

pub(super) fn found(
    discord: &Discord,
    server: Option<&selixyyap_discord::ready::Server>,
    message: &Message,
) -> ChatMessage {
    let guild = server.map(|server| server.id.as_str());
    let author = discord
        .name(
            guild.unwrap_or(selixyyap_discord::ready::PRIVATE),
            &message.author_id,
        )
        .unwrap_or_else(|| message.author.clone());
    let ordinary = message.system.is_none();
    let timestamp = message.timestamp();
    let (body, mentions) = rendered(discord, server, &message.content);
    let body = match &message.system {
        Some(system) => system_body(&author, system),
        None => body,
    };
    ChatMessage {
        id: format!("d:{}", message.id),
        item: format!("d:{}", message.id),
        application_id: message.application_id.clone(),
        flags: message.flags,
        sender: discord::sender_id(&message.author_id),
        spoilers: true,
        avatar: Some(discord.avatar(guild, &message.author_id)),
        decoration: discord.decoration(guild, &message.author_id),
        style: discord
            .style(guild, &message.author_id)
            .map(|style| Arc::new(style.into())),
        color: server.and_then(|server| discord.color(server, &message.author_id)),
        bot: message.bot,
        source: kept_source(&message.content, &body),
        body,
        author,
        formatted: ordinary,
        time: selixyyap_i18n::clock::time(timestamp),
        timestamp,
        edited: message.edited,
        attachments: message
            .attachments
            .iter()
            .filter(|attachment| attachment.shown == Shown::Message)
            .map(|attachment| Attachment {
                id: attachment.id.clone(),
                name: attachment.name.clone(),
                size: attachment.size,
                image: attachment.image,
                dimensions: attachment.dimensions,
                preview: None,
                preview_failed: false,
                text: Default::default(),
                fetch: Default::default(),
                placement: Placement::Message,
                spoiler: attachment.spoiler,
                video: attachment.video_url.is_some(),
                gif: super::gifs::favorite_gif(attachment),
                url: Some(
                    attachment
                        .link_url
                        .clone()
                        .unwrap_or_else(|| attachment.url.clone()),
                ),
                description: attachment.description.clone(),
            })
            .collect(),
        mentions,
        emoji: custom_emoji(message),
        poll: message.poll.as_ref().map(|poll| chat_poll(poll, false)),
        voice: chat_voice(message),
        notice: chat_notice(message),
        used: used_command(discord, guild, server, message),
        ..Default::default()
    }
}

pub(super) fn used_command(
    discord: &Discord,
    guild: Option<&str>,
    server: Option<&selixyyap_discord::ready::Server>,
    message: &Message,
) -> Option<selixyyap_model::chat::UsedCommand> {
    if message.reply.is_some() {
        return None;
    }
    let interaction = message.interaction.as_ref()?;
    let name = interaction.name.as_deref()?;
    let user = interaction.user_id.as_str();
    let named = |user: &str, fallback: &str| {
        discord
            .name(guild.unwrap_or(selixyyap_discord::ready::PRIVATE), user)
            .unwrap_or_else(|| fallback.to_owned())
    };
    let slash = interaction
        .command_type
        .is_none_or(|kind| kind == selixyyap_discord::message::CHAT_INPUT);
    Some(selixyyap_model::chat::UsedCommand {
        user: named(user, &interaction.user),
        sender: discord::sender_id(user),
        avatar: (!user.is_empty()).then(|| discord.avatar(guild, user)),
        color: server.and_then(|server| discord.color(server, user)),
        name: if slash {
            format!("/{name}")
        } else {
            name.to_owned()
        },
        slash: slash.then(|| name.split(' ').next().unwrap_or(name).to_owned()),
        target: interaction
            .target_user
            .as_ref()
            .map(|(target, fallback)| named(target, fallback)),
    })
}

pub(super) fn chat_voice(message: &Message) -> Option<selixyyap_model::chat::VoiceMessage> {
    message
        .voice
        .as_ref()
        .map(|voice| selixyyap_model::chat::VoiceMessage {
            duration_ms: voice.duration_ms,
            waveform: voice.waveform.clone(),
        })
}

fn poll_card(
    outcome: &selixyyap_discord::message::PollOutcome,
) -> Option<selixyyap_model::chat::PollCard> {
    use selixyyap_model::chat::PollCard;
    if outcome.unvoted {
        return Some(PollCard::NoVotes);
    }
    let victor = |(text, percent): &(String, u64)| PollCard::Victor {
        text: text.clone(),
        percent: *percent,
        emoji: outcome.emoji.as_ref().map(|(key, _)| key.clone()),
    };
    let won = outcome.winner.as_ref().map(victor);
    won.or(outcome.tie.map(PollCard::Tie))
}

pub(super) fn chat_notice(message: &Message) -> Option<selixyyap_model::chat::Notice> {
    use selixyyap_model::chat::{NoticeKind, PollOutcome};
    use selixyyap_discord::message::Notice;
    let kind = match message.notice.as_ref()? {
        Notice::Pinned(id) => NoticeKind::Pinned(id.as_ref().map(|id| format!("d:{id}"))),
        Notice::Joined => NoticeKind::Joined,
        Notice::ThreadStarted => NoticeKind::ThreadStarted,
        Notice::Call => NoticeKind::Call,
        Notice::PollResult(outcome) => NoticeKind::PollResult(PollOutcome {
            question: outcome.question.clone(),
            item: outcome.message.as_ref().map(|id| format!("d:{id}")),
            card: poll_card(outcome),
        }),
    };
    Some(selixyyap_model::chat::Notice {
        kind,
        text: message.system.clone()?,
    })
}

pub(super) fn system_body(author: &str, system: &str) -> String {
    if system.starts_with('\'') {
        format!("{author}{system}")
    } else {
        format!("{author} {system}")
    }
}

pub(super) fn chat_poll(poll: &selixyyap_discord::message::Poll, own: bool) -> Poll {
    Poll {
        question: poll.question.clone(),
        answers: poll
            .answers
            .iter()
            .map(|answer| PollAnswer {
                id: answer.id,
                text: answer.text.clone(),
                emoji: answer.emoji.as_ref().map(|(key, _)| key.clone()),
                votes: answer.votes,
                mine: answer.me,
            })
            .collect(),
        expiry: poll.expiry.map(|expiry| expiry / 1000),
        finalized: poll.finalized,
        multiselect: poll.multiselect,
        can_end: own && !poll.finalized,
    }
}

pub(super) async fn with_previews(
    discord: &Discord,
    previews: &SharedPreviews,
    messages: &[Message],
    found: &mut [ChatMessage],
) {
    use futures_util::StreamExt;
    let mut wanted = Vec::new();
    for (at, (message, found)) in messages.iter().zip(&*found).enumerate() {
        let shown = message
            .attachments
            .iter()
            .filter(|attachment| attachment.shown == Shown::Message);
        wanted.extend(
            shown
                .zip(&found.attachments)
                .enumerate()
                .filter(|(_, (_, attachment))| attachment.image || attachment.video)
                .filter_map(|(index, (attachment, _))| {
                    Some((at, index, attachment.preview_url.clone()?))
                })
                .take(selixyyap_model::chat::FOUND_PICTURES),
        );
    }
    let cached = |url: &str| {
        previews
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(url)
    };
    let came: Vec<_> = futures_util::stream::iter(wanted)
        .map(|(at, index, url)| async move {
            if let Some(picture) = cached(&url) {
                return (at, index, Some(picture));
            }
            let picture = preview(discord, &url).await;
            if let Some(picture) = &picture {
                previews
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .insert(url, picture.clone());
            }
            (at, index, picture)
        })
        .buffer_unordered(8)
        .collect()
        .await;
    for (at, index, picture) in came {
        let attachment = &mut found[at].attachments[index];
        attachment.preview_failed = picture.is_none();
        attachment.preview = picture;
    }
}

pub(super) async fn preview(discord: &Discord, url: &str) -> Option<Arc<Picture>> {
    let data = discord
        .download(url, MAX_PREVIEW_DOWNLOAD_BYTES)
        .await
        .ok()?;
    let url = url.to_owned();
    let size = if selixyyap_discord::ready::is_sticker(url.as_str()) {
        let side = selixyyap_discord::stickers::MESSAGE_SIZE;
        (side, side)
    } else {
        (selixyyap_model::chat::PREVIEW_WIDTH, selixyyap_model::chat::PREVIEW_HEIGHT)
    };
    tokio::task::spawn_blocking(move || decode(&url, &data, size))
        .await
        .ok()
        .flatten()
        .map(Arc::new)
}

pub(super) fn decode(url: &str, data: &[u8], (width, height): (u32, u32)) -> Option<Picture> {
    let picture = if selixyyap_discord::ready::lottie_sticker(url) {
        selixyyap_playback::moving::decode_lottie(data, width, height)
    } else {
        selixyyap_model::chat::decode_picture(data, width, height)
    };
    picture.map(|picture| crate::discord::read_kept(url, picture))
}

pub(super) fn found_in(discord: &Discord, room: &str, messages: &[Message]) -> Vec<ChatMessage> {
    let snapshot = discord.snapshots().borrow().clone();
    let server = discord::parse_room(room)
        .and_then(|(guild, _)| snapshot.servers.iter().find(|server| server.id == guild))
        .map(|server| &*server.server);
    messages
        .iter()
        .map(|message| found(discord, server, message))
        .collect()
}

pub(super) fn hits_in(discord: &Discord, guild: &str, messages: &[Message]) -> Vec<SearchHit> {
    let snapshot = discord.snapshots().borrow().clone();
    let server = snapshot
        .servers
        .iter()
        .find(|server| server.id == guild)
        .map(|server| &*server.server);
    messages
        .iter()
        .map(|message| SearchHit {
            room: discord::room_id(guild, &message.channel_id),
            message: found(discord, server, message),
        })
        .collect()
}

pub(super) fn custom_emoji(message: &Message) -> Vec<CustomEmoji> {
    let mut found = emoji_in(&message.content);
    let cards = message
        .components
        .iter()
        .flat_map(|card| card.texts().chain(card.rows.iter().flat_map(button_emoji)));
    let embeds = message.embeds.iter().flat_map(|embed| {
        let fields = embed
            .fields
            .iter()
            .flat_map(|field| [field.name.as_str(), field.value.as_str()]);
        [&embed.title, &embed.description]
            .into_iter()
            .filter_map(Option::as_deref)
            .chain(fields)
    });
    for emoji in cards.chain(embeds).flat_map(emoji_in) {
        if !found.iter().any(|known| known.id == emoji.id) {
            found.push(emoji);
        }
    }
    let reactions = message.reactions.iter().filter_map(|reaction| {
        let (_, id) = reaction.emoji.split_once(':')?;
        Some((&reaction.key, id))
    });
    let answers = message
        .poll
        .iter()
        .flat_map(|poll| &poll.answers)
        .filter_map(|answer| {
            let (key, id) = answer.emoji.as_ref()?;
            Some((key, id.as_deref()?))
        });
    let victor = match &message.notice {
        Some(selixyyap_discord::message::Notice::PollResult(outcome)) => outcome.emoji.as_ref(),
        _ => None,
    };
    let victor = victor.and_then(|(key, id)| Some((key, id.as_deref()?)));
    for (key, id) in reactions.chain(answers).chain(victor) {
        if !found.iter().any(|known| known.id == id) {
            found.push(CustomEmoji {
                text: key.clone(),
                id: id.to_owned(),
                animated: false,
                usable: true,
                picture: selixyyap_discord::ready::custom_emoji(
                    id,
                    false,
                    selixyyap_model::chat::EMOJI_PICTURE_SIZE,
                ),
            });
        }
    }
    found
}

fn emoji_in(content: &str) -> Vec<CustomEmoji> {
    selixyyap_discord::message::custom_emoji(content)
        .into_iter()
        .map(|emoji| CustomEmoji {
            text: format!(":{}:", emoji.name),
            picture: selixyyap_discord::ready::custom_emoji(
                &emoji.id,
                emoji.animated,
                selixyyap_model::chat::EMOJI_PICTURE_SIZE,
            ),
            id: emoji.id,
            animated: emoji.animated,
            usable: true,
        })
        .collect()
}

pub(super) fn send_topic(
    channel: &mut OpenChannel,
    discord: &Discord,
    events: &UnboundedSender<Event>,
    opened: bool,
) {
    if channel.guild == selixyyap_discord::ready::PRIVATE {
        return;
    }
    let snapshot = discord.snapshots().borrow().clone();
    let server = snapshot
        .servers
        .iter()
        .find(|server| server.id == channel.guild)
        .map(|server| &*server.server);
    let raw = server
        .and_then(|server| {
            server
                .text_channels
                .iter()
                .find(|known| known.id == channel.channel)
        })
        .and_then(|known| known.topic.clone());
    let names = raw
        .as_deref()
        .filter(|raw| raw.contains("<@"))
        .map_or(0, |_| discord.names_version());
    let sent = (raw, names);
    if !opened && channel.topic_sent.as_ref() == Some(&sent) {
        return;
    }
    let topic = sent.0.as_deref().map(|raw| topic(discord, server, raw));
    channel.topic_sent = Some(sent);
    let _ = events.send(Event::Topic {
        room: channel.room.clone(),
        topic,
    });
}

fn topic(
    discord: &Discord,
    server: Option<&selixyyap_discord::ready::Server>,
    raw: &str,
) -> Arc<Topic> {
    let (body, mentions) = rendered(discord, server, raw);
    Arc::new(Topic {
        body,
        mentions,
        emoji: emoji_in(raw),
    })
}

pub(super) fn forum_topic(discord: &Discord, guild: &str, forum: &str) -> Option<Arc<Topic>> {
    let snapshot = discord.snapshots().borrow().clone();
    let server = snapshot.servers.iter().find(|server| server.id == guild)?;
    let raw = server.channel(forum)?.topic.clone()?;
    Some(topic(discord, Some(server), &raw))
}

pub(super) fn rendered(
    discord: &Discord,
    server: Option<&selixyyap_discord::ready::Server>,
    content: &str,
) -> (String, Vec<Mentioned>) {
    let (body, mentions) = discord.render_mentions(server, content);
    let mentions = mentions
        .into_iter()
        .map(|mention| {
            let (target, color) = match mention.target {
                MentionTarget::User(id) => (Target::User(id), None),
                MentionTarget::Role(id) => {
                    let color = server
                        .and_then(|server| server.role_colors.get(&id))
                        .map(|(_, color)| *color);
                    (Target::Role(id), color)
                }
                MentionTarget::Channel(id) => {
                    let guild = server.map_or("", |server| server.id.as_str());
                    (Target::Channel(discord::room_id(guild, &id)), None)
                }
                MentionTarget::Everyone => (Target::Everyone, None),
            };
            Mentioned {
                text: mention.text,
                target,
                color,
                at: mention.at,
            }
        })
        .collect();
    (body, mentions)
}

pub(super) fn mention_groups(discord: &Discord, room: &str) -> Vec<MentionGroup> {
    let Some((guild, channel)) = discord::parse_room(room) else {
        return vec![];
    };
    let snapshot = discord.snapshots().borrow().clone();
    let Some(server) = snapshot.servers.iter().find(|server| server.id == guild) else {
        return vec![];
    };
    let everyone = server
        .channel(channel)
        .is_some_and(|known| known.marks.mention_everyone);
    let mut groups = Vec::new();
    if everyone {
        for name in ["everyone", "here"] {
            groups.push(MentionGroup {
                name: name.into(),
                mention: format!("@{name}"),
                color: None,
                channel: false,
                voice: false,
            });
        }
    }
    groups.extend(
        server
            .mentionable(everyone)
            .into_iter()
            .map(|(id, name, color)| MentionGroup {
                name,
                mention: format!("<@&{id}>"),
                color,
                channel: false,
                voice: false,
            }),
    );
    let text = server.text_channels().map(|known| (known, false));
    let voice = server.voice_channels().map(|known| (known, true));
    groups.extend(
        text.chain(voice)
            .filter(|(known, _)| known.marks.access != Access::Hidden)
            .map(|(known, voice)| MentionGroup {
                name: known.channel.name.clone(),
                mention: format!("<#{}>", known.channel.id),
                color: None,
                channel: true,
                voice,
            }),
    );
    groups
}

pub(super) fn chat_badges(badges: Vec<selixyyap_discord::profile::Badge>) -> Vec<ProfileBadge> {
    badges
        .into_iter()
        .map(|badge| ProfileBadge {
            description: badge.description,
            icon: badge.icon,
            link: badge.link,
            level: badge.level.map(|level| ProfileBadgeLevel {
                kind: level.kind,
                title: level.title,
                progress: level.progress,
                picture: level.picture,
            }),
        })
        .collect()
}

pub(super) fn chat_profile(
    discord: &Discord,
    guild: &str,
    profile: selixyyap_discord::profile::Profile,
) -> Profile {
    let snapshot = discord.snapshots().borrow().clone();
    let server = snapshot
        .servers
        .iter()
        .find(|server| server.id == guild)
        .map(|server| &*server.server);
    let bio_emoji = profile.bio.as_deref().map(emoji_in).unwrap_or_default();
    Profile {
        name: profile.name,
        avatar: Some(profile.avatar),
        decoration: discord.decoration(Some(guild), &profile.user_id),
        style: discord
            .style(Some(guild), &profile.user_id)
            .map(|style| Arc::new(style.into())),
        color: server.and_then(|server| server.color(&profile.roles)),
        effect: profile.effect,
        frame: Default::default(),
        theme: profile.theme,
        premium_type: profile.premium_type,
        private: profile.private,
        banner: profile.banner,
        accent: profile.accent,
        pronouns: profile.pronouns.unwrap_or_default(),
        bio: profile
            .bio
            .map(|bio| discord.render(server, &bio))
            .unwrap_or_default(),
        last_seen: String::new(),
        roles: server
            .map(|server| server.named_roles(&profile.roles))
            .unwrap_or_default()
            .into_iter()
            .map(|(name, color)| ProfileRole { name, color })
            .collect(),
        created: Some(selixyyap_i18n::clock::profile_day(profile.created / 1000)),
        joined: profile
            .joined
            .map(|ms| selixyyap_i18n::clock::profile_day(ms / 1000)),
        server_name: server
            .filter(|_| profile.joined.is_some())
            .map(|server| server.name.clone())
            .unwrap_or_default(),
        server_icon: server
            .filter(|_| profile.joined.is_some())
            .and_then(|server| server.icon.clone()),
        servers: mutual_servers(&snapshot.servers, profile.mutual_servers),
        friends: profile
            .mutual_friends
            .into_iter()
            .map(|friend| ProfileFriend {
                id: friend.id,
                name: friend.name,
                avatar: Some(friend.avatar),
            })
            .collect(),
        tag: discord::server_tag(profile.tag),
        badges: chat_badges(profile.badges),
        bio_emoji,
        note: String::new(),
        connections: profile
            .connections
            .into_iter()
            .map(|connection| ProfileConnection {
                kind: connection.kind,
                name: connection.name,
                verified: connection.verified,
                url: connection.url,
                since: connection.since.map(|ms| selixyyap_i18n::clock::day(ms / 1000)),
            })
            .collect(),
        widgets: profile
            .widgets
            .into_iter()
            .map(|widget| selixyyap_model::chat::ProfileWidget {
                title: widget.title,
                application: widget.application,
                lists_games: widget.lists_games,
                games: widget
                    .games
                    .into_iter()
                    .map(|game| selixyyap_model::chat::ProfileGame {
                        id: game.id,
                        name: game.name,
                        icon: game.icon,
                        cover: game.cover,
                        tags: game.tags,
                        comment: game.comment,
                    })
                    .collect(),
            })
            .collect(),
        wishlist_place: profile.wishlist.map(|place| selixyyap_model::chat::WishlistPlace {
            id: place.id,
            private: place.private,
        }),
        wishlist: Default::default(),
        board_asked: false,
        board_named: false,
        recent: Vec::new(),
        recent_asked: false,
        recent_came: false,
        handle: profile.username,
        id: profile.user_id,
        presence: None,
        activity: None,
        activities: Default::default(),
    }
}

fn button_emoji(row: &selixyyap_discord::components::Row) -> Vec<&str> {
    use selixyyap_discord::components::{Beside, Row};
    if let Row::Select { options, .. } = row {
        return options
            .iter()
            .filter_map(|option| option.emoji.as_deref())
            .collect();
    }
    let buttons = match row {
        Row::Buttons(buttons) => buttons.iter().collect(),
        Row::Text {
            beside: Some(Beside::Button(button)),
            ..
        } => vec![button],
        _ => Vec::new(),
    };
    buttons
        .into_iter()
        .filter_map(|button| button.emoji.as_deref())
        .collect()
}

pub(super) fn chat_card(
    discord: &Discord,
    server: Option<&selixyyap_discord::ready::Server>,
    card: &selixyyap_discord::components::Card,
) -> Card {
    use selixyyap_discord::components::{Beside as DiscordBeside, Row, Style};
    let button = |button: &selixyyap_discord::components::Button| CardButton {
        label: button.label.clone(),
        emoji: button.emoji.as_ref().map(|emoji| discord.render(server, emoji)),
        style: match button.style {
            Style::Primary => ButtonStyle::Primary,
            Style::Secondary => ButtonStyle::Secondary,
            Style::Success => ButtonStyle::Success,
            Style::Danger => ButtonStyle::Danger,
            Style::Link => ButtonStyle::Link,
            Style::Premium => ButtonStyle::Premium,
        },
        url: button.url.clone(),
        custom_id: button.custom_id.clone(),
        sku_id: button.sku_id.clone(),
        disabled: button.disabled,
    };
    Card {
        framed: card.framed,
        color: card.color,
        rows: card
            .rows
            .iter()
            .map(|row| match row {
                Row::Text { text, beside } => CardRow::Text {
                    text: discord.render(server, text),
                    beside: beside.as_ref().map(|beside| match beside {
                        DiscordBeside::Thumbnail(slot) => Beside::Thumbnail(*slot),
                        DiscordBeside::Button(each) => Beside::Button(button(each)),
                    }),
                },
                Row::Media(slot) => CardRow::Media(*slot),
                Row::Separator { divider, large } => CardRow::Separator {
                    divider: *divider,
                    large: *large,
                },
                Row::Buttons(buttons) => CardRow::Buttons(buttons.iter().map(button).collect()),
                Row::Select {
                    text,
                    disabled,
                    kind,
                    custom_id,
                    options,
                    defaults,
                    channel_types,
                    min_values,
                    max_values,
                } => CardRow::Select {
                    text: discord.render(server, text),
                    disabled: *disabled,
                    kind: *kind,
                    custom_id: custom_id.clone(),
                    options: options
                        .iter()
                        .map(|option| selixyyap_model::chat::CardOption {
                            label: option.label.clone(),
                            value: option.value.clone(),
                            description: option.description.clone(),
                            default: option.default,
                            emoji: option
                                .emoji
                                .as_ref()
                                .map(|emoji| discord.render(server, emoji)),
                        })
                        .collect(),
                    defaults: defaults.clone(),
                    channel_types: channel_types.clone(),
                    min_values: *min_values,
                    max_values: *max_values,
                },
                Row::Unknown => CardRow::Unknown,
            })
            .collect(),
    }
}

pub(super) fn chat_member(member: ListedMember) -> ChatMember {
    ChatMember {
        bot: member.bot,
        verified_app: member.verified_app,
        id: member.user_id,
        name: member.name,
        username: member.username,
        role: Role::Member,
        avatar: Some(member.avatar),
        decoration: member.decoration,
        nameplate: member.nameplate.map(Into::into),
        style: member.style.map(|style| Arc::new(style.into())),
        group: Some(member.group),
        group_icon: member.group_icon,
        role_icon: member.role_icon,
        presence: Some(discord::presence(member.presence)),
        color: member.color,
        activity: member.activity,
        activities: member.activities,
        roles: member.roles,
        timed_out_until: member.timed_out_until,
        tag: discord::server_tag(member.tag),
        boosting_since: member.boosting_since,
    }
}

pub(super) fn publish(
    channel: &mut OpenChannel,
    discord: &Discord,
    done: &UnboundedSender<Done>,
    events: &UnboundedSender<Event>,
) {
    if channel.focusing {
        return;
    }
    let messages = channel.publish(discord, done);
    let _ = events.send(Event::Timeline {
        room: channel.room.clone(),
        messages,
    });
}

pub(super) fn sent_id(item: &str) -> Option<&str> {
    item.strip_prefix("d:")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_emoji_of_an_embed_are_pictured() {
        let message = selixyyap_discord::message::parse(&serde_json::json!({
            "id": "1",
            "channel_id": "2",
            "type": 0,
            "content": "",
            "author": {"id": "3", "username": "ann"},
            "embeds": [{
                "title": "<:title:11>",
                "description": "<:text:12>",
                "fields": [{"name": "<:name:13>", "value": "<a:value:14>"}],
            }],
        }))
        .expect("a message");
        let ids: Vec<String> = custom_emoji(&message)
            .into_iter()
            .map(|emoji| emoji.id)
            .collect();
        assert_eq!(ids, ["11", "12", "13", "14"]);
    }

    #[test]
    fn an_animated_emoji_is_asked_for_as_an_animated_webp() {
        let moving = emoji_in("hi <a:party:7>");
        assert!(moving[0].animated);
        assert!(
            moving[0].picture.contains("/emojis/7.webp?") && moving[0].picture.ends_with("&animated=true"),
            "{}",
            moving[0].picture
        );
        let still = emoji_in("hi <:talk:8>");
        assert!(!still[0].animated);
        assert!(
            still[0].picture.contains("/emojis/8.png"),
            "{}",
            still[0].picture
        );
    }
}
