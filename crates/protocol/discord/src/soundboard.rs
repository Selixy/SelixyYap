use std::{collections::HashMap, sync::Arc};

use anyhow::Result;
use selixyyap_discord::{
    ready,
    service::{Discord, Live, Snapshot},
    soundboard::Sound,
};
use selixyyap_model::voice::{SoundChoice, SoundGroup};

const CATALOG_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

pub struct Catalog {
    pub defaults: Arc<[Sound]>,
    pub servers: HashMap<String, Vec<Sound>>,
    pub favorites: Vec<String>,
}

impl Catalog {
    pub async fn load(discord: &Discord) -> Result<Self> {
        let mut live = discord.live();
        let guilds: Vec<String> = discord
            .snapshots()
            .borrow()
            .servers
            .iter()
            .map(|server| server.id.clone())
            .collect();
        discord.request_soundboard(guilds.clone());
        let (defaults, favorites) =
            tokio::try_join!(discord.default_sounds(), discord.favorite_sounds())?;
        let mut servers = HashMap::new();
        let _ = tokio::time::timeout(CATALOG_WAIT, async {
            while servers.len() < guilds.len() {
                match live.recv().await {
                    Ok(Live::SoundboardSounds { guild, sounds }) => {
                        servers.insert(guild, sounds);
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    Ok(_) | Err(_) => {}
                }
            }
        })
        .await;
        Ok(Self {
            defaults,
            servers,
            favorites,
        })
    }

    pub fn groups(&self, snapshot: &Snapshot) -> Vec<SoundGroup> {
        grouped(
            snapshot,
            &self.defaults,
            &self.servers,
            &self.favorites,
            "",
            |sound| sound.available,
        )
    }
}

pub fn grouped(
    snapshot: &Snapshot,
    defaults: &[Sound],
    servers: &HashMap<String, Vec<Sound>>,
    favorites: &[String],
    first: &str,
    fits: impl Fn(&Sound) -> bool,
) -> Vec<SoundGroup> {
    let all = || defaults.iter().chain(servers.values().flatten());
    let choices = |sounds: &mut dyn Iterator<Item = &Sound>| -> Vec<SoundChoice> {
        sounds
            .filter(|sound| fits(sound))
            .map(|sound| choice(sound, favorites.contains(&sound.id)))
            .collect()
    };
    let mut groups = Vec::new();
    let favorite = choices(
        &mut favorites
            .iter()
            .filter_map(|id| all().find(|sound| &sound.id == id)),
    );
    if !favorite.is_empty() {
        groups.push(SoundGroup {
            name: "Favorites".into(),
            sounds: favorite,
        });
    }
    let mut ordered: Vec<&_> = snapshot.servers.iter().collect();
    ordered.sort_by_key(|server| server.id != first);
    groups.extend(ordered.into_iter().filter_map(|server| {
        let sounds = choices(&mut servers.get(&server.id)?.iter());
        (!sounds.is_empty()).then(|| SoundGroup {
            name: server.name.clone(),
            sounds,
        })
    }));
    let defaults = choices(&mut defaults.iter());
    if !defaults.is_empty() {
        groups.push(SoundGroup {
            name: "Default".into(),
            sounds: defaults,
        });
    }
    groups
}

fn choice(sound: &Sound, favorite: bool) -> SoundChoice {
    let picture = sound
        .emoji_id
        .as_deref()
        .map(|id| ready::custom_emoji(id, false, 48));
    SoundChoice {
        id: sound.id.clone(),
        name: sound.name.clone(),
        emoji: match picture {
            Some(_) => String::new(),
            None => sound.emoji_name.clone().unwrap_or_default(),
        },
        picture,
        favorite,
        guild: sound.guild.clone(),
    }
}
