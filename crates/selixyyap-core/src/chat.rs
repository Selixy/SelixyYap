use std::path::PathBuf;

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{
    network::Network,
    voice,
};

pub use selixyyap_model::chat::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    Voice,
    Discord,
    Bridge,
    Every,
}

pub(crate) trait Routed {
    fn route(&self) -> Route;
}

impl Routed for Command {
    fn route(&self) -> Route {
        let network = |room: &str| match Network::of(room) {
            Network::Discord => Route::Discord,
            _ => Route::Bridge,
        };
        match self {
            Command::Voice(_) => Route::Voice,
            Command::Bridge(_) => Route::Bridge,
            Command::Discord(_)
            | Command::Video(_)
            | Command::PauseVoiceMessage
            | Command::TuneVoiceMessage(_)
            | Command::Aside(_) => Route::Discord,
            Command::Open(_) | Command::CloseRoom | Command::FindPeople { .. } => Route::Every,
            Command::Send { room, .. }
            | Command::Edit { room, .. }
            | Command::React { room, .. }
            | Command::Reactors { room, .. }
            | Command::Vote { room, .. }
            | Command::SendPoll { room, .. }
            | Command::EndPoll { room, .. }
            | Command::Voters { room, .. }
            | Command::RemoveReactor { room, .. }
            | Command::Delete { room, .. }
            | Command::Pin { room, .. }
            | Command::Retry { room, .. }
            | Command::Cancel { room, .. }
            | Command::SaveAttachment { room, .. }
            | Command::CopyAttachment { room, .. }
            | Command::ViewImage { room, .. }
            | Command::PlayVideo { room, .. }
            | Command::PlayVoiceMessage { room, .. }
            | Command::MoveVoiceMessage { room, .. }
            | Command::Typing { room, .. }
            | Command::MarkRead { room, .. }
            | Command::SaveDraft { room, .. }
            | Command::VisibleMessages { room, .. }
            | Command::Earlier(room)
            | Command::Later(room)
            | Command::Around { room, .. }
            | Command::Present(room) => network(room),
            Command::Forward { room, .. } => network(room),
            Command::StartDm { .. } | Command::Logout => Route::Discord,
        }
    }
}

pub use selixyyap_playback::moving::*;

pub fn can_restore(root: &std::path::Path) -> bool {
    #[cfg(feature = "discord")]
    return {
        let _ = root;
        selixyyap_discord::token::load().is_ok()
    };
    #[cfg(not(feature = "discord"))]
    {
        let _ = root;
        true
    }
}

#[allow(
    clippy::large_enum_variant,
    reason = "one lives at a time, on the actor's stack, so boxing would only add allocations"
)]
enum Wake {
    Command(Option<Command>),
    Voice(bool),
    #[cfg(feature = "discord")]
    Discord(crate::discord_text::Wake),
    #[cfg(feature = "bridges")]
    Bridge(crate::bridges::Wake),
}

pub async fn run(
    root: PathBuf,
    start: Start,
    mut commands: UnboundedReceiver<Command>,
    events: UnboundedSender<Event>,
) {
    register_moving_pictures();
    #[cfg(feature = "discord")]
    if let Start::Switch(id) = &start
        && let Err(error) = crate::discord_accounts::switch(&root, Some(id))
    {
        tracing::warn!(%error, "could not switch to the saved Discord account");
    }
    let remembered = root.join(voice::DEVICES);
    #[cfg(feature = "bridges")]
    let mut bridges = crate::bridges::Bridges::new(root.clone(), events.clone());
    #[cfg(feature = "discord")]
    let (mut discord, mut discord_error) = match crate::discord_text::Chat::start() {
        Ok(discord) => (discord, None),
        Err(error) => (None, Some(discord_failed(&error))),
    };
    #[cfg(feature = "discord")]
    let linked =
        tokio::sync::watch::Sender::new(discord.as_ref().map(crate::discord_text::Chat::service));
    {
        let refused = match start {
            #[cfg(feature = "discord")]
            Start::Restore | Start::Switch(_) if discord.is_none() => Some(
                discord_error
                    .as_deref()
                    .unwrap_or("Link your Discord account to sign in."),
            ),
            #[cfg(not(feature = "discord"))]
            Start::Restore | Start::Switch(_) => Some("This build of SelixyYap has no networks."),
            #[allow(
                unreachable_patterns,
                reason = "reached in builds without one of the networks"
            )]
            _ => None,
        };
        if let Some(refused) = refused {
            let _ = events.send(Event::Error(refused.into()));
            return;
        }
    }
    let calls = voice::Calls {
        #[cfg(feature = "discord")]
        discord: linked.subscribe(),
    };
    let Ok(mut voice) = voice::Controller::start_remembering(calls, Some(remembered)) else {
        let _ = events.send(Event::Error(
            "Could not start the voice worker. Restart SelixyYap and retry.".into(),
        ));
        return;
    };
    #[cfg(feature = "discord")]
    if let Some(error) = &discord_error {
        let _ = events.send(Event::Error(error.clone()));
    }
    #[cfg(feature = "discord")]
    crate::discord_accounts::announce(&events);
    let _ = events.send(Event::Connected {
        user: "Discord".into(),
        trusted: true,
        storage: DISCORD_STORAGE,
    });

    loop {
        let wake = {
            #[cfg(feature = "discord")]
            let discord_wake = async {
                match discord.as_mut() {
                    Some(discord) => Wake::Discord(discord.wait().await),
                    None => std::future::pending().await,
                }
            };
            #[cfg(not(feature = "discord"))]
            let discord_wake = std::future::pending::<Wake>();
            #[cfg(feature = "bridges")]
            let bridge_wake = async { Wake::Bridge(bridges.wait().await) };
            #[cfg(not(feature = "bridges"))]
            let bridge_wake = std::future::pending::<Wake>();
            tokio::select! {
                command = commands.recv() => Wake::Command(command),
                changed = voice.states.changed(), if voice.states.has_changed().is_ok() => Wake::Voice(changed.is_ok()),
                wake = discord_wake => wake,
                wake = bridge_wake => wake,
            }
        };
        match wake {
            Wake::Command(None) => break,
            Wake::Command(Some(command)) => match command.route() {
                Route::Voice => {
                    if let Command::Voice(command) = command {
                        voice.command(command);
                    }
                }
                Route::Every => {
                    #[cfg(feature = "bridges")]
                    bridges.command(command.clone());
                    #[cfg(feature = "discord")]
                    if let Some(discord) = discord.as_mut() {
                        discord.command(command.clone(), &events);
                    }
                }
                #[cfg(feature = "discord")]
                Route::Discord => match command {
                    Command::Discord(DiscordCommand::Start) => {
                        if discord.is_none() {
                            discord_error = start_discord(&mut discord, &linked, &events);
                        }
                        crate::discord_accounts::announce(&events);
                    }
                    Command::Discord(DiscordCommand::Unlink) => {
                        unlink_discord(&mut discord, &linked, &voice, true);
                        discord_error = None;
                        let next = selixyyap_discord::token::roster()
                            .is_ok_and(|roster| roster.active.is_some());
                        if next && crate::discord_accounts::switch(&root, None).is_ok() {
                            let _ = events.send(Event::DiscordSwitched);
                            discord_error = start_discord(&mut discord, &linked, &events);
                        } else {
                            let _ = events.send(Event::DiscordUnlinked);
                        }
                        crate::discord_accounts::announce(&events);
                    }
                    Command::Discord(DiscordCommand::SwitchAccount(id)) => {
                        unlink_discord(&mut discord, &linked, &voice, false);
                        match crate::discord_accounts::switch(&root, id.as_deref()) {
                            Ok(()) => {
                                let _ = events.send(Event::DiscordSwitched);
                            }
                            Err(error) => {
                                let _ = events.send(Event::Error(error.to_string()));
                            }
                        }
                        discord_error = start_discord(&mut discord, &linked, &events);
                        crate::discord_accounts::announce(&events);
                    }
                    Command::Discord(DiscordCommand::ForgetAccount(id)) => {
                        crate::discord_accounts::forget(&id);
                        crate::discord_accounts::announce(&events);
                    }
                    Command::Discord(DiscordCommand::NameAccount { name, avatar }) => {
                        crate::discord_accounts::name(&name, avatar.as_deref());
                        crate::discord_accounts::announce(&events);
                    }
                    Command::Logout => {
                        unlink_discord(&mut discord, &linked, &voice, true);
                        let _ = events.send(Event::LoggedOut);
                        break;
                    }
                    command => match discord.as_mut() {
                        Some(discord) => discord.command(command, &events),
                        None => crate::discord_text::without(
                            command,
                            discord_error
                                .as_deref()
                                .unwrap_or(crate::discord_text::NOT_LINKED),
                            &events,
                        ),
                    },
                },
                #[cfg(feature = "bridges")]
                Route::Bridge => bridges.command(command),
                #[cfg(not(feature = "bridges"))]
                Route::Bridge => {}
                #[cfg(not(feature = "discord"))]
                Route::Discord => {
                    if let Command::Logout = command {
                        let _ = events.send(Event::LoggedOut);
                        break;
                    }
                }
            },
            Wake::Voice(changed) => {
                if changed {
                    let _ = events.send(Event::Voice(voice.states.borrow_and_update().clone()));
                }
            }
            #[cfg(feature = "discord")]
            Wake::Discord(wake) => {
                if crate::discord_refused::refused(&wake) {
                    unlink_discord(&mut discord, &linked, &voice, false);
                    crate::discord_refused::sign_out();
                    let _ = events.send(Event::LoggedOut);
                    crate::discord_accounts::announce(&events);
                    break;
                }
                if let Some(discord) = discord.as_mut() {
                    discord.handle(wake, &events);
                }
            }
            #[cfg(feature = "bridges")]
            Wake::Bridge(wake) => bridges.handle(wake),
        }
    }
    #[cfg(feature = "bridges")]
    bridges.stop().await;
    voice.stop().await;
}

#[cfg(feature = "discord")]
fn discord_failed(error: &anyhow::Error) -> String {
    tracing::warn!(error = format!("{error:#}"), "could not start Discord");
    format!("Discord couldn't start: {error}")
}

#[cfg(feature = "discord")]
fn start_discord(
    discord: &mut Option<crate::discord_text::Chat>,
    linked: &tokio::sync::watch::Sender<Option<selixyyap_discord::service::Discord>>,
    events: &UnboundedSender<Event>,
) -> Option<String> {
    let started = crate::discord_text::Chat::start()
        .and_then(|started| started.ok_or_else(|| anyhow::anyhow!("its login wasn't saved")));
    let failed = match started {
        Ok(started) => {
            *discord = Some(started);
            None
        }
        Err(error) => {
            let error = discord_failed(&error);
            let _ = events.send(Event::Error(error.clone()));
            Some(error)
        }
    };
    linked.send_replace(discord.as_ref().map(crate::discord_text::Chat::service));
    failed
}

#[cfg(feature = "discord")]
fn unlink_discord(
    discord: &mut Option<crate::discord_text::Chat>,
    linked: &tokio::sync::watch::Sender<Option<selixyyap_discord::service::Discord>>,
    voice: &voice::Controller,
    sign_out: bool,
) {
    if voice
        .states
        .borrow()
        .room
        .as_deref()
        .is_some_and(|room| Network::of(room) == Network::Discord)
    {
        voice.command(voice::Command::Leave);
    }
    linked.send_replace(None);
    let chat = discord.take();
    if !sign_out {
        return;
    }
    if let Some(chat) = chat {
        let service = chat.service();
        tokio::spawn(async move {
            if let Err(error) = service.logout().await {
                tracing::warn!(
                    error = format!("{error:#}"),
                    "could not end the Discord session"
                );
            }
        });
    }
    if let Err(error) = selixyyap_discord::token::forget() {
        tracing::warn!(%error, "could not forget the Discord login");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn avatars_and_banners_with_an_a_hash_have_a_gif_twin() {
        let cdn = "https://cdn.discordapp.com";
        assert_eq!(
            moving_picture(&format!("{cdn}/avatars/1/a_x.webp?size=128")).as_deref(),
            Some("https://cdn.discordapp.com/avatars/1/a_x.gif?size=128")
        );
        assert_eq!(
            moving_picture(&format!("{cdn}/banners/1/a_y.png?size=480")).as_deref(),
            Some("https://cdn.discordapp.com/banners/1/a_y.gif?size=480")
        );
        assert_eq!(
            moving_picture(&format!("{cdn}/avatars/1/x.webp?size=128")),
            None
        );
        assert_eq!(
            moving_twin(&format!("{cdn}/media/v1/collectibles-shop/7/static")).as_deref(),
            Some("https://cdn.discordapp.com/media/v1/collectibles-shop/7/animated")
        );
    }

    use super::*;

    fn gif(side: u32, count: u8) -> Vec<u8> {
        gif_sized(side, side, count)
    }

    fn gif_sized(width: u32, height: u32, count: u8) -> Vec<u8> {
        let mut data = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut data);
            for index in 0..count {
                let shade = image::Rgba([index.wrapping_mul(20), 0, 0, 255]);
                let frame = image::Frame::from_parts(
                    image::RgbaImage::from_pixel(width, height, shade),
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(50, 1),
                );
                encoder.encode_frame(frame).unwrap();
            }
        }
        data
    }

    #[test]
    fn room_changes_reach_every_network_and_the_rest_their_own() {
        let (bridged, discord) = ("wa:acc:chat".to_owned(), "discord:10:21".to_owned());
        let send = |room: &String| Command::Send {
            room: room.clone(),
            body: "hi".into(),
            reply: None,
            options: Default::default(),
            files: vec![],
        };
        let forward = |room: &String, target: &String| Command::Forward {
            room: room.clone(),
            item: "1".into(),
            target: target.clone(),
            note: None,
            silent: false,
        };
        for (command, route) in [
            (Command::Open(bridged.clone()), Route::Every),
            (Command::Open(discord.clone()), Route::Every),
            (Command::CloseRoom, Route::Every),
            (send(&bridged), Route::Bridge),
            (send(&discord), Route::Discord),
            (Command::Earlier(discord.clone()), Route::Discord),
            (Command::Later(bridged.clone()), Route::Bridge),
            (
                Command::Around {
                    room: discord.clone(),
                    item: "d:1".into(),
                },
                Route::Discord,
            ),
            (Command::Present(bridged.clone()), Route::Bridge),
            (
                Command::VisibleMessages {
                    room: bridged.clone(),
                    items: vec![],
                    at_end: false,
                },
                Route::Bridge,
            ),
            (
                Command::VisibleMessages {
                    room: discord.clone(),
                    items: vec![],
                    at_end: false,
                },
                Route::Discord,
            ),
            (forward(&bridged, &bridged), Route::Bridge),
            (forward(&bridged, &discord), Route::Bridge),
            (forward(&discord, &bridged), Route::Discord),
            (
                Command::MarkRead {
                    room: discord.clone(),
                    sync: true,
                },
                Route::Discord,
            ),
            (
                Command::MarkRead {
                    room: bridged.clone(),
                    sync: true,
                },
                Route::Bridge,
            ),
            (Command::Voice(voice::Command::Leave), Route::Voice),
            (Command::Logout, Route::Discord),
        ] {
            assert_eq!(command.route(), route);
        }
    }

    #[test]
    fn decodes_animations_a_frame_at_a_time() {
        let picture = decode_picture(&gif(8, 3), 360, 270).unwrap();
        assert_eq!(picture.animation.as_ref().unwrap().delays, [50; 3]);
        let frames: Vec<_> = picture.frames().collect();
        assert_eq!(frames.len(), 3);
        assert_eq!(*picture.rgba, frames[0]);
        assert_eq!(frames[2][0], 40);
        let wide = decode_picture(&gif_sized(600, 300, 30), 360, 270).unwrap();
        assert_eq!((wide.width, wide.height), (360, 180));
        assert_eq!(wide.animation.as_ref().unwrap().delays.len(), 30);
        assert!(wide.frames().all(|frame| frame.len() == 360 * 180 * 4));
        assert_eq!(wide.frames().count(), 30);
        let still = decode_picture(&gif(8, 1), 360, 270).unwrap();
        assert!(still.animation.is_none() && still.frames().next().is_none());
    }

    #[test]
    fn reads_frame_timings_as_the_decoders_give_them() {
        let decoded = |data: &[u8], format: AnimationFormat| -> Vec<u32> {
            let (_, frames) = image_frames(std::io::Cursor::new(data), format).unwrap();
            frames
                .map(|frame| {
                    let (numerator, denominator) = frame.unwrap().delay().numer_denom_ms();
                    let delay = numerator / denominator;
                    if delay < 20 { 100 } else { delay }
                })
                .collect()
        };
        let mut gif = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut gif);
            for (index, delay) in [0u32, 30, 70, 10, 1000].into_iter().enumerate() {
                let shade = image::Rgba([index as u8 * 40, 0, 0, 255]);
                encoder
                    .encode_frame(image::Frame::from_parts(
                        image::RgbaImage::from_pixel(8, 6, shade),
                        0,
                        0,
                        image::Delay::from_numer_denom_ms(delay, 1),
                    ))
                    .unwrap();
            }
        }
        let delays = frame_delays(&gif, AnimationFormat::Gif).unwrap();
        assert_eq!(delays, [100, 30, 70, 100, 1000]);
        assert_eq!(delays, decoded(&gif, AnimationFormat::Gif));
        let mut apng = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut apng, 4, 4);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_animated(3, 0).unwrap();
            let mut writer = encoder.write_header().unwrap();
            for (numerator, denominator) in [(1, 3), (7, 0), (1, 100)] {
                writer.set_frame_delay(numerator, denominator).unwrap();
                writer.write_image_data(&[90; 4 * 4 * 4]).unwrap();
            }
            writer.finish().unwrap();
        }
        let delays = frame_delays(&apng, AnimationFormat::Png).unwrap();
        assert_eq!(delays, [333, 70, 100]);
        assert_eq!(delays, decoded(&apng, AnimationFormat::Png));
        let webp = include_bytes!("../../../testing/fixtures/gifs/wave.webp");
        let delays = frame_delays(webp, AnimationFormat::WebP).unwrap();
        assert_eq!(delays.len(), 8);
        assert_eq!(delays, decoded(webp, AnimationFormat::WebP));
        assert!(frame_delays(b"RIFF", AnimationFormat::WebP).is_none());
        assert!(frame_delays(&gif, AnimationFormat::Png).is_none());
        assert!(
            frame_delays(b"GIF89a", AnimationFormat::Gif)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    #[cfg(feature = "discord")]
    fn animations_read_their_frames_from_the_kept_file() {
        use selixyyap_discord::cache::KeptPicture;
        let data = gif(8, 3);
        let mut picture = decode_picture(&data, 360, 270).unwrap();
        let frames: Vec<_> = picture.frames().collect();
        let directory = tempfile::tempdir().unwrap();
        let other = directory.path().join("other.gif");
        std::fs::write(&other, gif(8, 4)).unwrap();
        picture.read_from(KeptPicture::Plain(other));
        let memory = |picture: &Picture| {
            matches!(
                picture.animation.as_ref().unwrap().file,
                AnimationFile::Memory(_)
            )
        };
        assert!(memory(&picture));
        let kept = directory.path().join("kept.gif");
        std::fs::write(&kept, &data).unwrap();
        picture.read_from(KeptPicture::Plain(kept.clone()));
        assert!(!memory(&picture));
        assert_eq!(picture.frames().collect::<Vec<_>>(), frames);
        std::fs::remove_file(&kept).unwrap();
        assert!(picture.frames().next().is_none());
    }

    #[test]
    fn sends_custom_emoji_in_discords_form() {
        let emoji = |name: &str, id: &str, animated| CustomEmoji {
            usable: true,
            text: format!(":{name}:"),
            id: id.into(),
            animated,
            picture: String::new(),
        };
        let usable = [
            emoji("pog", "5", false),
            emoji("party", "6", true),
            emoji("pog", "7", false),
        ];
        assert_eq!(
            wire_emoji(
                "gg :pog: :party::pog: `:pog:` <:pog:5> :nope: 10:30:45",
                &usable
            ),
            "gg <:pog:5> <a:party:6><:pog:5> `:pog:` <:pog:5> :nope: 10:30:45"
        );
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut data = Vec::new();
        image::RgbaImage::new(width, height)
            .write_to(
                &mut std::io::Cursor::new(&mut data),
                image::ImageFormat::Png,
            )
            .unwrap();
        data
    }

    #[test]
    fn notification_text_keeps_lines_and_cuts_long_messages() {
        assert_eq!(
            notification_text("**Bold** start\n\n- one\n- `two`"),
            "Bold start\none\ntwo"
        );
        let long = "word ".repeat(100);
        let text = notification_text(&long);
        assert!(text.ends_with('…') && text.chars().count() <= 301);
    }

    #[test]
    fn pictures_shrink_to_fit_but_never_grow() {
        let small = decode_view(&png(800, 500)).unwrap();
        assert_eq!((small.width, small.height), (800, 500));
        let large = decode_view(&png(3840, 1200)).unwrap();
        assert_eq!((large.width, large.height), (1920, 600));
        let preview = decode_preview(&png(800, 500)).unwrap();
        assert_eq!((preview.width, preview.height), (550, 344));
    }

    #[test]
    fn an_svg_is_drawn_to_fit_keeping_its_shape() {
        let svg = br##"<svg viewBox="0 0 156 100" xmlns="http://www.w3.org/2000/svg" width="156" height="100">
            <rect width="156" height="100" fill="#ff0000"/></svg>"##;
        let picture = decode_svg(svg, 128, 128).unwrap();
        assert_eq!((picture.width, picture.height), (128, 82));
        assert_eq!(&picture.rgba[..4], &[255, 0, 0, 255]);
        assert!(decode_svg(b"<svg", 128, 128).is_none());
        assert!(
            decode_picture(svg, 128, 128).is_none(),
            "only when asked for"
        );
    }

    #[test]
    fn reply_snippets_are_the_first_line_without_markdown() {
        assert_eq!(
            plain_snippet(
                "Welcome to **SelixyYap**, with `code` and a [link](https://matrix.org)\nsecond line"
            ),
            "Welcome to SelixyYap, with code and a link"
        );
        assert_eq!(plain_snippet("plain"), "plain");
        assert_eq!(plain_snippet(""), "");
    }
}
