use super::{
    channels::SEARCH_PAUSE,
    channels::SharedPreviews,
    commands::NOT_DISCORD,
    render::{chat_badges, chat_profile, found_in, hits_in, with_previews},
    *,
};
use selixyyap_model::chat::{
    EventPreview, GiftPreview, InvitePreview, JoinedServer, MemberChange, Muting,
    NotificationChange, NotifyLevel, OAuthGuild, OAuthPreview, RelationshipChange,
};

pub(super) fn command(
    command: Command,
    discord: Result<&Discord, &str>,
    searches: &Arc<std::sync::atomic::AtomicU64>,
    previews: &SharedPreviews,
    events: &UnboundedSender<Event>,
) -> Option<Command> {
    if let Command::FindPeople { query } = &command {
        if let Ok(discord) = discord {
            let people = discord
                .find_people(query)
                .into_iter()
                .map(|person| Contact {
                    detail: if person.friend {
                        "Discord friend".into()
                    } else {
                        "On Discord".into()
                    },
                    id: person.id,
                    name: person.name,
                    avatar: Some(person.avatar),
                    discord: true,
                })
                .collect();
            let _ = events.send(Event::People {
                query: query.clone(),
                discord: true,
                people,
            });
        }
        return None;
    }
    if let Command::StartDm { id, discord: true } = command {
        let discord = match discord {
            Ok(discord) => discord,
            Err(why) => {
                let _ = events.send(Event::DmStarted(Err(why.into())));
                return None;
            }
        };
        let (discord, events) = (discord.clone(), events.clone());
        tokio::spawn(async move {
            let result = discord
                .open_dm(&id)
                .await
                .map(|channel| discord::room_id(selixyyap_discord::ready::PRIVATE, &channel))
                .map_err(|error| format!("Could not start the DM: {error}"));
            let _ = events.send(Event::DmStarted(result));
        });
        return None;
    }
    if let Command::Discord(DiscordCommand::RoleMembers { room, role }) = command {
        if let (Ok(discord), Some((guild, _))) = (discord, discord::parse_room(&room)) {
            let snapshot = discord.snapshots().borrow().clone();
            let server = snapshot.servers.iter().find(|server| server.id == guild);
            let mut members: Vec<ChatMember> = discord
                .members_with_role(guild, &role)
                .into_iter()
                .map(|user| ChatMember {
                    bot: false,
                    verified_app: false,
                    name: discord.name(guild, &user).unwrap_or_else(|| user.clone()),
                    username: discord.username(&user),
                    avatar: Some(discord.avatar(Some(guild), &user)),
                    decoration: None,
                    nameplate: None,
                    style: None,
                    color: server.and_then(|server| discord.color(server, &user)),
                    role: Role::Member,
                    group: None,
                    presence: None,
                    activity: None,
                    activities: Default::default(),
                    roles: discord.roles(guild, &user),
                    timed_out_until: None,
                    tag: None,
                    boosting_since: None,
                    id: user,
                    group_icon: None,
                    role_icon: None,
                })
                .collect();
            members.sort_by_key(|member| member.name.to_lowercase());
            let _ = events.send(Event::RoleMembers {
                name: server
                    .and_then(|server| server.role_names.get(&role))
                    .cloned()
                    .unwrap_or_else(|| "role".into()),
                color: server
                    .and_then(|server| server.role_colors.get(&role))
                    .map(|(_, color)| *color),
                room,
                role,
                members,
            });
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::SearchMembers { room, query }) = command {
        if let (Ok(discord), Some((guild, _))) = (discord, discord::parse_room(&room))
            && guild != selixyyap_discord::ready::PRIVATE
        {
            let (discord, events, guild) = (discord.clone(), events.clone(), guild.to_owned());
            let searches = searches.clone();
            let search = searches.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            tokio::spawn(async move {
                tokio::time::sleep(SEARCH_PAUSE).await;
                if searches.load(std::sync::atomic::Ordering::Relaxed) != search {
                    return;
                }
                let found = match discord.search_members(&guild, &query).await {
                    Ok(found) => found,
                    Err(error) => {
                        tracing::debug!(%error, "could not search Discord members");
                        return;
                    }
                };
                let snapshot = discord.snapshots().borrow().clone();
                let server = snapshot.servers.iter().find(|server| server.id == guild);
                let members = found
                    .into_iter()
                    .map(|user| ChatMember {
                        bot: false,
                        verified_app: false,
                        name: discord.name(&guild, &user).unwrap_or_else(|| user.clone()),
                        username: discord.username(&user),
                        avatar: Some(discord.avatar(Some(&guild), &user)),
                        decoration: None,
                        nameplate: None,
                        style: None,
                        color: server.and_then(|server| discord.color(server, &user)),
                        role: Role::Member,
                        group: None,
                        presence: None,
                        activity: None,
                        activities: Default::default(),
                        roles: discord.roles(&guild, &user),
                        timed_out_until: None,
                        tag: None,
                        boosting_since: None,
                        id: user,
                        group_icon: None,
                        role_icon: None,
                    })
                    .collect();
                let _ = events.send(Event::MemberMatches {
                    room,
                    query,
                    members,
                });
            });
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ActivityFeed) = command {
        match discord {
            Ok(discord) => {
                tokio::spawn(activity_feed(discord.clone(), events.clone()));
            }
            Err(_) => {
                let _ = events.send(Event::ActivityFeed(Arc::default()));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ActivityPeople { room, users }) = command {
        if let (Ok(discord), Some((guild, channel))) = (discord, discord::parse_room(&room)) {
            let (discord, events) = (discord.clone(), events.clone());
            let (guild, channel) = (guild.to_owned(), channel.to_owned());
            tokio::spawn(async move {
                let people = discord.activity_people(&guild, &channel, &users).await;
                let _ = events.send(Event::ActivityPeople {
                    room,
                    people: people.into(),
                });
            });
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Profile {
        room,
        user,
        effect,
        frame,
    }) = command
    {
        match (discord, discord::parse_room(&room)) {
            (Ok(discord), Some((guild, _))) => {
                let (discord, events, guild) = (discord.clone(), events.clone(), guild.to_owned());
                tokio::spawn(async move {
                    let framed = |profile: selixyyap_discord::profile::Profile| {
                        let kept = profile
                            .frame
                            .as_deref()
                            .filter(|_| frame)
                            .and_then(|sku| discord.kept_frame(sku))
                            .flatten();
                        let mut shown = chat_profile(&discord, &guild, profile);
                        if let Some(kept) = kept {
                            shown.frame = Some(Arc::new((&*kept).into()));
                        }
                        shown
                    };
                    let kept = |profile| {
                        let _ = events.send(Event::KeptProfile {
                            user: user.clone(),
                            profile: framed(profile),
                        });
                    };
                    let profile = match discord.profile(&guild, &user, kept).await {
                        Ok(profile) => profile,
                        Err(error) => {
                            tracing::warn!(%error, "could not fetch a Discord profile");
                            let _ = events.send(Event::Profile {
                                user,
                                result: Err(error.to_string()),
                            });
                            return;
                        }
                    };
                    let effect = profile.effect.clone().filter(|_| effect);
                    let frame_sku = profile
                        .frame
                        .clone()
                        .filter(|sku| frame && discord.kept_frame(sku).is_none());
                    let mut badges = profile.badges.clone();
                    let palette = palette_avatar(&profile);
                    let _ = events.send(Event::Profile {
                        user: user.clone(),
                        result: Ok(framed(profile)),
                    });
                    let effect_events = events.clone();
                    let effect_discord = discord.clone();
                    let effect_task = async move {
                        let Some(sku) = effect else { return };
                        match effect_discord.profile_effect(&sku).await {
                            Ok(Some(effect)) => {
                                let _ = effect_events
                                    .send(Event::ProfileEffect(Arc::new((&*effect).into())));
                            }
                            Ok(None) => {}
                            Err(error) => {
                                tracing::warn!(%error, "could not fetch a Discord profile effect");
                            }
                        }
                    };
                    let badges_task = async {
                        if discord.badge_levels(&guild, &user, &mut badges).await {
                            let _ = events.send(Event::BadgeLevels {
                                user: user.clone(),
                                badges: chat_badges(std::mem::take(&mut badges)),
                            });
                        }
                    };
                    let note_task = async {
                        if let Ok(note) = discord.note(&user).await {
                            let _ = events.send(Event::Note {
                                user: user.clone(),
                                result: Ok(note),
                            });
                        }
                    };
                    let frame_task = async {
                        let Some(sku) = frame_sku else { return };
                        match discord.profile_frame(&sku).await {
                            Ok(Some(shop)) => {
                                let _ = events.send(Event::ProfileFrame {
                                    user: user.clone(),
                                    frame: Arc::new((&*shop).into()),
                                });
                            }
                            Ok(None) => {}
                            Err(error) => {
                                tracing::warn!(%error, "could not fetch a Discord profile frame");
                            }
                        }
                    };
                    let theme_task = async {
                        let Some(url) = palette else { return };
                        let theme = match discord.download(&url, AVATAR_LIMIT).await {
                            Ok(bytes) => avatar_theme(&bytes),
                            Err(error) => {
                                tracing::warn!(%error, "could not fetch an avatar for its colours");
                                None
                            }
                        };
                        if let Some(theme) = theme {
                            let _ = events.send(Event::ProfileTheme {
                                user: user.clone(),
                                theme,
                            });
                        }
                    };
                    tokio::join!(effect_task, badges_task, note_task, frame_task, theme_task);
                });
            }
            (discord, _) => {
                let _ = events.send(Event::Profile {
                    user,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Friend { user, add }) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = if add {
                        discord.befriend(&user).await
                    } else {
                        discord.remove_friend_request(&user).await
                    };
                    if let Err(error) = result {
                        tracing::warn!(
                            error = format!("{error:#}"),
                            "could not change a friend request"
                        );
                        let _ = events.send(Event::Error(format!(
                            "Could not {} the friend request: {error}",
                            if add { "send or accept" } else { "remove" }
                        )));
                    }
                });
            }
            Err(why) => {
                let _ = events.send(Event::Error(why.into()));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::AddFriend { username }) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .add_friend_by_username(&username)
                        .await
                        .map(|()| username)
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not send a friend request by username"
                            );
                            error.to_string()
                        });
                    let _ = events.send(Event::FriendAdded(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::FriendAdded(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::PlacesUsed) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .places_used()
                        .await
                        .map(places_used)
                        .map_err(|error| error.to_string());
                    let _ = events.send(Event::PlacesUsed(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::PlacesUsed(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::SetCustomStatus(custom)) = command {
        match discord {
            Ok(discord) => {
                let events = events.clone();
                let custom = custom.map(|custom| selixyyap_discord::settings::CustomStatus {
                    text: custom.text,
                    emoji_name: custom.emoji,
                    emoji_id: custom.emoji_id,
                    expires_at_ms: custom.expires_at_ms,
                });
                let change = discord.set_custom_status(custom);
                tokio::spawn(async move {
                    let result = change.await.map_err(|error| {
                        tracing::warn!(
                            error = format!("{error:#}"),
                            "could not set the custom status"
                        );
                        error.to_string()
                    });
                    let _ = events.send(Event::CustomStatusSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::CustomStatusSet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Reconnect) = command {
        if let Ok(discord) = discord {
            discord.reconnect();
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Inactive { since, show_idle }) = command {
        if let Ok(discord) = discord {
            discord.set_inactive(since, show_idle);
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::SoundboardVolume(volume)) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .set_soundboard_volume(volume)
                        .await
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not change the soundboard volume"
                            );
                            error.to_string()
                        });
                    let _ = events.send(Event::SoundboardVolumeSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::SoundboardVolumeSet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::AfkTimeout(seconds)) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord.set_afk_timeout(seconds).await.map_err(|error| {
                        tracing::warn!(
                            error = format!("{error:#}"),
                            "could not change the mobile notification delay"
                        );
                        error.to_string()
                    });
                    let _ = events.send(Event::AfkTimeoutSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::AfkTimeoutSet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::SetClientTheme { standard, client }) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .set_client_theme(standard, client.as_ref())
                        .await
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not change the client theme"
                            );
                            error.to_string()
                        });
                    let _ = events.send(Event::ClientThemeSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::ClientThemeSet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::SoundCatalog) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = match crate::soundboard::Catalog::load(&discord).await {
                        Ok(catalog) => Ok(catalog.groups(&discord.snapshots().borrow()).into()),
                        Err(error) => {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not list the soundboard's sounds"
                            );
                            Err(error.to_string())
                        }
                    };
                    let _ = events.send(Event::SoundCatalog(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::SoundCatalog(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::SetJoinSound { server, sound }) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let sound = sound
                        .as_ref()
                        .map(|(id, guild)| (id.as_str(), guild.as_deref()));
                    let result = discord
                        .set_join_sound(server.as_deref(), sound)
                        .await
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not change the join sound"
                            );
                            error.to_string()
                        });
                    let _ = events.send(Event::JoinSoundSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::JoinSoundSet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Display(edit)) = command {
        match discord {
            Ok(discord) => {
                let events = events.clone();
                let change = discord.set_display(edit);
                tokio::spawn(async move {
                    let result = change.await.map_err(|error| {
                        tracing::warn!(
                            error = format!("{error:#}"),
                            "could not change the display settings"
                        );
                        error.to_string()
                    });
                    let _ = events.send(Event::DisplaySet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::DisplaySet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::StreamPreviews(shown)) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord.set_stream_previews(shown).await.map_err(|error| {
                        tracing::warn!(
                            error = format!("{error:#}"),
                            "could not change the stream previews"
                        );
                        error.to_string()
                    });
                    let _ = events.send(Event::StreamPreviewsSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::StreamPreviewsSet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ShowGame(shown)) = command {
        match discord {
            Ok(discord) => {
                let events = events.clone();
                let change = discord.set_show_game(shown);
                tokio::spawn(async move {
                    let result = change.await.map_err(|error| {
                        tracing::warn!(
                            error = format!("{error:#}"),
                            "could not change sharing the game played"
                        );
                        error.to_string()
                    });
                    let _ = events.send(Event::ShowGameSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::ShowGameSet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::CountDevices) = command {
        if let Ok(discord) = discord {
            let events = events.clone();
            let discord = discord.clone();
            tokio::spawn(async move {
                match discord.device_count().await {
                    Ok(count) => {
                        let _ = events.send(Event::DevicesCounted(count));
                    }
                    Err(error) => tracing::warn!(
                        error = format!("{error:#}"),
                        "could not count the logged-in devices"
                    ),
                }
            });
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ReadStanding) = command {
        if let Ok(discord) = discord {
            let events = events.clone();
            let discord = discord.clone();
            tokio::spawn(async move {
                match discord.account_standing().await {
                    Ok(state) => {
                        let _ = events.send(Event::StandingRead(state));
                    }
                    Err(error) => tracing::warn!(
                        error = format!("{error:#}"),
                        "could not read the account standing"
                    ),
                }
            });
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::DeveloperMode(on)) = command {
        match discord {
            Ok(discord) => {
                let events = events.clone();
                let discord = discord.clone();
                tokio::spawn(async move {
                    let result = discord.set_developer_mode(on).await.map_err(|error| {
                        tracing::warn!(
                            error = format!("{error:#}"),
                            "could not change Developer Mode"
                        );
                        error.to_string()
                    });
                    let _ = events.send(Event::DeveloperModeSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::DeveloperModeSet(Err(why.into())));
            }
        }
        return None;
    }
    let timed = match &command {
        Command::Discord(DiscordCommand::SetStatus(status)) => Some((status.clone(), None)),
        Command::Discord(DiscordCommand::SetStatusUntil { status, until_ms }) => {
            Some((status.clone(), Some(*until_ms)))
        }
        _ => None,
    };
    if let Some((status, until_ms)) = timed {
        match discord {
            Ok(discord) => {
                let events = events.clone();
                let change: std::pin::Pin<Box<dyn std::future::Future<Output = _> + Send>> =
                    match until_ms {
                        Some(until_ms) => Box::pin(discord.set_status_until(&status, until_ms)),
                        None => Box::pin(discord.set_status(&status)),
                    };
                tokio::spawn(async move {
                    let result = change.await.map_err(|error| {
                        tracing::warn!(error = format!("{error:#}"), "could not set the status");
                        error.to_string()
                    });
                    let _ = events.send(Event::StatusSet(result));
                });
            }
            Err(why) => {
                let _ = events.send(Event::StatusSet(Err(why.into())));
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::DeclineCall { room }) = command {
        if let (Ok(discord), Some((_, channel))) = (discord, discord::parse_room(&room)) {
            let (discord, events, channel) = (discord.clone(), events.clone(), channel.to_owned());
            tokio::spawn(async move {
                if let Err(error) = discord.decline(&channel).await {
                    let _ = events.send(Event::RoomError {
                        room,
                        message: format!("Could not decline the call: {error}"),
                    });
                }
            });
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::AnswerRequest { room, accept }) = command {
        match (discord, discord::parse_room(&room)) {
            (Ok(discord), Some((_, channel))) => {
                let (discord, events, channel) =
                    (discord.clone(), events.clone(), channel.to_owned());
                tokio::spawn(async move {
                    if let Err(error) = discord.answer_request(&channel, accept).await {
                        let _ = events.send(Event::RoomError {
                            room,
                            message: format!(
                                "Could not {} the message request: {error}",
                                if accept { "accept" } else { "ignore" }
                            ),
                        });
                    }
                });
            }
            (discord, _) => {
                let _ = events.send(Event::RoomError {
                    room,
                    message: discord.err().unwrap_or(NOT_DISCORD).into(),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Pins { room }) = command {
        let place = discord::parse_room(&room)
            .map(|(guild, channel)| (guild.to_owned(), channel.to_owned()));
        match (discord, place) {
            (Ok(discord), Some((guild, channel))) => {
                let (discord, events) = (discord.clone(), events.clone());
                let previews = previews.clone();
                tokio::spawn(async move {
                    let pins = match discord.pins(&guild, &channel).await {
                        Ok(pins) => pins,
                        Err(error) => {
                            tracing::warn!(error = format!("{error:#}"), "could not list pins");
                            let result = Err(error.to_string());
                            let _ = events.send(Event::Pins { room, result });
                            return;
                        }
                    };
                    let mut found = found_in(&discord, &room, &pins);
                    let _ = events.send(Event::Pins {
                        room: room.clone(),
                        result: Ok(found.clone()),
                    });
                    with_previews(&discord, &previews, &pins, &mut found).await;
                    let _ = events.send(Event::Pins {
                        room,
                        result: Ok(found),
                    });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::Pins {
                    room,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Threads {
        room,
        query,
        offset,
    }) = command
    {
        let place = discord::parse_room(&room)
            .map(|(guild, channel)| (guild.to_owned(), channel.to_owned()));
        match (discord, place) {
            (Ok(discord), Some((guild, channel))) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let mut starters = vec![];
                    let result = match discord
                        .threads(&guild, &channel, query.as_deref(), offset)
                        .await
                    {
                        Ok(page) => {
                            let snapshot = discord.snapshots().borrow().clone();
                            let names = snapshot.names.read();
                            let threads = snapshot
                                .servers
                                .iter()
                                .find(|server| server.id == guild)
                                .map(|server| {
                                    starters = post_starters(server, &names, &page.starters);
                                    page.threads
                                        .iter()
                                        .filter_map(|thread| {
                                            discord::listed_thread(
                                                server,
                                                &names,
                                                thread,
                                                Default::default(),
                                            )
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            Ok((threads, page.more))
                        }
                        Err(error) => {
                            tracing::warn!(error = format!("{error:#}"), "could not list threads");
                            Err(format!("Couldn't load the threads: {error}"))
                        }
                    };
                    let _ = events.send(Event::Threads {
                        room,
                        query,
                        offset,
                        result,
                        starters,
                    });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::Threads {
                    room,
                    query,
                    offset,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                    starters: vec![],
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::StartThread {
        room,
        message,
        name,
        private,
        location,
    }) = command
    {
        let place = discord::parse_room(&room)
            .map(|(guild, channel)| (guild.to_owned(), channel.to_owned()));
        let message = message
            .as_deref()
            .and_then(|item| item.strip_prefix("d:"))
            .map(str::to_owned);
        match (discord, place) {
            (Ok(discord), Some((guild, channel))) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .start_thread(
                            &guild,
                            &channel,
                            message.as_deref(),
                            &name,
                            private,
                            location,
                        )
                        .await
                        .map(|thread| discord::room_id(&guild, &thread))
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not start a thread"
                            );
                            format!("Couldn't start the thread: {error}")
                        });
                    let _ = events.send(Event::ThreadStarted { room, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::ThreadStarted {
                    room,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::PostInForum {
        room,
        title,
        tags,
        body,
        files,
    }) = command
    {
        let place =
            discord::parse_room(&room).map(|(guild, forum)| (guild.to_owned(), forum.to_owned()));
        match (discord, place) {
            (Ok(discord), Some((guild, forum))) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = async {
                        let mut read = Vec::with_capacity(files.len());
                        for file in files {
                            let name = file
                                .path
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            let data = tokio::fs::read(&file.path)
                                .await
                                .map_err(|_| format!("SelixyYap could not read {name}."))?;
                            read.push((
                                super::open_channel::upload_name(&name, file.spoiler),
                                data,
                            ));
                        }
                        discord
                            .post_in_forum(&guild, &forum, &title, &tags, &body, read)
                            .await
                            .map(|post| discord::room_id(&guild, &post))
                            .map_err(|error| {
                                tracing::warn!(
                                    error = format!("{error:#}"),
                                    "could not post in a forum"
                                );
                                format!("Couldn't create the post: {error}")
                            })
                    }
                    .await;
                    let _ = events.send(Event::ForumPosted { room, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::ForumPosted {
                    room,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ViewForum { room }) = &command {
        if let (Ok(discord), Some((guild, forum))) = (discord, discord::parse_room(room)) {
            discord.view(guild, None);
            let topic = super::render::forum_topic(discord, guild, forum);
            let _ = events.send(Event::Topic {
                room: room.clone(),
                topic,
            });
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Posts { room, posts }) = command {
        let place =
            discord::parse_room(&room).map(|(guild, forum)| (guild.to_owned(), forum.to_owned()));
        match (discord, place) {
            (Ok(discord), Some((guild, forum))) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let ids: Vec<&str> = posts
                        .iter()
                        .filter_map(|post| Some(discord::parse_room(post)?.1))
                        .collect();
                    let result = match discord.posts(&guild, &forum, &ids).await {
                        Ok(found) => {
                            let snapshot = discord.snapshots().borrow().clone();
                            let names = snapshot.names.read();
                            Ok(snapshot
                                .servers
                                .iter()
                                .find(|server| server.id == guild)
                                .map(|server| post_starters(server, &names, &found))
                                .unwrap_or_default())
                        }
                        Err(error) => {
                            tracing::warn!(error = format!("{error:#}"), "could not load posts");
                            Err(format!("Couldn't load the posts: {error}"))
                        }
                    };
                    let _ = events.send(Event::Posts { room, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::Posts {
                    room,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::CloseThreads) = command {
        if let Ok(discord) = discord {
            discord.forget_listed_threads();
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::Search {
        place,
        query,
        offset,
    }) = command
    {
        let scope = discord::parse_room(&place)
            .map(|(guild, channel)| (guild.to_owned(), Some(channel.to_owned())))
            .or_else(|| discord::parse_server(&place).map(|guild| (guild.to_owned(), None)));
        match (discord, scope) {
            (Ok(discord), Some((guild, channel))) => {
                let (discord, events) = (discord.clone(), events.clone());
                let previews = previews.clone();
                tokio::spawn(async move {
                    let result = match discord
                        .search(&guild, channel.as_deref(), &query, offset)
                        .await
                    {
                        Ok(page) => {
                            let mut hits = hits_in(&discord, &guild, &page.messages);
                            let mut found: Vec<_> = hits
                                .iter_mut()
                                .map(|hit| std::mem::take(&mut hit.message))
                                .collect();
                            with_previews(&discord, &previews, &page.messages, &mut found).await;
                            for (hit, message) in hits.iter_mut().zip(found) {
                                hit.message = message;
                            }
                            Ok((page.total, hits))
                        }
                        Err(error) => {
                            tracing::warn!(error = format!("{error:#}"), "could not search");
                            Err(error.to_string())
                        }
                    };
                    let _ = events.send(Event::Found {
                        place,
                        query,
                        offset,
                        result,
                    });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::Found {
                    place,
                    query,
                    offset,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::AddToGroup { room, users }) = command {
        let discord = match discord {
            Ok(discord) => discord.clone(),
            Err(why) => {
                let _ = events.send(Event::GroupChanged(Err(why.into())));
                return None;
            }
        };
        let events = events.clone();
        tokio::spawn(async move {
            let channel = room
                .as_deref()
                .and_then(discord::parse_room)
                .map(|(_, channel)| channel.to_owned());
            let result = match (&room, channel) {
                (Some(room), Some(channel)) => discord
                    .add_to_group(&channel, &users)
                    .await
                    .map(|()| room.clone()),
                (Some(_), None) => Err(anyhow::anyhow!(NOT_DISCORD)),
                (None, _) => discord
                    .create_group(&users)
                    .await
                    .map(|channel| discord::room_id(selixyyap_discord::ready::PRIVATE, &channel)),
            };
            let result = result.map_err(|error| {
                tracing::warn!(error = format!("{error:#}"), "could not add to a group DM");
                if room.is_some() {
                    format!("Could not add them: {error}")
                } else {
                    format!("Could not make the group: {error}")
                }
            });
            let _ = events.send(Event::GroupChanged(result));
        });
        return None;
    }
    if let Command::Discord(DiscordCommand::CreateInvite {
        room,
        max_age,
        max_uses,
    }) = command
    {
        let channel = discord::parse_room(&room).map(|(_, channel)| channel.to_owned());
        match (discord, channel) {
            (Ok(discord), Some(channel)) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .create_invite(&channel, max_age, max_uses)
                        .await
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not make an invite"
                            );
                            format!("Could not make an invite: {error}")
                        });
                    let _ = events.send(Event::InviteMade { room, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::InviteMade {
                    room,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::SendInvite { user, room }) = command {
        let channel = discord::parse_room(&room).map(|(_, channel)| channel.to_owned());
        match (discord, channel) {
            (Ok(discord), Some(channel)) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord.send_invite(&user, &channel).await.map_err(|error| {
                        tracing::warn!(error = format!("{error:#}"), "could not send an invite");
                        format!("Couldn't send the invite: {error}")
                    });
                    let _ = events.send(Event::InviteSent { user, room, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::InviteSent {
                    user,
                    room,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ResolveInvite { code, typed }) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .invite(&code, typed.as_deref())
                        .await
                        .map(|preview| invite_preview(&preview))
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not look up an invite"
                            );
                            error.to_string()
                        });
                    let _ = events.send(Event::InviteResolved { code, result });
                });
            }
            Err(error) => {
                let _ = events.send(Event::InviteResolved {
                    code,
                    result: Err(error.into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::CreateServer {
        name,
        template,
        icon,
    }) = command
    {
        server_create::create_server(name, template, icon, discord, events);
        return None;
    }
    if let Command::Discord(DiscordCommand::JoinServer { preview, from_link }) = command {
        let code = preview.code.clone();
        let invite = discord::parse_room(&preview.room).map(|(guild, channel)| {
            selixyyap_discord::invite::Preview {
                code: preview.code.clone(),
                guild: guild.to_owned(),
                name: preview.name.clone(),
                icon: preview.icon.clone(),
                channel: channel.to_owned(),
                channel_name: preview.channel.clone(),
                channel_type: preview.channel_type,
                members: preview.members,
                online: preview.online,
            }
        });
        match (discord, invite) {
            (Ok(discord), Some(invite)) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    use selixyyap_discord::invite::JoinFrom;
                    let from = if from_link {
                        JoinFrom::Link
                    } else {
                        JoinFrom::Dialog
                    };
                    let captchas = events.clone();
                    let result = discord
                        .join_invite(&invite, from, |page| {
                            let _ = captchas.send(Event::JoinCaptcha {
                                code: invite.code.clone(),
                                page: page.to_owned(),
                            });
                        })
                        .await
                        .map(|joined| JoinedServer {
                            server: discord::server_id(&joined.guild),
                            room: discord::room_id(&joined.guild, &joined.channel),
                            form: joined.verification_form,
                        })
                        .map_err(|error| {
                            tracing::warn!(error = format!("{error:#}"), "could not join a server");
                            format!("Couldn't join the server: {error}")
                        });
                    let _ = events.send(Event::ServerJoined { code, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::ServerJoined {
                    code,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ResolveEvent { guild, event }) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .scheduled_event(&guild, &event)
                        .await
                        .map(|preview| event_preview(&preview))
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not look up a scheduled event"
                            );
                            error.to_string()
                        });
                    let _ = events.send(Event::EventResolved { event, result });
                });
            }
            Err(error) => {
                let _ = events.send(Event::EventResolved {
                    event,
                    result: Err(error.into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::CreateEvent {
        guild,
        name,
        location,
        starts_ms,
        ends_ms,
    }) = command
    {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .create_event(&guild, &name, &location, starts_ms, ends_ms)
                        .await
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not create a scheduled event"
                            );
                            format!("Couldn't create the event: {error}")
                        });
                    let _ = events.send(Event::EventCreated { result });
                });
            }
            Err(error) => {
                let _ = events.send(Event::EventCreated {
                    result: Err(error.into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::SetEventInterest {
        preview,
        interested,
    }) = command
    {
        let event = preview.event.clone();
        let guild = preview.guild.clone();
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .set_event_interest(&guild, &event, interested)
                        .await
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not change event interest"
                            );
                            format!("Couldn't change your interest: {error}")
                        });
                    let _ = events.send(Event::EventInterestSet {
                        event,
                        interested,
                        result,
                    });
                });
            }
            Err(error) => {
                let _ = events.send(Event::EventInterestSet {
                    event,
                    interested,
                    result: Err(error.into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ResolveGift { code }) = command {
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .gift(&code)
                        .await
                        .map(gift_preview)
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not look up a gift"
                            );
                            error.to_string()
                        });
                    let _ = events.send(Event::GiftResolved { code, result });
                });
            }
            Err(error) => {
                let _ = events.send(Event::GiftResolved {
                    code,
                    result: Err(error.into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::RedeemGift { code, room }) = command {
        let channel = room
            .as_deref()
            .and_then(discord::parse_room)
            .map(|(_, channel)| channel.to_owned());
        match discord {
            Ok(discord) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .redeem_gift(&code, channel.as_deref())
                        .await
                        .map_err(|error| {
                            tracing::warn!(error = format!("{error:#}"), "could not redeem a gift");
                            format!("Couldn't redeem the gift: {error}")
                        });
                    let _ = events.send(Event::GiftRedeemed { code, result });
                });
            }
            Err(error) => {
                let _ = events.send(Event::GiftRedeemed {
                    code,
                    result: Err(error.into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::ResolveOAuth { query }) = command {
        let request = selixyyap_discord::oauth::Request::parse(&query);
        match (discord, request) {
            (Ok(discord), Some(request)) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .oauth_preview(&request)
                        .await
                        .map(|preview| oauth_preview(&query, &preview, &request))
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not look up an authorization"
                            );
                            error.to_string()
                        });
                    let _ = events.send(Event::OAuthResolved { query, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::OAuthResolved {
                    query,
                    result: Err(discord
                        .err()
                        .unwrap_or("That isn't an authorization link.")
                        .into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::AuthorizeOAuth { query, guild }) = command {
        let request = selixyyap_discord::oauth::Request::parse(&query);
        match (discord, request) {
            (Ok(discord), Some(request)) => {
                let (discord, events) = (discord.clone(), events.clone());
                tokio::spawn(async move {
                    let result = discord
                        .authorize_oauth(&request, guild.as_deref())
                        .await
                        .map_err(|error| {
                            tracing::warn!(
                                error = format!("{error:#}"),
                                "could not authorize an application"
                            );
                            format!("Couldn't authorize it: {error}")
                        });
                    let _ = events.send(Event::OAuthAuthorized { query, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::OAuthAuthorized {
                    query,
                    result: Err(discord
                        .err()
                        .unwrap_or("That isn't an authorization link.")
                        .into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(DiscordCommand::OpenThread { room, beside }) = command {
        let place =
            discord::parse_room(&room).map(|(guild, thread)| (guild.to_owned(), thread.to_owned()));
        match (discord, place) {
            (Ok(discord), Some((guild, thread))) => {
                let (discord, events) = (discord.clone(), events.clone());
                let listed = discord.listed_thread(&thread);
                tokio::spawn(async move {
                    let result = discord
                        .open_thread(&guild, &thread, listed, beside)
                        .await
                        .map_err(|error| {
                            tracing::warn!(error = format!("{error:#}"), "could not open a thread");
                            format!("Couldn't open the thread: {error}")
                        });
                    let _ = events.send(Event::ThreadOpened { room, result });
                });
            }
            (discord, _) => {
                let _ = events.send(Event::ThreadOpened {
                    room,
                    result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
                });
            }
        }
        return None;
    }
    if let Command::Discord(
        command @ (DiscordCommand::LeaveServer { .. } | DiscordCommand::LeaveGroup { .. }),
    ) = command
    {
        leave(command, discord, events);
        return None;
    }
    if let Command::Discord(
        command @ (DiscordCommand::CreateChannel { .. }
        | DiscordCommand::ChannelSettings { .. }
        | DiscordCommand::EditChannel { .. }
        | DiscordCommand::DeleteChannel { .. }),
    ) = command
    {
        manage_channel(command, discord, events);
        return None;
    }
    if let Command::Discord(
        command @ (DiscordCommand::Relationship { .. }
        | DiscordCommand::Note { .. }
        | DiscordCommand::SetNote { .. }
        | DiscordCommand::SetNickname { .. }
        | DiscordCommand::CloseDm { .. }
        | DiscordCommand::Mute { .. }
        | DiscordCommand::Notifications { .. }
        | DiscordCommand::PinChannel { .. }
        | DiscordCommand::MoveChannels { .. }
        | DiscordCommand::SetServerList { .. }
        | DiscordCommand::FollowChannel { .. }
        | DiscordCommand::ShowAllChannels { .. }
        | DiscordCommand::JoinThread { .. }
        | DiscordCommand::Member { .. }),
    ) = command
    {
        change_person(command, discord, events);
        return None;
    }
    Some(command)
}

const AVATAR_LIMIT: usize = 1 << 20;

fn palette_avatar(profile: &selixyyap_discord::profile::Profile) -> Option<String> {
    let url = &profile.avatar;
    let sized = match url.split_once("?size=") {
        Some((bare, _)) => format!("{bare}?size=80"),
        None => url.clone(),
    };
    (profile.theme.is_none() && profile.premium_type == Some(2)).then_some(sized)
}

fn avatar_theme(bytes: &[u8]) -> Option<[u32; 2]> {
    let picture = image::load_from_memory(bytes).ok()?.to_rgba8();
    let colours = selixyyap_media::colour_palette::palette(
        picture.as_raw(),
        selixyyap_media::dominant_colour::Order::Rgba,
        5,
    );
    match colours[..] {
        [first, second, ..] => Some([first, second]),
        _ => None,
    }
}

fn from_dialog(change: &MemberChange) -> bool {
    !matches!(
        change,
        MemberChange::Role { .. }
            | MemberChange::Timeout { until_ms: None, .. }
            | MemberChange::ServerMute(_)
            | MemberChange::ServerDeafen(_)
            | MemberChange::Move(_)
    )
}

fn leave(
    command: DiscordCommand,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) {
    let (place, target) = match command {
        DiscordCommand::LeaveServer { server } => {
            let guild = discord::parse_server(&server).map(str::to_owned);
            (server, guild.map(|guild| (guild, None)))
        }
        DiscordCommand::LeaveGroup { room, silent } => {
            let channel = discord::parse_room(&room)
                .filter(|(guild, _)| *guild == discord::DM_GUILD)
                .map(|(_, channel)| channel.to_owned());
            (room, channel.map(|channel| (channel, Some(silent))))
        }
        _ => return,
    };
    let (discord, (id, silent)) = match (discord, target) {
        (Ok(discord), Some(target)) => (discord.clone(), target),
        (discord, _) => {
            let _ = events.send(Event::Left {
                place,
                result: Err(discord.err().unwrap_or(NOT_DISCORD).into()),
            });
            return;
        }
    };
    let events = events.clone();
    tokio::spawn(async move {
        let (result, what) = match silent {
            None => (discord.leave_server(&id).await, "server"),
            Some(silent) => (discord.leave_group(&id, silent).await, "group"),
        };
        let result = result.map_err(|error| {
            tracing::warn!(error = format!("{error:#}"), what, "could not leave");
            format!("Couldn't leave the {what}: {error}")
        });
        let _ = events.send(Event::Left { place, result });
    });
}

fn manage_channel(
    command: DiscordCommand,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) {
    use selixyyap_model::chat::{ChannelKind, ChannelSettings};
    let discord = match discord {
        Ok(discord) => discord.clone(),
        Err(why) => {
            let _ = events.send(match command {
                DiscordCommand::ChannelSettings { room } => Event::ChannelLoaded {
                    room,
                    result: Err(why.into()),
                },
                _ => Event::ChannelSaved(Err(why.into())),
            });
            return;
        }
    };
    let events = events.clone();
    let channel = |room: &str| discord::parse_room(room).map(|(_, channel)| channel.to_owned());
    let settings = |settings: &ChannelSettings| selixyyap_discord::service::ChannelSettings {
        name: settings.name.clone(),
        topic: settings.topic.clone(),
        slowmode: settings.slowmode,
        nsfw: settings.nsfw,
    };
    tokio::spawn(async move {
        let (result, what) = match command {
            DiscordCommand::ChannelSettings { room } => {
                let result = match channel(&room) {
                    Some(id) => discord
                        .channel_settings(&id)
                        .await
                        .map(|known| ChannelSettings {
                            name: known.name,
                            topic: known.topic,
                            slowmode: known.slowmode,
                            nsfw: known.nsfw,
                        })
                        .map_err(|error| format!("Couldn't load the channel: {error}")),
                    None => Err(NOT_DISCORD.into()),
                };
                let _ = events.send(Event::ChannelLoaded { room, result });
                return;
            }
            DiscordCommand::CreateChannel {
                server,
                kind,
                parent,
                copy_of,
                settings: chosen,
                private,
            } => {
                let guild = discord::parse_server(&server)
                    .unwrap_or_default()
                    .to_owned();
                let code = match kind {
                    ChannelKind::Text => 0,
                    ChannelKind::Voice => 2,
                    ChannelKind::Category => 4,
                    ChannelKind::Announcement => 5,
                    ChannelKind::Forum => 15,
                };
                let parent = parent.as_deref().and_then(channel);
                let copy_of = copy_of.as_deref().and_then(channel);
                let chosen = settings(&chosen);
                let made = discord
                    .stepping_up(|| {
                        discord.create_channel(
                            &guild,
                            code,
                            parent.as_deref(),
                            copy_of.as_deref(),
                            &chosen,
                            private,
                        )
                    })
                    .await
                    .map(|id| Some(discord::room_id(&guild, &id)));
                (made, "make the channel")
            }
            DiscordCommand::EditChannel {
                room,
                kind,
                settings: chosen,
            } => {
                let chosen = settings(&chosen);
                let result = match channel(&room) {
                    Some(id) => discord
                        .stepping_up(|| {
                            discord.edit_channel(&id, kind == ChannelKind::Text, &chosen)
                        })
                        .await
                        .map(|()| None),
                    None => Err(anyhow::anyhow!(NOT_DISCORD)),
                };
                (result, "save the channel")
            }
            DiscordCommand::DeleteChannel { room } => {
                let result = match channel(&room) {
                    Some(id) => discord
                        .stepping_up(|| discord.delete_channel(&id))
                        .await
                        .map(|()| None),
                    None => Err(anyhow::anyhow!(NOT_DISCORD)),
                };
                (result, "delete the channel")
            }
            _ => return,
        };
        let result = result.map_err(|error| {
            tracing::warn!(error = format!("{error:#}"), "could not {what}");
            format!("Couldn't {what}: {error}")
        });
        let _ = events.send(Event::ChannelSaved(result));
    });
}

fn mute(muting: Muting) -> (bool, Option<u64>) {
    match muting {
        Muting::Off => (false, None),
        Muting::Minutes(minutes) => (true, Some(u64::from(minutes) * 60)),
        Muting::Always => (true, None),
    }
}

fn notification_change(change: NotificationChange) -> selixyyap_discord::notifications::Change {
    use selixyyap_discord::notifications::{Change, Level};
    match change {
        NotificationChange::Mute(muting) => {
            let (muted, seconds) = mute(muting);
            Change::Mute { muted, seconds }
        }
        NotificationChange::Level(level) => Change::Level(level.map(|level| match level {
            NotifyLevel::All => Level::All,
            NotifyLevel::Mentions => Level::Mentions,
            NotifyLevel::Nothing => Level::Nothing,
        })),
        NotificationChange::HideMuted(on) => Change::HideMutedChannels(on),
        NotificationChange::SuppressEveryone(on) => Change::SuppressEveryone(on),
        NotificationChange::SuppressRoles(on) => Change::SuppressRoles(on),
    }
}

fn change_person(
    command: DiscordCommand,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) {
    let discord = match discord {
        Ok(discord) => discord.clone(),
        Err(why) => {
            let _ = events.send(match command {
                DiscordCommand::Note { user } => Event::Note {
                    user,
                    result: Err(why.into()),
                },
                DiscordCommand::SetNote { .. } | DiscordCommand::SetNickname { .. } => {
                    Event::PersonSaved(Err(why.into()))
                }
                DiscordCommand::Member { change, .. } if from_dialog(&change) => {
                    Event::PersonSaved(Err(why.into()))
                }
                _ => Event::Error(why.into()),
            });
            return;
        }
    };
    let events = events.clone();
    let channel = |room: &str| {
        discord::parse_room(room)
            .map(|(_, channel)| channel.to_owned())
            .unwrap_or_default()
    };
    tokio::spawn(async move {
        let (result, what) = match command {
            DiscordCommand::Note { user } => {
                let result = discord.note(&user).await.map_err(|error| error.to_string());
                let _ = events.send(Event::Note { user, result });
                return;
            }
            DiscordCommand::SetNote { user, note } => {
                let result = discord.set_note(&user, &note).await;
                let _ = events.send(Event::PersonSaved(
                    result.map_err(|error| error.to_string()),
                ));
                return;
            }
            DiscordCommand::SetNickname { user, nickname } => {
                let result = discord.set_friend_nickname(&user, &nickname).await;
                let _ = events.send(Event::PersonSaved(
                    result.map_err(|error| error.to_string()),
                ));
                return;
            }
            DiscordCommand::Member {
                server,
                user,
                change,
            } => {
                let guild = discord::parse_server(&server).unwrap_or_default();
                let dialog = from_dialog(&change);
                let (result, what) = match change {
                    MemberChange::Nickname(nick) => (
                        discord
                            .stepping_up(|| discord.set_member_nick(guild, &user, &nick))
                            .await,
                        "change the nickname",
                    ),
                    MemberChange::Role { role, add } => (
                        discord
                            .stepping_up(|| discord.member_role(guild, &user, &role, add))
                            .await,
                        if add {
                            "give the role"
                        } else {
                            "take the role away"
                        },
                    ),
                    MemberChange::Timeout { until_ms, reason } => (
                        discord
                            .stepping_up(|| discord.time_out(guild, &user, until_ms, &reason))
                            .await,
                        if until_ms.is_some() {
                            "time them out"
                        } else {
                            "remove the timeout"
                        },
                    ),
                    MemberChange::Kick { reason } => (
                        discord
                            .stepping_up(|| discord.kick(guild, &user, &reason))
                            .await,
                        "kick them",
                    ),
                    MemberChange::Ban {
                        delete_seconds,
                        reason,
                    } => (
                        discord
                            .stepping_up(|| discord.ban(guild, &user, delete_seconds, &reason))
                            .await,
                        "ban them",
                    ),
                    MemberChange::ServerMute(mute) => (
                        discord
                            .stepping_up(|| discord.server_mute(guild, &user, mute))
                            .await,
                        if mute {
                            "server mute them"
                        } else {
                            "unmute them"
                        },
                    ),
                    MemberChange::ServerDeafen(deaf) => (
                        discord
                            .stepping_up(|| discord.server_deafen(guild, &user, deaf))
                            .await,
                        if deaf {
                            "server deafen them"
                        } else {
                            "undeafen them"
                        },
                    ),
                    MemberChange::Move(to) => {
                        let channel = to
                            .as_deref()
                            .and_then(discord::parse_room)
                            .map(|(_, channel)| channel);
                        (
                            discord
                                .stepping_up(|| discord.move_member(guild, &user, channel))
                                .await,
                            if to.is_some() {
                                "move them"
                            } else {
                                "disconnect them"
                            },
                        )
                    }
                };
                if !dialog {
                    (result, what)
                } else {
                    if let Err(error) = &result {
                        tracing::warn!(error = format!("{error:#}"), "could not {what}");
                    }
                    let result = result.map_err(|error| format!("Could not {what}: {error}"));
                    let _ = events.send(Event::PersonSaved(result));
                    return;
                }
            }
            DiscordCommand::Relationship {
                user,
                change,
                location,
            } => match change {
                RelationshipChange::Unfriend => {
                    (discord.unfriend(&user, location).await, "remove the friend")
                }
                RelationshipChange::Block => {
                    (discord.block(&user, true, location).await, "block them")
                }
                RelationshipChange::Unblock => {
                    (discord.block(&user, false, location).await, "unblock them")
                }
                RelationshipChange::Ignore => (discord.ignore(&user, true).await, "ignore them"),
                RelationshipChange::Unignore => {
                    (discord.ignore(&user, false).await, "stop ignoring them")
                }
            },
            DiscordCommand::CloseDm { room } => {
                (discord.close_dm(&channel(&room)).await, "close the DM")
            }
            DiscordCommand::Notifications { place, change } => {
                let (guild, channel) = match discord::parse_room(&place) {
                    Some((guild, channel)) => (guild, Some(channel)),
                    None => (discord::parse_server(&place).unwrap_or_default(), None),
                };
                let result = discord
                    .change_notifications(guild, channel, notification_change(change))
                    .await;
                (result, "change the notification settings")
            }
            DiscordCommand::PinChannel { room, flags } => {
                let result = match discord::parse_room(&room) {
                    Some((guild, channel)) => discord.channel_flags(guild, channel, flags).await,
                    None => Err(anyhow::anyhow!(NOT_DISCORD)),
                };
                let pinned = flags & selixyyap_discord::notifications::PINNED != 0;
                (
                    result,
                    if pinned {
                        "pin the channel"
                    } else {
                        "unpin the channel"
                    },
                )
            }
            DiscordCommand::SetServerList { entries } => {
                let folders = discord::server_list_folders(&entries);
                let result = discord
                    .stepping_up(|| discord.set_server_list(folders.clone()))
                    .await;
                (result, "move the server")
            }
            DiscordCommand::MoveChannels {
                server,
                placements,
                lock,
            } => {
                let id = |room: &str| {
                    discord::parse_room(room).map_or_else(String::new, |(_, id)| id.to_owned())
                };
                let placements: Vec<_> = placements
                    .iter()
                    .map(|placement| selixyyap_discord::ready::Placement {
                        id: id(&placement.room),
                        position: placement.position,
                        parent: placement
                            .parent
                            .as_ref()
                            .map(|parent| parent.as_deref().map(id)),
                    })
                    .collect();
                let lock = lock.as_deref().map(id);
                let result = match discord::parse_server(&server) {
                    Some(guild) => {
                        discord
                            .stepping_up(|| {
                                discord.move_channels(guild, placements.clone(), lock.as_deref())
                            })
                            .await
                    }
                    None => Err(anyhow::anyhow!(NOT_DISCORD)),
                };
                (result, "move the channel")
            }
            DiscordCommand::FollowChannel { room, flags } => {
                let result = match discord::parse_room(&room) {
                    Some((guild, channel)) => discord.channel_flags(guild, channel, flags).await,
                    None => Err(anyhow::anyhow!(NOT_DISCORD)),
                };
                let followed = selixyyap_discord::notifications::Override {
                    flags,
                    ..Default::default()
                }
                .followed();
                (
                    result,
                    if followed {
                        "add it to the channel list"
                    } else {
                        "remove it from the channel list"
                    },
                )
            }
            DiscordCommand::ShowAllChannels {
                server,
                flags,
                follow,
            } => {
                let result = match discord::parse_server(&server) {
                    Some(guild) => discord.show_all_channels(guild, flags, &follow).await,
                    None => Err(anyhow::anyhow!(NOT_DISCORD)),
                };
                (result, "change which channels show")
            }
            DiscordCommand::JoinThread {
                room,
                join,
                location,
            } => (
                discord.join_thread(&channel(&room), join, location).await,
                if join {
                    "join the thread"
                } else {
                    "leave the thread"
                },
            ),
            DiscordCommand::Mute { room, muting } => {
                let (muted, seconds) = mute(muting);
                let result = discord.mute_private(&channel(&room), muted, seconds).await;
                (
                    result,
                    if muted {
                        "mute the DM"
                    } else {
                        "unmute the DM"
                    },
                )
            }
            _ => return,
        };
        if let Err(error) = result {
            tracing::warn!(error = format!("{error:#}"), "could not {what}");
            let _ = events.send(Event::Error(format!("Could not {what}: {error}")));
        }
    });
}

fn post_starters(
    server: &selixyyap_discord::ready::Server,
    names: &selixyyap_discord::message::Names,
    starters: &selixyyap_discord::service::Starters,
) -> selixyyap_model::chat::PostStarters {
    starters
        .iter()
        .map(|(post, starter)| {
            (
                discord::room_id(&server.id, post),
                starter
                    .as_ref()
                    .map(|starter| discord::post_starter(server, names, starter)),
            )
        })
        .collect()
}

pub(super) fn places_used(
    places: Vec<(String, selixyyap_discord::frecency::Uses)>,
) -> Vec<(String, selixyyap_model::chat::PlaceUses)> {
    places
        .into_iter()
        .map(|(id, uses)| {
            let uses = selixyyap_model::chat::PlaceUses {
                total: uses.total,
                recent: uses.recent,
            };
            (id, uses)
        })
        .collect()
}

pub(super) fn emojis(emojis: selixyyap_discord::frecency::Emojis) -> selixyyap_model::chat::DiscordEmojis {
    selixyyap_model::chat::DiscordEmojis {
        favorites: emojis.favorites,
        used: emojis.used.map(places_used),
        reactions: emojis.reactions.map(places_used),
    }
}

fn invite_preview(preview: &selixyyap_discord::invite::Preview) -> InvitePreview {
    InvitePreview {
        code: preview.code.clone(),
        server: discord::server_id(&preview.guild),
        name: preview.name.clone(),
        icon: preview.icon.clone(),
        room: discord::room_id(&preview.guild, &preview.channel),
        channel: preview.channel_name.clone(),
        channel_type: preview.channel_type,
        voice: preview.voice(),
        members: preview.members,
        online: preview.online,
    }
}

fn event_preview(preview: &selixyyap_discord::scheduled_event::Preview) -> EventPreview {
    EventPreview {
        event: preview.id.clone(),
        guild: preview.guild.clone(),
        name: preview.name.clone(),
        description: preview.description.clone(),
        starts_at: unix_seconds(&preview.starts_at),
        ends_at: preview.ends_at.as_deref().map(unix_seconds),
        room: preview
            .channel
            .as_deref()
            .map(|channel| discord::room_id(&preview.guild, channel)),
        location: preview.location.clone(),
        creator: preview.creator.clone(),
        interested_count: preview.interested_count,
        active: preview.active,
        over: preview.over,
        interested: preview.interested,
    }
}

fn unix_seconds(timestamp: &str) -> u64 {
    chrono::DateTime::parse_from_rfc3339(timestamp)
        .map(|time| u64::try_from(time.timestamp()).unwrap_or_default())
        .unwrap_or_default()
}

fn gift_preview(preview: selixyyap_discord::gift::Preview) -> GiftPreview {
    GiftPreview {
        name: preview.name,
        plan: preview.plan,
        gifter: preview.gifter,
        redeemed: preview.redeemed,
        spent: preview.spent,
        in_discord: preview.in_discord,
    }
}

fn oauth_preview(
    query: &str,
    preview: &selixyyap_discord::oauth::Preview,
    request: &selixyyap_discord::oauth::Request,
) -> OAuthPreview {
    OAuthPreview {
        query: query.to_owned(),
        name: preview.name.clone(),
        about: preview.about.clone(),
        icon: preview.icon.clone(),
        bot: preview.bot.clone(),
        wants: request
            .scopes
            .iter()
            .filter_map(|scope| selixyyap_discord::oauth::scope_wants(scope))
            .collect(),
        permissions: request.permissions,
        controls_client: request.controls_client(),
        authorized: preview.authorized,
        redirect: preview.redirect_uri.clone(),
        guild_install: request.guild_install(),
        guild_locked: request.guild_locked,
        wanted_guild: request.guild.clone(),
        guilds: preview
            .guilds
            .iter()
            .map(|guild| OAuthGuild {
                id: guild.id.clone(),
                name: guild.name.clone(),
                icon: guild.icon.clone(),
                can_add: guild.can_add,
            })
            .collect(),
    }
}

async fn activity_feed(discord: Discord, events: UnboundedSender<Event>) {
    let mut retries = [1, 2, 4, 8].into_iter();
    let feed = loop {
        match discord.activity_feed().await {
            Ok(feed) => break feed,
            Err(error) => {
                tracing::warn!(%error, "could not fetch the Discord activity feed");
                let Some(minutes) = retries.next() else {
                    let _ = events.send(Event::ActivityFeed(Arc::default()));
                    return;
                };
                tokio::time::sleep(Duration::from_secs(minutes * 60)).await;
            }
        }
    };
    drop(discord);
    let _ = events.send(Event::ActivityFeed(feed.entries));
    if feed.stale_after_ms.is_none() {
        let wait = feed.wait_ms.unwrap_or(FEED_WAIT_MS).max(FEED_LEAST_WAIT_MS);
        tokio::time::sleep(Duration::from_millis(wait)).await;
        let _ = events.send(Event::ActivityFeedDue);
    }
}

const FEED_WAIT_MS: u64 = 5 * 60 * 1000;
const FEED_LEAST_WAIT_MS: u64 = 60 * 1000;
