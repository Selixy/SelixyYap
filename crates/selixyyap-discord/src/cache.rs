mod saved_notice;
mod sealed;

use std::{
    fmt::Write as _,
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, RwLock},
    time::Duration,
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use tokio::sync::watch;

use crate::{
    member_list::MemberList,
    message::{Message, Names, SavedNames},
    profile::Profile,
    service::{Snapshot, Status},
};

const SAVE_DELAY: Duration = Duration::from_secs(20);
const PICTURE_PATHS: [&str; 11] = [
    "/assets/",
    "/app-assets/",
    "/app-icons/",
    "/avatars/",
    "/banners/",
    "/embed/avatars/",
    "/guilds/",
    "/icons/",
    "/media/v1/collectibles-shop/",
    "/emojis/",
    "/stickers/",
];
const PICTURES_SIZE: u64 = 64 * 1024 * 1024;
const PREVIEWS_SIZE: u64 = 192 * 1024 * 1024;
const GIFS_SIZE: u64 = 200 * 1024 * 1024;
const LARGEST_PICTURE: usize = 8 * 1024 * 1024;
const CHANNELS: usize = 300;
pub const CHANNEL_MESSAGES: usize = 100;
const PROFILES: usize = 500;

pub(crate) use sealed::Key;
pub(crate) use sealed::{new_key, read_key, write_key};

static FILE: Mutex<Option<PathBuf>> = Mutex::new(None);
static LOGIN: Mutex<Option<String>> = Mutex::new(None);
static KEY: Mutex<Option<Key>> = Mutex::new(None);
static LISTS: Mutex<Vec<MemberList>> = Mutex::new(Vec::new());

#[derive(Deserialize)]
struct Saved {
    snapshot: Arc<Snapshot>,
    #[serde(default)]
    names: SavedNames,
    #[serde(default)]
    lists: Vec<MemberList>,
}

#[derive(Serialize)]
struct Saving<'a> {
    snapshot: &'a Snapshot,
    names: LockedNames<'a>,
    lists: &'a [MemberList],
}

struct LockedNames<'a>(&'a RwLock<Names>);

impl Serialize for LockedNames<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let names = self
            .0
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        names.saving().serialize(serializer)
    }
}

#[derive(Default)]
pub(crate) struct Loaded {
    pub snapshot: Snapshot,
    pub names: Names,
    pub lists: Vec<MemberList>,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn keep_in(file: PathBuf) {
    *lock(&FILE) = Some(file);
    if let (Some(pictures), Some(gifs), Some(messages), Some(profiles), Some(videos)) = (
        pictures(),
        gifs(),
        messages_directory(),
        profiles_directory(),
        videos(),
    ) {
        let text = [self::file(), favorite_gifs_file()];
        let previews = previews();
        let earlier = pictures.with_extension("earlier");
        if let Some(previews) = &previews
            && !previews.exists()
        {
            let _ = std::fs::rename(&pictures, &earlier);
            let _ = std::fs::create_dir_all(previews);
        }
        std::thread::spawn(move || {
            let _ = std::fs::remove_dir_all(&earlier);
            unsealed(text.into_iter().flatten(), [&messages, &profiles]);
            if let Some(previews) = &previews {
                prune(previews, PREVIEWS_SIZE, usize::MAX);
            }
            prune(&pictures, PICTURES_SIZE, usize::MAX);
            for_each_file(&gifs, |file| {
                if is_gif_download(file) {
                    let _ = std::fs::remove_file(file);
                }
            });
            prune(&gifs, GIFS_SIZE, usize::MAX);
            prune(&messages, u64::MAX, CHANNELS);
            prune(&profiles, u64::MAX, PROFILES);
            prune(&videos, 0, 0);
        });
    }
}

fn unsealed(files: impl Iterator<Item = PathBuf>, directories: [&Path; 2]) {
    let kept = directories
        .into_iter()
        .filter_map(|directory| std::fs::read_dir(directory).ok())
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|file| {
            file.extension()
                .is_some_and(|extension| extension == "json")
        });
    for file in files.chain(kept) {
        if file.is_file() && !sealed::is_sealed(&file) {
            let _ = std::fs::remove_file(&file);
        }
    }
}

fn file() -> Option<PathBuf> {
    lock(&FILE).clone()
}

pub(crate) fn games_file() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-games.json"))
}

pub(crate) fn build_number() -> Option<u64> {
    std::fs::read_to_string(build_number_file()?)
        .ok()?
        .trim()
        .parse()
        .ok()
        .filter(|&number| number > 0)
}

pub(crate) fn keep_build_number(number: u64) {
    let Some(file) = build_number_file() else {
        return;
    };
    if let Err(error) = write_bytes(&file, format!("{number}\n").as_bytes()) {
        tracing::warn!(%error, "could not keep Discord's build number");
    }
}

fn build_number_file() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-build-number"))
}

fn pictures() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-pictures"))
}

fn previews() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-previews"))
}

fn favorite_gifs_file() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-favorite-gifs.json"))
}

pub fn favorite_gifs() -> Option<Vec<crate::gifs::Favorite>> {
    let settings: String = read_sealed(&favorite_gifs_file()?, "the saved favourite GIFs")?;
    crate::gifs::read_favorites(&settings)
}

pub fn pictures_kept() -> usize {
    pictures().map(|folder| kept_in(&folder)).unwrap_or(0)
}

fn kept_in(folder: &std::path::Path) -> usize {
    std::fs::read_dir(folder)
        .map(|entries| entries.filter_map(Result::ok).count())
        .unwrap_or(0)
}

pub fn keep_favorite_gifs(favorites: &[crate::gifs::Favorite]) {
    let Some(file) = favorite_gifs_file() else {
        return;
    };
    if let Err(error) = write_sealed(&file, &crate::gifs::write_favorites(favorites)) {
        tracing::warn!(%error, "could not save the favourite GIFs");
    }
}

fn gifs() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-gifs"))
}

fn gif_home() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-gif-home"))
}

fn gif_home_answer_file() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-gif-home.json"))
}

pub const GIF_HOME_FRESH: u64 = 24 * 60 * 60 * 1000;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptHome {
    pub fetched: u64,
    pub terms: Vec<KeptTerm>,
    pub preview: Option<KeptHomeGif>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptTerm {
    pub name: String,
    pub src: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptHomeGif {
    pub id: Option<String>,
    pub url: String,
    pub src: String,
    pub gif_src: String,
    pub width: u32,
    pub height: u32,
}

pub fn gif_home_answer() -> Option<KeptHome> {
    read_home(&gif_home_answer_file()?)
}

fn read_home(file: &std::path::Path) -> Option<KeptHome> {
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

pub fn keep_gif_home_answer(home: &KeptHome) {
    let Some(file) = gif_home_answer_file() else {
        return;
    };
    write_home(&file, home);
}

fn write_home(file: &std::path::Path, home: &KeptHome) {
    let Ok(text) = serde_json::to_vec(home) else {
        return;
    };
    if let Err(error) = write_bytes(file, &text) {
        tracing::warn!(%error, "could not keep the GIF picker's home");
    }
}

pub fn gif_home_is_fresh(fetched: u64) -> bool {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_millis() as u64)
        .unwrap_or_default();
    now.saturating_sub(fetched) < GIF_HOME_FRESH
}

fn gif_file(url: &str) -> Option<PathBuf> {
    Some(gifs()?.join(hash(url)))
}

pub fn kept_gif(url: &str) -> Option<PathBuf> {
    let file = gif_file(url).filter(|file| file.is_file())?;
    touch(&file);
    Some(file)
}

pub fn has_gif(url: &str) -> bool {
    gif_file(url).is_some_and(|file| file.is_file())
}

pub fn skip_gif_ahead(url: &str) {
    if let Some(file) = gif_file(url) {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        let _ = open_in_folder(&options, &file.with_extension("skip"));
    }
}

pub fn gif_ahead_skipped(url: &str) -> bool {
    gif_file(url).is_some_and(|file| file.with_extension("skip").is_file())
}

pub fn gif_room() -> u64 {
    let Some(directory) = gifs() else { return 0 };
    let mut used = 0;
    for_each_file(&directory, |file| {
        used += std::fs::metadata(file).map_or(0, |metadata| metadata.len());
    });
    (GIFS_SIZE / 4 * 3).saturating_sub(used)
}

fn for_each_file(directory: &Path, mut each: impl FnMut(&Path)) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        each(&entry.path());
    }
}

fn is_gif_download(file: &Path) -> bool {
    file.extension()
        .is_some_and(|extension| extension == "download")
}

pub fn kept_gif_home(url: &str) -> Option<PathBuf> {
    let file = gif_home()?.join(hash(url));
    file.is_file().then_some(file)
}

pub fn keep_gif_home(url: &str, from: &Path) -> Option<PathBuf> {
    let file = gif_home()?.join(hash(url));
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).ok()?;
    }
    match std::fs::rename(from, &file) {
        Ok(()) => Some(file),
        Err(error) => {
            tracing::warn!(%error, "could not keep one of the home's GIFs");
            None
        }
    }
}

pub fn retain_gif_home(urls: &[String]) {
    if let Some(directory) = gif_home() {
        retain_gifs_in(&directory, urls);
    }
}

pub fn retain_gif_thumbnails(urls: &[String]) {
    if let Some(directory) = gifs() {
        retain_gifs_in(&directory, urls);
    }
}

fn retain_gifs_in(directory: &Path, urls: &[String]) {
    let keep: std::collections::HashSet<PathBuf> =
        urls.iter().map(|url| directory.join(hash(url))).collect();
    for_each_file(directory, |file| {
        if !keep.contains(&file.with_extension("")) && !is_gif_download(file) {
            let _ = std::fs::remove_file(file);
        }
    });
}

pub fn gif_download(url: &str) -> Option<(PathBuf, std::fs::File)> {
    static DOWNLOADS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let number = DOWNLOADS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = gif_file(url)?.with_extension(format!("{number}.download"));
    std::fs::create_dir_all(file.parent()?).ok()?;
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let opened = options.open(&file).ok()?;
    Some((file, opened))
}

pub fn keep_gif(url: &str, thumbnail: KeptGif<'_>) -> Option<PathBuf> {
    let file = gif_file(url)?;
    let kept = match thumbnail {
        KeptGif::File(from) => std::fs::rename(from, &file).map_err(anyhow::Error::from),
        KeptGif::Bytes(data) => write_bytes(&file, data),
    };
    match kept {
        Ok(()) => Some(file),
        Err(error) => {
            tracing::warn!(%error, "could not keep a favourite GIF's thumbnail");
            None
        }
    }
}

pub enum KeptGif<'a> {
    File(&'a Path),
    Bytes(&'a [u8]),
}

fn sticker_packs_file() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-sticker-packs.json"))
}

pub const STICKER_PACKS_FRESH: u64 = 24 * 60 * 60 * 1000;

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeptStickerPacks {
    pub fetched: u64,
    pub packs: Vec<crate::stickers::Collection>,
}

pub fn sticker_packs() -> Option<KeptStickerPacks> {
    read_packs(&sticker_packs_file()?)
}

fn read_packs(file: &Path) -> Option<KeptStickerPacks> {
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

pub fn keep_sticker_packs(packs: Vec<crate::stickers::Collection>) {
    let Some(file) = sticker_packs_file() else {
        return;
    };
    write_packs(&file, packs);
}

fn write_packs(file: &Path, packs: Vec<crate::stickers::Collection>) {
    let kept = KeptStickerPacks {
        fetched: now(),
        packs,
    };
    let Ok(text) = serde_json::to_vec(&kept) else {
        return;
    };
    if let Err(error) = write_bytes(file, &text) {
        tracing::warn!(%error, "could not keep Discord's default sticker packs");
    }
}

pub fn sticker_packs_are_fresh(fetched: u64) -> bool {
    now().saturating_sub(fetched) < STICKER_PACKS_FRESH
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_millis() as u64)
        .unwrap_or_default()
}

fn messages_directory() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-messages"))
}

fn profiles_directory() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-profiles"))
}

pub fn videos() -> Option<PathBuf> {
    Some(file()?.with_file_name("discord-videos"))
}

fn hash(text: &str) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(text.as_bytes()) {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn current_login() -> Option<String> {
    lock(&LOGIN).clone()
}

fn current_key() -> Option<Key> {
    *lock(&KEY)
}

pub(crate) fn load(token: &str, key: Option<Key>) -> Loaded {
    *lock(&LOGIN) = Some(hash(token));
    *lock(&KEY) = key;
    let Some(saved) =
        file().and_then(|file| read_sealed::<Saved>(&file, "the saved Discord account"))
    else {
        return Loaded::default();
    };
    let mut snapshot = Arc::unwrap_or_clone(saved.snapshot);
    snapshot.status = Status::Connecting;
    for conversation in &mut snapshot.conversations {
        Arc::make_mut(conversation).call = false;
    }
    Loaded {
        snapshot,
        names: Names::restore(saved.names),
        lists: saved.lists,
    }
}

pub(crate) fn relogin(token: &str) {
    let login = hash(token);
    let Some(earlier) = lock(&LOGIN).replace(login.clone()) else {
        return;
    };
    let kept = [messages_directory(), profiles_directory(), previews()]
        .into_iter()
        .flatten()
        .filter_map(|directory| std::fs::read_dir(directory).ok())
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()));
    for file in [file(), favorite_gifs_file()]
        .into_iter()
        .flatten()
        .chain(kept)
    {
        if let Err(error) = sealed::relabel(&file, &earlier, &login)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(%error, "could not keep a Discord file for the refreshed login");
        }
    }
}

fn read_sealed<T: DeserializeOwned>(file: &Path, what: &str) -> Option<T> {
    let opening = match open_sealed(file) {
        Ok(opening) => opening,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            if error.kind() != std::io::ErrorKind::PermissionDenied {
                tracing::warn!(%error, "could not read {what}");
            }
            return None;
        }
    };
    match serde_json::from_reader(opening) {
        Ok(value) => Some(value),
        Err(error) => {
            tracing::warn!(%error, "could not read {what}");
            None
        }
    }
}

fn open_sealed(file: &Path) -> std::io::Result<sealed::Opening<std::fs::File>> {
    let denied = || std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    let (key, login) = (current_key(), current_login());
    let (Some(key), Some(login)) = (key, login) else {
        return Err(denied());
    };
    let (owner, opening) = sealed::open(file, &key)?;
    if owner != login {
        return Err(denied());
    }
    Ok(opening)
}

fn write_sealed(file: &Path, value: &impl Serialize) -> anyhow::Result<()> {
    write_sealed_with(file, |sealing| Ok(serde_json::to_writer(sealing, value)?))
}

fn write_sealed_with(
    file: &Path,
    fill: impl FnOnce(
        &mut sealed::Sealing<&mut std::io::BufWriter<std::fs::File>>,
    ) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let (Some(key), Some(login)) = (current_key(), current_login()) else {
        return Ok(());
    };
    write_with(file, |writer| {
        let mut sealing = sealed::seal(writer, &key, &login)?;
        fill(&mut sealing)?;
        sealing.finish()?;
        Ok(())
    })
}

pub(crate) fn keep_lists(lists: Vec<MemberList>) {
    *lock(&LISTS) = lists;
}

pub(crate) async fn keep(mut snapshots: watch::Receiver<Arc<Snapshot>>, names: Arc<RwLock<Names>>) {
    let Some(file) = file() else {
        return;
    };
    let mut ended = false;
    while !ended {
        ended = snapshots.changed().await.is_err();
        if !ended {
            tokio::time::sleep(SAVE_DELAY).await;
        }
        let snapshot = snapshots.borrow_and_update().clone();
        if snapshot.status != Status::Online {
            continue;
        }
        let (file, names, lists) = (file.clone(), names.clone(), lock(&LISTS).clone());
        let written =
            tokio::task::spawn_blocking(move || save(&file, &snapshot, &names, &lists)).await;
        if let Ok(Err(error)) = written {
            tracing::warn!(%error, "could not save the Discord account");
        }
    }
}

pub(crate) use saved_notice::saved_notice;

fn channel_file(channel: &str) -> Option<PathBuf> {
    if channel.is_empty() || !channel.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(messages_directory()?.join(format!("{channel}.json")))
}

pub fn messages(channel: &str) -> Vec<Message> {
    let Some(file) = channel_file(channel) else {
        return Vec::new();
    };
    let Some(messages) = read_sealed(&file, "a saved Discord channel") else {
        return Vec::new();
    };
    touch(&file);
    messages
}

pub fn merge_messages(channel: &str, incoming: Vec<Message>) {
    let mut merged = std::collections::BTreeMap::new();
    for message in messages(channel).into_iter().chain(incoming) {
        merged.insert(message.order(), message);
    }
    save_messages(channel, merged.into_values().collect());
}

pub fn save_messages(channel: &str, messages: Vec<Message>) {
    let Some(file) = channel_file(channel) else {
        return;
    };
    let newest = &messages[messages.len().saturating_sub(CHANNEL_MESSAGES)..];
    let written = write_sealed(&file, &newest);
    if let Err(error) = written {
        tracing::warn!(%error, "could not save a Discord channel");
    }
}

fn profile_file(guild: &str, user: &str) -> Option<PathBuf> {
    let number = |id: &str| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit());
    let name = match guild {
        crate::ready::PRIVATE if number(user) => format!("{user}.json"),
        _ if number(user) && number(guild) => format!("{user}-{guild}.json"),
        _ => return None,
    };
    Some(profiles_directory()?.join(name))
}

pub(crate) fn profile(guild: &str, user: &str) -> Option<Profile> {
    let file = profile_file(guild, user)?;
    let profile = read_sealed(&file, "a saved Discord profile")?;
    touch(&file);
    Some(profile)
}

pub(crate) fn save_profile(guild: &str, user: &str, profile: &Profile) {
    let Some(file) = profile_file(guild, user) else {
        return;
    };
    let written = write_sealed(&file, profile);
    if let Err(error) = written {
        tracing::warn!(%error, "could not save a Discord profile");
    }
}

fn picture_file(url: &str) -> Option<KeptPicture> {
    let (host, path) = url.split_once("://")?.1.split_once('/')?;
    let path = format!("/{path}");
    let proxied = host == "media.discordapp.net"
        || host.starts_with("images-ext-") && host.ends_with(".discordapp.net")
        || crate::client::test_server().is_some_and(|server| url.starts_with(server));
    let public = PICTURE_PATHS.iter().any(|kept| path.starts_with(kept));
    let name = hash(&unsigned(url));
    if public {
        Some(KeptPicture::Plain(pictures()?.join(name)))
    } else if proxied {
        Some(KeptPicture::Sealed(previews()?.join(name)))
    } else {
        None
    }
}

pub fn picture_is_kept(url: &str) -> bool {
    picture_file(url).is_some_and(|kept| kept.file().is_file())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeptPicture {
    Plain(PathBuf),
    Sealed(PathBuf),
}

impl KeptPicture {
    fn file(&self) -> &Path {
        match self {
            Self::Plain(file) | Self::Sealed(file) => file,
        }
    }

    pub fn length(&self) -> Option<u64> {
        let size = std::fs::metadata(self.file()).ok()?.len();
        match self {
            Self::Plain(_) => Some(size),
            Self::Sealed(_) => sealed::length(size),
        }
    }

    pub fn open(&self) -> std::io::Result<KeptReader> {
        Ok(match self {
            Self::Plain(file) => KeptReader::Plain(std::fs::File::open(file)?),
            Self::Sealed(file) => KeptReader::Sealed(open_sealed(file)?),
        })
    }

    fn read(&self) -> std::io::Result<Vec<u8>> {
        match self {
            Self::Plain(file) => std::fs::read(file),
            Self::Sealed(file) => {
                let mut opening = open_sealed(file)?;
                let mut data = Vec::with_capacity(opening.length() as usize);
                opening.read_to_end(&mut data)?;
                Ok(data)
            }
        }
    }

    fn write(&self, data: &[u8]) -> anyhow::Result<()> {
        match self {
            Self::Plain(file) => write_bytes(file, data),
            Self::Sealed(file) => write_sealed_with(file, |sealing| Ok(sealing.write_all(data)?)),
        }
    }
}

pub enum KeptReader {
    Plain(std::fs::File),
    Sealed(sealed::Opening<std::fs::File>),
}

impl KeptReader {
    pub fn length(&self) -> Option<u64> {
        match self {
            Self::Plain(file) => file.metadata().ok().map(|kept| kept.len()),
            Self::Sealed(opening) => Some(opening.length()),
        }
    }
}

impl Read for KeptReader {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(file) => file.read(out),
            Self::Sealed(opening) => opening.read(out),
        }
    }
}

impl Seek for KeptReader {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        match self {
            Self::Plain(file) => file.seek(to),
            Self::Sealed(opening) => opening.seek(to),
        }
    }
}

fn unsigned(url: &str) -> String {
    let Some((address, query)) = url.split_once('?') else {
        return url.to_owned();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            !["ex=", "is=", "hm="]
                .iter()
                .any(|signed| pair.starts_with(signed))
        })
        .collect();
    if kept.is_empty() {
        address.to_owned()
    } else {
        format!("{address}?{}", kept.join("&"))
    }
}

pub(crate) async fn picture(url: &str) -> Option<Vec<u8>> {
    let kept = picture_file(url)?;
    tokio::task::spawn_blocking(move || {
        let data = kept.read().ok()?;
        touch(kept.file());
        Some(data)
    })
    .await
    .ok()?
}

pub fn kept_picture(url: &str) -> Option<KeptPicture> {
    picture_file(url).filter(|kept| kept.file().is_file())
}

pub(crate) async fn keep_picture(url: &str, data: Vec<u8>) -> Option<Vec<u8>> {
    let kept = picture_file(url).filter(|_| data.len() <= LARGEST_PICTURE);
    let Some(kept) = kept else {
        return Some(data);
    };
    let (data, written) = tokio::task::spawn_blocking(move || {
        let written = kept.write(&data);
        (data, written)
    })
    .await
    .ok()?;
    if let Err(error) = written {
        tracing::warn!(%error, "could not keep a Discord picture");
    }
    Some(data)
}

fn touch(file: &Path) {
    if let Ok(kept) = std::fs::File::options().write(true).open(file) {
        let _ = kept.set_modified(std::time::SystemTime::now());
    }
}

fn prune(directory: &Path, size: u64, count: usize) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut kept: Vec<_> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let metadata = entry.metadata().ok()?;
            Some((metadata.modified().ok()?, metadata.len(), entry.path()))
        })
        .collect();
    let mut total: u64 = kept.iter().map(|(_, length, _)| length).sum();
    let mut left = kept.len();
    if total <= size && left <= count {
        return;
    }
    kept.sort();
    for (_, length, path) in kept {
        if total <= size / 4 * 3 && left <= count.saturating_mul(3) / 4 {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            total -= length;
            left -= 1;
        }
    }
}

pub fn forget() {
    for file in [
        file(),
        favorite_gifs_file(),
        gif_home_answer_file(),
        sticker_packs_file(),
    ]
    .into_iter()
    .flatten()
    {
        match std::fs::remove_file(&file) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => tracing::warn!(%error, "could not delete the saved Discord account"),
        }
    }
    for directory in [
        pictures(),
        previews(),
        gifs(),
        gif_home(),
        messages_directory(),
        profiles_directory(),
        videos(),
    ]
    .into_iter()
    .flatten()
    {
        match std::fs::remove_dir_all(&directory) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => tracing::warn!(%error, "could not delete kept Discord files"),
        }
    }
    lock(&LISTS).clear();
    *lock(&KEY) = None;
}

fn save(
    file: &Path,
    snapshot: &Snapshot,
    names: &RwLock<Names>,
    lists: &[MemberList],
) -> anyhow::Result<()> {
    let saving = Saving {
        snapshot,
        names: LockedNames(names),
        lists,
    };
    write_sealed(file, &saving)
}

fn write_bytes(file: &Path, data: &[u8]) -> anyhow::Result<()> {
    write_with(file, |writer| Ok(writer.write_all(data)?))
}

fn write_with(
    file: &Path,
    fill: impl FnOnce(&mut std::io::BufWriter<std::fs::File>) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let partial = file.with_extension("partial");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut writer = std::io::BufWriter::new(open_in_folder(&options, &partial)?);
    fill(&mut writer)?;
    writer.flush()?;
    drop(writer);
    std::fs::rename(&partial, file)?;
    Ok(())
}

pub(crate) fn open_in_folder(
    options: &std::fs::OpenOptions,
    file: &Path,
) -> std::io::Result<std::fs::File> {
    match options.open(file) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Some(folder) = file.parent() {
                std::fs::create_dir_all(folder)?;
            }
            options.open(file)
        }
        opened => opened,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{
        marked::{ChannelMarks, MarkedServer, ServerMarks},
        ready::{Channel, Server},
        service::{Account, Conversation},
    };

    const KEY: Key = [1; 32];

    #[test]
    fn keeps_the_account_messages_and_pictures_for_their_login() {
        let directory =
            std::env::temp_dir().join(format!("selixyyap-discord-cache-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        keep_in(directory.join("discord-account.json"));
        assert!(
            load("token", Some(KEY)).snapshot.servers.is_empty(),
            "nothing yet"
        );
        let snapshot = Snapshot {
            status: Status::Online,
            user_id: Some("1".into()),
            account: Some(Account {
                username: String::new(),
                name: "Alice".into(),
                avatar: "a.png".into(),
                decoration: None,
                nameplate: None,
                premium_type: 0,
                mfa_enabled: false,
                has_email: true,
                email: None,
                phone: None,
                nsfw_allowed: false,
                nsfw_commands_in_dms: false,
                client_theme: None,
                standard_theme: None,
            }),
            servers: vec![MarkedServer::marked(
                Server {
                    id: "10".into(),
                    name: "Server".into(),
                    text_channels: vec![Channel {
                        id: "11".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                ServerMarks {
                    muted: true,
                    ..Default::default()
                },
                |_| ChannelMarks {
                    unread: true,
                    mentions: 2,
                    ..Default::default()
                },
            )],
            conversations: vec![Arc::new(Conversation {
                id: "20".into(),
                call: true,
                ..Default::default()
            })],
            ..Default::default()
        };
        let mut names = Names::default();
        names.learn_member(
            "10",
            &json!({"user": {"id": "2", "global_name": "Bob"}, "nick": "Bobby", "roles": ["30"]}),
        );
        save(&file().unwrap(), &snapshot, &RwLock::new(names), &[]).unwrap();
        let shown = load("token", Some(KEY));
        assert_eq!(shown.snapshot.status, Status::Connecting);
        assert_eq!(shown.snapshot.account.unwrap().name, "Alice");
        assert_eq!(shown.snapshot.servers[0].name, "Server");
        assert_eq!(shown.snapshot.servers, snapshot.servers);
        assert!(
            !shown.snapshot.conversations[0].call,
            "calls are over by now"
        );
        assert_eq!(shown.names.name("10", "2"), Some("Bobby"));
        let written = std::fs::read(file().unwrap()).unwrap();
        assert!(!written.windows(5).any(|window| window == b"Alice"));
        assert!(load("token", Some([2; 32])).snapshot.servers.is_empty());
        assert!(load("token", None).snapshot.servers.is_empty());
        load("token", Some(KEY));

        let message = |id: u64| Message {
            id: id.to_string(),
            channel_id: "40".into(),
            content: format!("message {id}"),
            ..Default::default()
        };
        save_messages(
            "40",
            (1..=CHANNEL_MESSAGES as u64 + 5).map(message).collect(),
        );
        let kept = messages("40");
        assert_eq!(kept.len(), CHANNEL_MESSAGES);
        assert_eq!(kept[0].id, "6", "the oldest go");
        assert!(messages("../40").is_empty() && messages("41").is_empty());
        let earlier = messages_directory().unwrap().join("41.json");
        std::fs::write(&earlier, br#"{"login":"","messages":[]}"#).unwrap();
        unsealed(
            std::iter::empty(),
            [&messages_directory().unwrap(), &directory.join("none")],
        );
        assert!(!earlier.exists() && channel_file("40").unwrap().exists());

        let bob = |name: &str| Profile {
            user_id: "2".into(),
            name: name.into(),
            ..Default::default()
        };
        save_profile("10", "2", &bob("Bobby"));
        save_profile(crate::ready::PRIVATE, "2", &bob("Bob"));
        assert_eq!(profile("10", "2"), Some(bob("Bobby")));
        assert_eq!(profile(crate::ready::PRIVATE, "2"), Some(bob("Bob")));
        assert_eq!(profile("11", "2"), None);
        assert_eq!(profile("10", "../2"), None);

        assert_eq!(favorite_gifs(), None);
        let favorite = crate::gifs::Favorite {
            url: "https://klipy.com/gifs/cat-1".into(),
            src: "https://static.klipy.com/cat.webp".into(),
            width: 200,
            height: 100,
            order: 1,
            ..Default::default()
        };
        keep_favorite_gifs(std::slice::from_ref(&favorite));
        assert_eq!(favorite_gifs(), Some(vec![favorite]));
        let (gif, video) = (
            "https://media.tenor.com/a.gif",
            "https://media.tenor.com/b.mp4",
        );
        assert_eq!(kept_gif(gif), None);
        let (downloaded, mut file) = gif_download(gif).unwrap();
        std::io::Write::write_all(&mut file, b"gif").unwrap();
        drop(file);
        let kept = keep_gif(gif, KeptGif::File(&downloaded)).unwrap();
        assert!(!downloaded.exists());
        assert_eq!(kept_gif(gif), Some(kept.clone()));
        assert_eq!(std::fs::read(&kept).unwrap(), b"gif");
        keep_gif(video, KeptGif::Bytes(b"webm")).unwrap();
        assert_eq!(std::fs::read(kept_gif(video).unwrap()).unwrap(), b"webm");

        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        runtime.block_on(async {
            let avatar = "https://cdn.discordapp.com/avatars/1/abc.png?size=128";
            let preview =
                "https://media.discordapp.net/attachments/2/3/a.png?ex=1&is=2&hm=3&width=400";
            let resigned =
                "https://media.discordapp.net/attachments/2/3/a.png?ex=7&is=8&hm=9&width=400";
            let original = "https://cdn.discordapp.com/attachments/2/3/a.png";
            keep_picture(avatar, b"avatar".to_vec()).await;
            keep_picture(preview, b"preview".to_vec()).await;
            keep_picture(original, b"original".to_vec()).await;
            assert_eq!(picture(avatar).await.as_deref(), Some(&b"avatar"[..]));
            assert_eq!(picture(resigned).await.as_deref(), Some(&b"preview"[..]));
            assert_eq!(picture(original).await, None);
            let (Some(KeptPicture::Plain(avatar)), Some(kept)) =
                (kept_picture(avatar), kept_picture(preview))
            else {
                panic!("the avatar is plain");
            };
            assert_eq!(std::fs::read(avatar).unwrap(), b"avatar");
            assert!(matches!(kept, KeptPicture::Sealed(_)));
            assert!(
                !std::fs::read(kept.file())
                    .unwrap()
                    .windows(7)
                    .any(|window| window == b"preview")
            );
            assert_eq!(kept.length(), Some(7));
            let mut opened = kept.open().unwrap();
            opened.seek(std::io::SeekFrom::Start(3)).unwrap();
            let mut rest = String::new();
            opened.read_to_string(&mut rest).unwrap();
            assert_eq!(rest, "view");
        });

        relogin("refreshed");
        assert_eq!(
            load("refreshed", Some(KEY)).snapshot.servers[0].name,
            "Server"
        );
        assert_eq!(messages("40").len(), CHANNEL_MESSAGES);
        assert_eq!(profile("10", "2"), Some(bob("Bobby")));
        assert!(favorite_gifs().is_some());
        assert!(load("token", Some(KEY)).snapshot.servers.is_empty());

        assert!(load("another", Some(KEY)).snapshot.servers.is_empty());
        assert!(messages("40").is_empty());
        assert_eq!(profile("10", "2"), None);
        assert_eq!(favorite_gifs(), None);
        load("token", Some(KEY));
        keep_gif_home_answer(&KeptHome::default());
        keep_sticker_packs(vec![]);
        assert!(sticker_packs().is_some());
        std::fs::create_dir_all(gif_home().unwrap()).unwrap();
        forget();
        assert!(load("token", Some(KEY)).snapshot.servers.is_empty());
        assert!(messages("40").is_empty());
        assert_eq!(favorite_gifs(), None);
        assert!(!pictures().unwrap().exists() && !previews().unwrap().exists());
        assert!(!profiles_directory().unwrap().exists());
        assert_eq!(kept_gif(gif), None);
        assert!(!gif_home().unwrap().exists());
        assert_eq!(gif_home_answer(), None);
        assert!(
            sticker_packs().is_none(),
            "unlinking deletes the sticker packs"
        );
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn keeps_the_home_and_shows_it_for_a_day() {
        let file = std::env::temp_dir().join(format!(
            "selixyyap-discord-gif-home-{}.json",
            std::process::id()
        ));
        let home = KeptHome {
            fetched: 1_700_000_000_000,
            terms: vec![KeptTerm {
                name: "happy".into(),
                src: "https://static.klipy.com/happy.webp".into(),
            }],
            preview: Some(KeptHomeGif {
                url: "https://klipy.com/gifs/trend".into(),
                src: "https://static.klipy.com/trend.webp".into(),
                ..Default::default()
            }),
        };
        write_home(&file, &home);
        assert_eq!(read_home(&file), Some(home));
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        assert!(gif_home_is_fresh(now), "an answer from now is fresh");
        assert!(
            !gif_home_is_fresh(now.saturating_sub(GIF_HOME_FRESH)),
            "one from a day ago is not"
        );
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn keeps_only_the_thumbnails_of_the_favourites_it_is_given() {
        let one = "https://media.tenor.com/one.gif";
        let two = "https://media.tenor.com/two.gif";
        let directory =
            std::env::temp_dir().join(format!("selixyyap-discord-favourites-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let kept = |url: &str| directory.join(hash(url));
        std::fs::write(kept(one), [1, 2, 3]).unwrap();
        std::fs::write(kept(two), [4, 5, 6]).unwrap();
        let downloading = kept(one).with_extension("7.download");
        std::fs::write(&downloading, [7]).unwrap();
        std::fs::write(kept(one).with_extension("skip"), []).unwrap();
        std::fs::write(kept(two).with_extension("skip"), []).unwrap();
        retain_gifs_in(&directory, &[one.to_owned()]);
        assert!(kept(one).is_file(), "a favourite's thumbnail stays");
        assert!(!kept(two).exists(), "an unfavourited one goes");
        assert!(downloading.is_file(), "a download stays");
        assert!(
            kept(one).with_extension("skip").is_file(),
            "a favourite's note stays"
        );
        assert!(
            !kept(two).with_extension("skip").exists(),
            "an unfavourited one's goes"
        );
        std::fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn saves_again_after_its_folder_is_deleted() {
        let data =
            std::env::temp_dir().join(format!("selixyyap-discord-deleted-{}", std::process::id()));
        let file = data.join("discord-pictures").join("picture");
        write_bytes(&file, b"one").unwrap();
        std::fs::remove_dir_all(&data).unwrap();
        write_bytes(&file, b"two").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"two");
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn prunes_the_least_lately_used_files() {
        let directory =
            std::env::temp_dir().join(format!("selixyyap-discord-pictures-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let now = std::time::SystemTime::now();
        for (index, name) in ["a", "b", "c", "d", "e"].iter().enumerate() {
            let file = directory.join(name);
            std::fs::write(&file, [0; 100]).unwrap();
            std::fs::File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(now - Duration::from_secs(100 - index as u64 * 10))
                .unwrap();
        }
        let left = || {
            let mut left: Vec<_> = std::fs::read_dir(&directory)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            left.sort();
            left
        };
        prune(&directory, 480, usize::MAX);
        assert_eq!(left(), ["c", "d", "e"]);
        prune(&directory, u64::MAX, 2);
        assert_eq!(left(), ["e"]);
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn keeps_the_sticker_packs_and_tells_when_they_go_stale() {
        let file = std::env::temp_dir().join(format!(
            "selixyyap-discord-sticker-packs-{}.json",
            std::process::id()
        ));
        let packs = vec![crate::stickers::Collection {
            id: "1".into(),
            name: "Wumpus".into(),
            stickers: vec![crate::stickers::Sticker {
                id: "10".into(),
                name: "Wave".into(),
                format: 1,
                unavailable: false,
            }],
        }];
        write_packs(&file, packs.clone());
        let kept = read_packs(&file).expect("the packs read back");
        assert_eq!(kept.packs, packs);
        assert!(
            sticker_packs_are_fresh(kept.fetched),
            "packs from a moment ago are fresh"
        );
        assert!(
            !sticker_packs_are_fresh(kept.fetched.saturating_sub(STICKER_PACKS_FRESH + 1)),
            "one from over a day ago is stale"
        );
        std::fs::remove_file(&file).ok();
    }
}
