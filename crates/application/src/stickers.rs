use super::*;
use selixyyap_model::chat::{Permission, Sticker, StickerCollection};

#[derive(Clone, Debug)]
pub enum StickerPicture {
    Loading,
    Shown(Arc<Picture>),
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StickerUse {
    pub sticker: Sticker,
    pub uses: u32,
}

pub const FREQUENT_STICKERS: usize = 8;

#[derive(Clone, Debug, Default)]
pub struct ServerStickers {
    pub id: String,
    pub name: String,
    pub stickers: Vec<Sticker>,
}

#[derive(Clone, Debug, Default)]
pub struct StickerPicker {
    pub open: bool,
    pub server_for: Option<String>,
    pub external: bool,
    pub servers: Vec<ServerStickers>,
    pub query: String,
    pub uses: Vec<StickerUse>,
    pub favorites: Vec<Sticker>,
    pub packs: Vec<StickerCollection>,
    pub loading: bool,
    pub error: Option<String>,
    pub pictures: HashMap<String, StickerPicture>,
    prefetched: HashSet<String>,
    #[cfg(feature = "discord")]
    prefetched_servers: HashMap<String, Arc<Vec<selixyyap_discord::stickers::Sticker>>>,
    pub(super) asked: bool,
}

pub struct ListedCollection<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub stickers: Vec<(&'a Sticker, bool)>,
}

impl<'a> ListedCollection<'a> {
    fn of(
        id: &'a str,
        name: &'a str,
        stickers: impl Iterator<Item = &'a Sticker>,
        search: &str,
        usable: impl Fn(&Sticker) -> bool,
    ) -> Option<Self> {
        let stickers: Vec<(&'a Sticker, bool)> = stickers
            .filter(|sticker| search.is_empty() || sticker.name.to_lowercase().contains(search))
            .map(|sticker| (sticker, usable(sticker)))
            .collect();
        (!stickers.is_empty()).then_some(Self { id, name, stickers })
    }
}

impl StickerPicker {
    pub fn collections(&self, nitro: bool) -> Vec<StickerCollection> {
        self.listed(nitro)
            .into_iter()
            .map(|listed| StickerCollection {
                id: listed.id.to_owned(),
                name: listed.name.to_owned(),
                stickers: listed
                    .stickers
                    .into_iter()
                    .map(|(sticker, usable)| Sticker {
                        usable,
                        ..sticker.clone()
                    })
                    .collect(),
            })
            .collect()
    }

    pub fn listed(&self, nitro: bool) -> Vec<ListedCollection<'_>> {
        let search = self.query.trim().to_lowercase();
        let here = self.server_for.as_deref();
        let mut from: HashMap<&str, Option<&str>> = HashMap::new();
        for server in &self.servers {
            for sticker in &server.stickers {
                from.insert(sticker.id.as_str(), Some(server.id.as_str()));
            }
        }
        for pack in &self.packs {
            for sticker in &pack.stickers {
                from.insert(sticker.id.as_str(), None);
            }
        }
        let usable = |sticker: &Sticker| match from.get(sticker.id.as_str()) {
            Some(None) => true,
            Some(Some(server)) => here == Some(*server) || (nitro && self.external),
            None => false,
        };
        let mut listed = vec![];
        for (id, name, stickers) in [("favorites", "Favorites", self.favorites.iter())] {
            if let Some(collection) = ListedCollection::of(id, name, stickers, &search, usable) {
                listed.push(collection);
            }
        }
        if let Some(collection) = ListedCollection::of(
            "frequent",
            "Frequently Used",
            self.frequent_stickers(),
            &search,
            usable,
        ) {
            listed.push(collection);
        }
        let mut servers: Vec<&ServerStickers> = self
            .servers
            .iter()
            .filter(|server| !server.stickers.is_empty())
            .collect();
        servers
            .sort_by_key(|server| (here != Some(server.id.as_str()), server.name.to_lowercase()));
        for server in servers {
            let where_it_is =
                |_sticker: &Sticker| here == Some(server.id.as_str()) || (nitro && self.external);
            if let Some(collection) = ListedCollection::of(
                &server.id,
                &server.name,
                server.stickers.iter(),
                &search,
                where_it_is,
            ) {
                listed.push(collection);
            }
        }
        for pack in &self.packs {
            if let Some(collection) =
                ListedCollection::of(&pack.id, &pack.name, pack.stickers.iter(), &search, |_| {
                    true
                })
            {
                listed.push(collection);
            }
        }
        listed
    }

    fn frequent_stickers(&self) -> impl Iterator<Item = &Sticker> {
        let mut used: Vec<&StickerUse> = self.uses.iter().filter(|used| used.uses > 0).collect();
        used.sort_by(|a, b| {
            b.uses
                .cmp(&a.uses)
                .then_with(|| a.sticker.name.cmp(&b.sticker.name))
        });
        let sent: Vec<&Sticker> = used
            .into_iter()
            .take(FREQUENT_STICKERS)
            .map(|used| &used.sticker)
            .collect();
        if !sent.is_empty() {
            return sent.into_iter();
        }
        self.packs
            .iter()
            .flat_map(|pack| &pack.stickers)
            .take(FREQUENT_STICKERS)
            .collect::<Vec<&Sticker>>()
            .into_iter()
    }
}

impl AppState {
    pub fn can_pick_stickers(&self) -> bool {
        self.can_pick_gifs()
    }
}

impl Application {
    pub(super) fn open_stickers(&mut self) -> Vec<Effect> {
        self.state.stickers.open = true;
        self.follow_sticker_server();
        self.state.stickers.asked = false;
        let mut effects = self.load_sticker_packs();
        effects.extend(self.prefetch_stickers());
        effects
    }

    pub(super) fn close_stickers(&mut self) -> Vec<Effect> {
        let picker = &mut self.state.stickers;
        picker.open = false;
        picker.pictures = HashMap::new();
        picker.servers = Vec::new();
        vec![]
    }

    pub(super) fn follow_sticker_server(&mut self) {
        self.state.stickers.server_for = self.state.selected.as_deref().and_then(room_server);
        self.state.stickers.external = self.may_use_external(Permission::UseExternalStickers);
        if !self.state.stickers.open {
            return;
        }
        self.state.stickers.servers = self
            .snapshot_stickers()
            .into_iter()
            .map(|(id, name, stickers)| ServerStickers { id, name, stickers })
            .collect();
    }

    #[cfg(feature = "discord")]
    fn snapshot_stickers(&self) -> Vec<(String, String, Vec<Sticker>)> {
        let Some(snapshot) = &self.discord else {
            return vec![];
        };
        snapshot
            .servers
            .iter()
            .map(|server| {
                let stickers = server
                    .stickers
                    .iter()
                    .filter(|sticker| !sticker.unavailable)
                    .map(|sticker| Sticker {
                        picture: selixyyap_discord::ready::sticker_at(
                            &sticker.id,
                            sticker.format,
                            selixyyap_discord::stickers::TILE_SIZE,
                        ),
                        id: sticker.id.clone(),
                        name: sticker.name.clone(),
                        format: sticker.format,
                        usable: true,
                    })
                    .collect();
                (server.id.clone(), server.name.clone(), stickers)
            })
            .collect()
    }

    #[cfg(not(feature = "discord"))]
    fn snapshot_stickers(&self) -> Vec<(String, String, Vec<Sticker>)> {
        vec![]
    }

    #[cfg(feature = "discord")]
    fn server_name(&self, id: &str) -> String {
        self.discord
            .as_ref()
            .and_then(|snapshot| snapshot.servers.iter().find(|server| server.id == id))
            .map(|server| server.name.clone())
            .unwrap_or_default()
    }

    pub(super) fn load_sticker_packs(&mut self) -> Vec<Effect> {
        let picker = &mut self.state.stickers;
        if picker.loading || picker.asked || !picker.packs.is_empty() {
            return vec![];
        }
        picker.asked = true;
        picker.loading = true;
        picker.error = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::StickerPacks,
        ))]
    }

    pub(super) fn sticker_packs_came(
        &mut self,
        result: Result<Vec<StickerCollection>, String>,
    ) -> Vec<Effect> {
        let picker = &mut self.state.stickers;
        picker.loading = false;
        match result {
            Ok(packs) => {
                picker.packs = packs;
                picker.error = None;
            }
            Err(error) => picker.error = Some(error),
        }
        self.prefetch_stickers()
    }

    pub(super) fn kept_sticker_packs_came(&mut self, packs: Vec<StickerCollection>) -> Vec<Effect> {
        let picker = &mut self.state.stickers;
        picker.loading = false;
        if !picker.packs.is_empty() {
            return vec![];
        }
        picker.packs = packs;
        self.prefetch_stickers()
    }

    #[cfg_attr(
        not(feature = "discord"),
        allow(
            clippy::needless_pass_by_ref_mut,
            reason = "builds with Discord change it"
        )
    )]
    pub(super) fn follow_picker_stickers(
        &mut self,
        server: &str,
        stickers: &[selixyyap_model::chat::ServerSticker],
    ) {
        #[cfg(feature = "discord")]
        {
            let Some(guild) = server.strip_prefix("discord:") else {
                return;
            };
            if !self.state.stickers.open {
                return;
            }
            let stickers: Vec<Sticker> = stickers
                .iter()
                .filter(|sticker| sticker.available)
                .map(|sticker| Sticker {
                    picture: selixyyap_discord::ready::sticker_at(
                        &sticker.id,
                        sticker.format.into(),
                        selixyyap_discord::stickers::TILE_SIZE,
                    ),
                    id: sticker.id.clone(),
                    name: sticker.form.name.clone(),
                    format: sticker.format.into(),
                    usable: true,
                })
                .collect();
            let name = self.server_name(guild);
            let picker = &mut self.state.stickers;
            match picker.servers.iter_mut().find(|known| known.id == guild) {
                Some(known) => known.stickers = stickers,
                None => picker.servers.push(ServerStickers {
                    id: guild.to_owned(),
                    name,
                    stickers,
                }),
            }
        }
        #[cfg(not(feature = "discord"))]
        let _ = (server, stickers);
    }

    pub(super) fn prefetch_stickers(&mut self) -> Vec<Effect> {
        let picker = &mut self.state.stickers;
        let mut wanted = vec![];
        for pack in &picker.packs {
            if picker.prefetched.insert(pack.id.clone()) {
                wanted.extend(pictures(pack));
            }
        }
        #[cfg(feature = "discord")]
        for server in self.discord.iter().flat_map(|snapshot| &snapshot.servers) {
            let fetched = picker.prefetched_servers.get(&server.id);
            if fetched.is_some_and(|fetched| Arc::ptr_eq(fetched, &server.stickers)) {
                continue;
            }
            picker
                .prefetched_servers
                .insert(server.id.clone(), server.stickers.clone());
            wanted.extend(
                server
                    .stickers
                    .iter()
                    .filter(|sticker| !sticker.unavailable)
                    .map(|sticker| {
                        selixyyap_discord::ready::sticker_at(
                            &sticker.id,
                            sticker.format,
                            selixyyap_discord::stickers::TILE_SIZE,
                        )
                    }),
            );
        }
        for sticker in &picker.favorites {
            if picker.prefetched.insert(format!("favorite:{}", sticker.id)) {
                wanted.push(sticker.picture.clone());
            }
        }
        #[cfg(feature = "discord")]
        wanted.retain(|url| !selixyyap_discord::cache::picture_is_kept(url));
        (!wanted.is_empty())
            .then_some(Effect::Backend(Command::Discord(
                DiscordCommand::PrefetchPictures(wanted),
            )))
            .into_iter()
            .collect()
    }

    pub(super) fn stickers_shown(&mut self, shown: Vec<String>) -> Vec<Effect> {
        let picker = &mut self.state.stickers;
        if !picker.open {
            return vec![];
        }
        let kept: HashSet<&str> = shown.iter().map(String::as_str).collect();
        picker.pictures.retain(|url, _| kept.contains(url.as_str()));
        let mut effects = vec![];
        for url in shown {
            if url.is_empty() || picker.pictures.contains_key(&url) {
                continue;
            }
            picker.pictures.insert(url.clone(), StickerPicture::Loading);
            effects.push(Effect::Backend(Command::Discord(
                DiscordCommand::StickerPicture { url },
            )));
        }
        effects
    }

    pub(super) fn sticker_picture_came(&mut self, url: String, picture: Option<Arc<Picture>>) {
        let picker = &mut self.state.stickers;
        let Some(shown) = picker.pictures.get_mut(&url) else {
            return;
        };
        *shown = match picture {
            Some(picture) => StickerPicture::Shown(picture),
            None => StickerPicture::Failed,
        };
    }

    pub(super) fn pick_sticker(&mut self, id: String) -> Vec<Effect> {
        let Some(room) = self.state.selected.clone() else {
            return vec![];
        };
        if !self.state.can_pick_stickers() {
            return vec![];
        }
        let picked = self
            .state
            .stickers
            .listed(self.discord_nitro())
            .into_iter()
            .flat_map(|collection| collection.stickers)
            .find(|(sticker, _)| sticker.id == id)
            .filter(|(_, usable)| *usable)
            .map(|(sticker, _)| sticker.clone());
        let Some(sticker) = picked else {
            return vec![];
        };
        let uses = &mut self.state.stickers.uses;
        match uses.iter_mut().find(|used| used.sticker.id == sticker.id) {
            Some(used) => used.uses = used.uses.saturating_add(1),
            None => uses.push(StickerUse {
                sticker: sticker.clone(),
                uses: 1,
            }),
        }
        let mut effects = self.close_stickers();
        effects.push(Effect::Backend(Command::Discord(
            DiscordCommand::SendSticker { room, id },
        )));
        effects
    }

    pub(super) fn search_stickers(&mut self, query: String) -> Vec<Effect> {
        self.state.stickers.query = query;
        vec![]
    }

    pub(super) fn favorite_sticker(&mut self, id: String) -> Vec<Effect> {
        if let Some(index) = self
            .state
            .stickers
            .favorites
            .iter()
            .position(|sticker| sticker.id == id)
        {
            self.state.stickers.favorites.remove(index);
            return vec![];
        }
        let nitro = self.discord_nitro();
        let Some(sticker) = self
            .state
            .stickers
            .listed(nitro)
            .into_iter()
            .flat_map(|collection| collection.stickers)
            .find(|(sticker, _)| sticker.id == id)
            .map(|(sticker, _)| sticker.clone())
        else {
            return vec![];
        };
        self.state.stickers.favorites.push(sticker);
        vec![]
    }

    pub(super) fn sticker_sent(&mut self, room: String, result: Result<(), String>) {
        if self.state.selected.as_ref() != Some(&room) {
            return;
        }
        if let Err(error) = result {
            self.state.notice = Some(error);
        }
    }

    pub fn sticker_uses(&self) -> &[StickerUse] {
        &self.state.stickers.uses
    }

    pub fn remember_sticker_uses(&mut self, uses: Vec<StickerUse>) {
        for used in uses {
            match self
                .state
                .stickers
                .uses
                .iter_mut()
                .find(|known| known.sticker.id == used.sticker.id)
            {
                Some(known) => known.uses = known.uses.max(used.uses),
                None => self.state.stickers.uses.push(used),
            }
        }
    }

    pub fn sticker_favorites(&self) -> &[Sticker] {
        &self.state.stickers.favorites
    }

    pub fn remember_sticker_favorites(&mut self, favorites: Vec<Sticker>) {
        let kept = &mut self.state.stickers.favorites;
        for sticker in favorites {
            if !kept.iter().any(|known| known.id == sticker.id) {
                kept.push(sticker);
            }
        }
    }
}

pub(super) fn room_server(id: &str) -> Option<String> {
    let (guild, _) = discord::parse_room(id)?;
    guild
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| guild.to_owned())
}

fn pictures(collection: &StickerCollection) -> impl Iterator<Item = String> + '_ {
    collection
        .stickers
        .iter()
        .map(|sticker| sticker.picture.clone())
}

#[cfg(test)]
mod tests {
    use super::room_server;

    #[test]
    fn a_dm_names_no_server_for_stickers() {
        assert_eq!(
            room_server("discord:1400000000000000100:1400000000000000102"),
            Some("1400000000000000100".into())
        );
        assert_eq!(room_server("discord:@me:1400000000000000120"), None);
        assert_eq!(room_server("matrix:!room:example.org"), None);
    }
}
