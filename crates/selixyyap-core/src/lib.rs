#![recursion_limit = "256"]
#![cfg_attr(not(any(feature = "discord", feature = "bridges")), allow(dead_code))]

use anyhow::Context;
#[cfg(feature = "discord")]
pub use selixyyap_discord;

pub use selixyyap_application as application;
pub use selixyyap_playback::audio_io;
pub use audio_io::{set_windows_effects, silence_audio};
pub mod backend;
pub use selixyyap_protocol_bridges as bridges;
pub mod blocks;
pub mod call_details;
pub use selixyyap_media::camera;
pub mod chat;
pub mod cli;
#[cfg(feature = "discord")]
pub use selixyyap_playback::clip;
pub use selixyyap_i18n::clock;
#[cfg(feature = "discord")]
mod declick;
#[cfg(feature = "discord")]
pub use selixyyap_media::decode;
#[cfg(feature = "discord")]
mod dereverb;
pub use selixyyap_protocol_discord::discord;
#[cfg(feature = "discord")]
pub mod discord_audio;
#[cfg(feature = "discord")]
mod discord_accounts;
#[cfg(feature = "discord")]
pub mod discord_link;
#[cfg(feature = "discord")]
mod discord_refused;
#[cfg(feature = "discord")]
pub mod discord_sign_in;
#[cfg(feature = "discord")]
pub use selixyyap_protocol_discord::discord_text;
#[cfg(feature = "discord")]
mod discord_video;
#[cfg(feature = "discord")]
mod discord_voice;
pub use selixyyap_media::colour_palette;
pub use selixyyap_model::boost;
pub use selixyyap_model::gift;
pub use selixyyap_model::template;
pub use selixyyap_model::contacts;
pub use selixyyap_media::dominant_colour;
pub mod emoji;
#[cfg(feature = "discord")]
pub use selixyyap_media::encode;
pub use selixyyap_media::frames;
pub use selixyyap_theme::gradient;
pub use selixyyap_i18n::i18n;
pub use selixyyap_i18n::money::money;
pub use selixyyap_i18n::i18n_plugins;
pub use selixyyap_i18n::keybinds;
pub use selixyyap_i18n::reaction_words;
pub use selixyyap_i18n::voter_words;
pub mod layout_file;
pub mod leveling;
pub use selixyyap_model::links;
pub use selixyyap_model::private;
pub use selixyyap_playback::logging;
pub use selixyyap_model::media;
#[cfg(feature = "discord")]
pub use selixyyap_playback::lottie;
pub mod mention;
pub mod meter;
pub use selixyyap_model::network;
pub mod new_tags;
pub mod noise;
pub use selixyyap_media::picture;
#[cfg(feature = "discord")]
pub use selixyyap_playback::playback;
pub mod push_to_talk;
#[cfg(feature = "discord")]
pub mod ring;
pub use selixyyap_runtime as runtime;
#[cfg(feature = "discord")]
pub mod saved_accounts;
pub use selixyyap_model::social;
#[cfg(feature = "discord")]
pub mod soundboard;
pub mod sounds;
pub use selixyyap_model::spoiler;
pub use selixyyap_model::text_preview;
pub use selixyyap_theme::standard_theme;
#[cfg(feature = "discord")]
pub use selixyyap_playback::stream_audio;
#[cfg(feature = "discord")]
pub use selixyyap_playback::sandbox;
#[cfg(feature = "discord")]
pub use selixyyap_playback::stream_worker;
pub use selixyyap_theme::theme;
#[cfg(feature = "discord")]
pub use selixyyap_playback::video;
#[cfg(feature = "discord")]
pub use selixyyap_playback::video_player;
pub mod voice;
#[cfg(feature = "discord")]
pub use selixyyap_playback::voice_message;
pub mod voice_roster;
pub use selixyyap_model::volume;
pub mod zoom;

pub fn init_tls() -> anyhow::Result<()> {
    chat::register_moving_pictures();
    selixyyap_playback::init_tls()
}

pub fn default_directory() -> anyhow::Result<std::path::PathBuf> {
    let dirs = directories::ProjectDirs::from("dev", "selixy", "SelixyYap")
        .context("could not find an application data directory; pass --data-dir")?;
    Ok(dirs.data_local_dir().to_owned())
}

#[cfg(feature = "discord")]
pub fn keep_discord_files(root: &std::path::Path) {
    let account = selixyyap_discord::token::roster().ok().and_then(|roster| {
        let active = roster.active?;
        roster.accounts.into_iter().find(|account| account.id == active)
    });
    let root = &account.map_or_else(|| root.to_owned(), |account| account.folder(root));
    if let Err(error) = private::folder(root) {
        tracing::warn!(%error, "could not create the data folder");
    }
    selixyyap_discord::cookies::keep_in(root.join("discord-cookies.json"));
    selixyyap_discord::cache::keep_in(root.join("discord-account.json"));
}

pub async fn check_build() {
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    #[cfg(feature = "discord")]
    {
        let _ = selixyyap_discord::voice::live_microphone();
        check_opus();
    }
}

#[cfg(feature = "discord")]
fn check_opus() {
    const RATE: u32 = 48_000;
    const FRAME: usize = RATE as usize / 50;
    let tone: Vec<f32> = (0..FRAME)
        .flat_map(|at| {
            let sample = 0.5 * (at as f32 * 440.0 * std::f32::consts::TAU / RATE as f32).sin();
            [sample, sample]
        })
        .collect();
    let mut encoder =
        selixyyap_discord::opus::Encoder::new(2, selixyyap_discord::opus::Application::Audio, 128_000)
            .expect("an Opus encoder");
    let mut decoder = selixyyap_discord::opus::Decoder::new(2).expect("an Opus decoder");
    let mut packet = [0u8; 4000];
    let mut decoded = vec![0i16; FRAME * 2];
    for _ in 0..5 {
        let size = encoder
            .encode_float(&tone, &mut packet)
            .expect("Opus encodes");
        let frames = decoder
            .decode(&packet[..size], &mut decoded, false)
            .expect("Opus decodes");
        assert_eq!(frames, FRAME, "Opus decoded the wrong length");
    }
    let peak = decoded.iter().fold(0f32, |peak, &sample| {
        peak.max(f32::from(sample).abs() / 32_768.0)
    });
    assert!(peak > 0.3, "Opus lost the tone: its peak is {peak}");
}
