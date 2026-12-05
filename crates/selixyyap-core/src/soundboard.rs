use std::{
    collections::{HashMap, VecDeque},
    io::Cursor,
    sync::{Arc, Mutex},
};

use anyhow::{Context, Result, bail};
use selixyyap_discord::{
    ready::{PRIVATE, permission},
    service::{Discord, Snapshot},
    soundboard::{DEFAULT_VOLUME, JoinSound, MOST_FAVORITES, Sound},
};

use selixyyap_protocol_discord::soundboard::grouped;

use crate::{
    discord_audio::Hearing,
    video::Video,
    video_player::Resampler,
    voice::SoundGroup,
};

const LONGEST_SECONDS: usize = 6;
const KEPT_FILES: usize = 2 << 20;

pub(crate) struct Soundboard {
    defaults: Arc<[Sound]>,
    servers: HashMap<String, Vec<Sound>>,
    favorites: Vec<String>,
    shown: Option<Option<Allowed>>,
    files: Arc<Mutex<Files>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Allowed {
    everywhere: bool,
}

impl Soundboard {
    pub(crate) fn start(discord: &Discord, guild: &str) -> Self {
        let snapshot = discord.snapshots().borrow().clone();
        let guilds = if nitro(&snapshot) {
            snapshot
                .servers
                .iter()
                .map(|server| server.id.clone())
                .collect()
        } else if guild != PRIVATE {
            vec![guild.to_owned()]
        } else {
            vec![]
        };
        discord.request_soundboard(guilds);
        Self {
            defaults: Arc::from([]),
            servers: HashMap::new(),
            favorites: Vec::new(),
            shown: None,
            files: Arc::default(),
        }
    }

    pub(crate) fn set_defaults(&mut self, sounds: Arc<[Sound]>) {
        self.defaults = sounds;
        self.shown = None;
    }

    pub(crate) fn set_favorites(&mut self, favorites: Vec<String>) {
        if favorites != self.favorites {
            self.favorites = favorites;
            self.shown = None;
        }
    }

    pub(crate) fn favorite(&mut self, id: &str, favorite: bool) -> Option<Vec<String>> {
        let had = self.favorites.iter().any(|kept| kept == id);
        if favorite == had || (favorite && self.favorites.len() >= MOST_FAVORITES) {
            return None;
        }
        if favorite {
            self.favorites.push(id.to_owned());
        } else {
            self.favorites.retain(|kept| kept != id);
        }
        self.shown = None;
        Some(self.favorites.clone())
    }

    pub(crate) fn set_server(&mut self, guild: String, sounds: Vec<Sound>) {
        self.servers.insert(guild, sounds);
        self.shown = None;
    }

    pub(crate) fn changed(&mut self, sound: Sound) {
        let Some(sounds) = sound
            .guild
            .as_ref()
            .and_then(|guild| self.servers.get_mut(guild))
        else {
            return;
        };
        match sounds.iter_mut().find(|kept| kept.id == sound.id) {
            Some(kept) => *kept = sound,
            None => sounds.push(sound),
        }
        self.shown = None;
    }

    pub(crate) fn deleted(&mut self, guild: &str, id: &str) {
        if let Some(sounds) = self.servers.get_mut(guild) {
            sounds.retain(|sound| sound.id != id);
            self.shown = None;
        }
    }

    pub(crate) fn find(
        &self,
        snapshot: &Snapshot,
        me: &str,
        guild: &str,
        channel: &str,
        id: &str,
    ) -> Option<Sound> {
        let allowed = allowed(snapshot, me, guild, channel)?;
        self.all()
            .find(|sound| sound.id == id && playable(sound, guild, allowed))
            .cloned()
    }

    fn all(&self) -> impl Iterator<Item = &Sound> {
        self.defaults.iter().chain(self.servers.values().flatten())
    }

    pub(crate) fn groups(
        &mut self,
        snapshot: &Snapshot,
        me: &str,
        guild: &str,
        channel: &str,
    ) -> Option<Option<Arc<[SoundGroup]>>> {
        let allowed = allowed(snapshot, me, guild, channel);
        if self.shown == Some(allowed) {
            return None;
        }
        self.shown = Some(allowed);
        let Some(allowed) = allowed else {
            return Some(None);
        };
        let groups = grouped(
            snapshot,
            &self.defaults,
            &self.servers,
            &self.favorites,
            guild,
            |sound| playable(sound, guild, allowed),
        );
        Some(Some(groups.into()))
    }

    pub(crate) fn play(&self, discord: &Discord, hearing: &Arc<Hearing>, id: &str, volume: f32) {
        let (discord, hearing, files, id) = (
            discord.clone(),
            hearing.clone(),
            self.files.clone(),
            id.to_owned(),
        );
        tokio::spawn(async move {
            let played = async {
                let kept = files.lock().unwrap().get(&id);
                let data = match kept {
                    Some(data) => data,
                    None => {
                        let data: Arc<[u8]> = discord.sound_file(&id).await?.into();
                        files.lock().unwrap().keep(&id, data.clone());
                        data
                    }
                };
                let samples = tokio::task::spawn_blocking(move || decode(&data)).await??;
                hearing.play(samples, volume);
                anyhow::Ok(())
            };
            if let Err(error) = played.await {
                tracing::warn!(
                    error = format!("{error:#}"),
                    sound = id,
                    "could not play a soundboard sound"
                );
            }
        });
    }
}

pub(crate) fn gain(snapshot: &Snapshot) -> f32 {
    (snapshot.soundboard_volume.unwrap_or(DEFAULT_VOLUME) / 100.0).clamp(0.0, 1.0)
}

pub fn join_sound<'a>(snapshot: &'a Snapshot, guild: &str) -> Option<&'a JoinSound> {
    let server = (guild != PRIVATE)
        .then(|| {
            snapshot
                .join_sounds
                .iter()
                .find(|join| join.server.as_deref() == Some(guild))
        })
        .flatten();
    server.or_else(|| {
        snapshot
            .join_sounds
            .iter()
            .find(|join| join.server.is_none())
    })
}

pub(crate) fn nitro(snapshot: &Snapshot) -> bool {
    snapshot
        .account
        .as_ref()
        .is_some_and(|account| account.premium_type > 0)
}

fn allowed(snapshot: &Snapshot, me: &str, guild: &str, channel: &str) -> Option<Allowed> {
    let nitro = nitro(snapshot);
    if guild == PRIVATE {
        return Some(Allowed { everywhere: nitro });
    }
    let server = snapshot.servers.iter().find(|server| server.id == guild)?;
    let found = server
        .voice_channels
        .iter()
        .find(|found| found.id == channel)?;
    let permissions = server.channel_permissions(found, me, &server.marks.roles);
    let needed = permission::SPEAK | permission::USE_SOUNDBOARD;
    (permissions & needed == needed).then_some(Allowed {
        everywhere: nitro && permissions & permission::USE_EXTERNAL_SOUNDS != 0,
    })
}

fn playable(sound: &Sound, guild: &str, allowed: Allowed) -> bool {
    sound.available
        && match &sound.guild {
            None => true,
            Some(own) => own == guild || allowed.everywhere,
        }
}

#[derive(Default)]
struct Files {
    kept: VecDeque<(String, Arc<[u8]>)>,
    size: usize,
}

impl Files {
    fn get(&mut self, id: &str) -> Option<Arc<[u8]>> {
        let at = self.kept.iter().position(|(kept, _)| kept == id)?;
        let found = self.kept.remove(at)?;
        let data = found.1.clone();
        self.kept.push_back(found);
        Some(data)
    }

    fn keep(&mut self, id: &str, data: Arc<[u8]>) {
        if self.kept.iter().any(|(kept, _)| kept == id) {
            return;
        }
        self.size += data.len();
        self.kept.push_back((id.to_owned(), data));
        while self.size > KEPT_FILES
            && let Some((_, gone)) = self.kept.pop_front()
        {
            self.size -= gone.len();
        }
    }
}

pub(crate) fn decode(data: &[u8]) -> Result<Vec<i16>> {
    let mut file = Video::open_sound(Cursor::new(data)).context("not a sound SelixyYap can play")?;
    let (rate, channels) = file.sound.context("the file has no sound")?;
    let mut resampler = Resampler::new(rate, channels);
    let longest = LONGEST_SECONDS * crate::audio_io::RATE as usize * 2;
    let mut samples = Vec::new();
    while samples.len() < longest && file.decode_sound()?.is_some() {
        let sound = file.sound();
        resampler.follow(sound.rate, sound.channels);
        samples.extend(
            resampler
                .run(sound.samples)
                .into_iter()
                .map(|sample| (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16),
        );
    }
    if samples.is_empty() {
        bail!("the sound is empty");
    }
    samples.truncate(longest);
    samples.shrink_to_fit();
    Ok(samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../testing/fixtures")
                .join(name),
        )
        .unwrap()
    }

    #[test]
    fn decodes_mp3_and_ogg_to_48_khz_stereo() {
        for (name, seconds) in [("soundboard-tone.mp3", 0.5), ("voice-tone.ogg", 2.0)] {
            let samples = decode(&fixture(name)).unwrap();
            let length = samples.len() as f32 / 2.0 / crate::audio_io::RATE as f32;
            assert!((length - seconds).abs() < 0.1, "{name} lasts {length} s");
            let loudest = samples
                .iter()
                .map(|sample| sample.unsigned_abs())
                .max()
                .unwrap();
            assert!(loudest > 3000, "{name} peaks at {loudest}");
        }
        assert!(decode(b"not a sound").is_err());
    }

    #[test]
    fn keeps_the_latest_files_up_to_their_size() {
        let mut files = Files::default();
        let half: Arc<[u8]> = vec![0; KEPT_FILES / 2].into();
        files.keep("1", half.clone());
        files.keep("2", half.clone());
        assert!(files.get("1").is_some());
        files.keep("3", half);
        assert!(files.get("2").is_none());
        assert!(files.get("1").is_some() && files.get("3").is_some());
    }

    #[test]
    fn plays_discords_sounds_anywhere_and_a_servers_in_it() {
        let sound = |guild: Option<&str>, available| Sound {
            id: "1".into(),
            name: "quack".into(),
            guild: guild.map(str::to_owned),
            volume: 1.0,
            emoji_id: None,
            emoji_name: None,
            available,
        };
        let without = Allowed { everywhere: false };
        let with = Allowed { everywhere: true };
        assert!(playable(&sound(None, true), PRIVATE, without));
        assert!(playable(&sound(Some("10"), true), "10", without));
        assert!(!playable(&sound(Some("10"), true), "11", without));
        assert!(playable(&sound(Some("10"), true), "11", with));
        assert!(!playable(&sound(Some("10"), false), "10", with));
    }
}
