use super::*;
use selixyyap_model::chat::{
    EmojiAction, GuildSettings, PickedPicture, ServerEmoji, ServerSticker, StickerAction,
    StickerForm,
};

pub const EMOJI_SLOTS: usize = 50;
const MORE_EMOJI_SLOTS: usize = 200;
const LEVEL_EMOJI_SLOTS: [usize; 4] = [50, 100, 150, 250];
pub const EMOJI_NAME_LIMIT: usize = 32;

pub const STICKER_SLOTS: [usize; 4] = [5, 15, 30, 60];
const MORE_STICKER_SLOTS: usize = 120;
pub const LEVEL_BOOSTS: [u32; 4] = [0, 2, 7, 14];
pub const STICKER_NAME_LIMIT: usize = 30;
pub const STICKER_DESCRIPTION_LIMIT: usize = 100;
const STICKER_TAGS_LIMIT: usize = 200;

const NO_SLOTS: &str = "This server does not have any open emoji slots!";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmojiInput {
    Rename {
        id: String,
        name: String,
    },
    Delete(String),
    Name(String),
    Finish,
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StickerInput {
    Upload,
    Edit(String),
    Name(String),
    Tags(String),
    Description(String),
    Save,
    Cancel,
    Delete(String),
}

#[derive(Clone, Debug, Default)]
pub struct EmojiUpload {
    pub picture: Option<PickedPicture>,
    pub name: String,
    pub saving: bool,
    pub error: Option<String>,
}

impl EmojiUpload {
    pub fn animated(&self) -> bool {
        self.picture
            .as_ref()
            .is_some_and(|picture| picture.mime == "image/gif")
    }
}

#[derive(Clone, Debug)]
pub struct EmojiPage {
    pub emojis: Vec<ServerEmoji>,
    pub settings: GuildSettings,
    pub upload: Option<EmojiUpload>,
    pub(super) dropped: std::collections::VecDeque<std::path::PathBuf>,
    pub(super) dropping: bool,
    pending: usize,
    #[cfg(feature = "discord")]
    pub(super) seen: Option<Arc<Vec<selixyyap_discord::ready::Emoji>>>,
}

impl EmojiPage {
    pub fn new(emojis: Vec<ServerEmoji>, settings: GuildSettings) -> Self {
        Self {
            emojis,
            settings,
            upload: None,
            dropped: Default::default(),
            dropping: false,
            pending: 0,
            #[cfg(feature = "discord")]
            seen: None,
        }
    }

    pub fn slots(&self) -> usize {
        let base = if self.settings.has("MORE_EMOJI") {
            MORE_EMOJI_SLOTS
        } else {
            EMOJI_SLOTS
        };
        let boosted = match self.settings.extra_emoji_slots {
            Some(extra) => EMOJI_SLOTS + usize::from(extra),
            None => LEVEL_EMOJI_SLOTS[usize::from(self.settings.premium_tier.min(3))],
        };
        base.max(boosted)
    }

    pub fn count(&self, animated: bool) -> usize {
        self.emojis
            .iter()
            .filter(|emoji| emoji.animated == animated)
            .count()
    }

    pub fn free(&self, animated: bool) -> usize {
        self.slots().saturating_sub(self.count(animated))
    }

    fn answered(&mut self, emojis: Option<Vec<ServerEmoji>>) {
        self.pending = self.pending.saturating_sub(1);
        if let Some(emojis) = emojis.filter(|_| self.pending == 0) {
            self.emojis = emojis;
        }
    }
}

pub fn emoji_name(name: &str) -> String {
    let mut name: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(EMOJI_NAME_LIMIT)
        .collect();
    while name.len() < 2 {
        name.push('_');
    }
    name
}

#[derive(Clone, Debug, Default)]
pub struct StickerDraft {
    pub editing: Option<String>,
    pub form: StickerForm,
    pub file: Option<PickedPicture>,
    pub file_name: String,
    pub saving: bool,
    pub error: Option<String>,
}

impl StickerDraft {
    pub fn ready(&self) -> bool {
        let form = &self.form;
        let name = form.name.trim().chars().count();
        let description = form.description.trim().chars().count();
        !self.saving
            && (2..=STICKER_NAME_LIMIT).contains(&name)
            && !form.tags.trim().is_empty()
            && (description == 0 || (2..=STICKER_DESCRIPTION_LIMIT).contains(&description))
            && (self.editing.is_some() || self.file.is_some())
    }
}

#[derive(Clone, Debug)]
pub struct StickersPage {
    pub stickers: Vec<ServerSticker>,
    pub settings: GuildSettings,
    pub draft: Option<StickerDraft>,
    pending: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StickerCard<'a> {
    pub level: usize,
    pub stickers: &'a [ServerSticker],
    pub slots: usize,
    pub unlocked: bool,
    pub next: bool,
}

impl StickersPage {
    pub fn new(stickers: Vec<ServerSticker>, settings: GuildSettings) -> Self {
        Self {
            stickers,
            settings,
            draft: None,
            pending: 0,
        }
    }

    pub fn level(&self) -> usize {
        if self.settings.has("MORE_STICKERS") {
            3
        } else {
            usize::from(self.settings.premium_tier.min(3))
        }
    }

    fn up_to(&self, level: usize) -> usize {
        if level == 3 && self.settings.has("MORE_STICKERS") {
            MORE_STICKER_SLOTS
        } else {
            STICKER_SLOTS[level]
        }
    }

    pub fn slots(&self) -> usize {
        self.up_to(self.level())
    }

    pub fn full(&self) -> bool {
        self.stickers.len() >= self.slots()
    }

    pub fn cards(&self) -> Vec<StickerCard<'_>> {
        let level = self.level();
        let count = self.stickers.len();
        (0..4)
            .map(|card| {
                let start = if card == 0 { 0 } else { self.up_to(card - 1) };
                let end = self.up_to(card);
                let unlocked = card <= level;
                StickerCard {
                    level: card,
                    stickers: &self.stickers[start.min(count)..end.min(count)],
                    slots: end - start,
                    unlocked,
                    next: unlocked && (start..end).contains(&count),
                }
            })
            .collect()
    }

    fn write(&mut self, field: fn(&mut StickerForm) -> &mut String, text: String, limit: usize) {
        if let Some(draft) = self.draft.as_mut().filter(|draft| !draft.saving) {
            *field(&mut draft.form) = text.chars().take(limit).collect();
        }
    }

    fn answered(&mut self, stickers: Option<Vec<ServerSticker>>) {
        self.pending = self.pending.saturating_sub(1);
        if let Some(stickers) = stickers.filter(|_| self.pending == 0) {
            self.follow(stickers);
        }
    }

    pub(super) fn follow(&mut self, mut stickers: Vec<ServerSticker>) {
        for sticker in stickers
            .iter_mut()
            .filter(|sticker| sticker.user_id.is_none())
        {
            if let Some(known) = self.stickers.iter().find(|known| known.id == sticker.id) {
                sticker.user_id = known.user_id.clone();
                sticker.user = known.user.clone();
            }
        }
        self.stickers = stickers;
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ExpressionRules<'a> {
    pub manage: bool,
    pub create: bool,
    pub me: Option<&'a str>,
}

impl ExpressionRules<'_> {
    pub fn may_change(&self, uploader: Option<&str>) -> bool {
        self.manage || (self.create && uploader.is_some() && uploader == self.me)
    }
}

impl Application {
    pub fn expression_rules(&self, server: &str) -> ExpressionRules<'_> {
        ExpressionRules {
            manage: self.may(server, Permission::ManageExpressions),
            create: self.may(server, Permission::CreateExpressions),
            me: self.state.discord_user.as_deref(),
        }
    }

    pub(crate) fn emoji_input(&mut self, input: EmojiInput) -> Vec<Effect> {
        let Some(server) = self.settings_server() else {
            return vec![];
        };
        let owners = |page: &EmojiPage, id: &str| {
            page.emojis
                .iter()
                .find(|emoji| emoji.id == id)
                .map(|emoji| emoji.user.as_ref().map(|user| user.id.clone()))
        };
        let rules = self.expression_rules(&server);
        let (manage, create, me) = (rules.manage, rules.create, rules.me.map(str::to_owned));
        let may = |owner: Option<Option<String>>| {
            let rules = ExpressionRules {
                manage,
                create,
                me: me.as_deref(),
            };
            owner.is_some_and(|owner| rules.may_change(owner.as_deref()))
        };
        let Some(page) = self.emoji_page() else {
            return vec![];
        };
        let action = match input {
            EmojiInput::Rename { id, name } => {
                let name = emoji_name(name.trim());
                let Some(emoji) = page
                    .emojis
                    .iter_mut()
                    .find(|emoji| emoji.id == id && emoji.name != name)
                else {
                    return vec![];
                };
                if !may(Some(emoji.user.as_ref().map(|user| user.id.clone()))) {
                    return vec![];
                }
                emoji.name.clone_from(&name);
                EmojiAction::Rename { id, name }
            }
            EmojiInput::Delete(id) => {
                if !may(owners(page, &id)) {
                    return vec![];
                }
                page.emojis.retain(|emoji| emoji.id != id);
                EmojiAction::Delete(id)
            }
            EmojiInput::Name(name) => {
                if let Some(upload) = page.upload.as_mut().filter(|upload| !upload.saving) {
                    upload.name = name.replace(char::is_whitespace, "_");
                }
                return vec![];
            }
            EmojiInput::Cancel => {
                if page.upload.as_ref().is_some_and(|upload| !upload.saving) {
                    page.upload = None;
                }
                return vec![];
            }
            EmojiInput::Finish => {
                let free = page
                    .upload
                    .as_ref()
                    .map(|upload| page.free(upload.animated()));
                let Some(upload) = page
                    .upload
                    .as_mut()
                    .filter(|upload| !upload.saving && upload.name.chars().count() >= 2)
                else {
                    return vec![];
                };
                let Some(picture) = upload.picture.clone() else {
                    return vec![];
                };
                if free == Some(0) {
                    upload.error = Some(NO_SLOTS.to_owned());
                    return vec![];
                }
                upload.name = emoji_name(&upload.name);
                upload.saving = true;
                upload.error = None;
                EmojiAction::Upload {
                    name: upload.name.clone(),
                    picture,
                }
            }
        };
        page.pending += 1;
        vec![Effect::Backend(Command::Discord(DiscordCommand::Emoji {
            server,
            action,
        }))]
    }

    pub(crate) fn emojis_changed(
        &mut self,
        server: String,
        upload: bool,
        result: Result<(), String>,
        emojis: Option<Vec<ServerEmoji>>,
    ) {
        if self.settings_server().as_deref() != Some(&server) {
            return;
        }
        #[cfg(feature = "discord")]
        let seen = self
            .discord_place(&server)
            .map(|(known, _, _)| known.emojis.clone());
        let mut error = None;
        let Some(page) = self.emoji_page() else {
            return;
        };
        #[cfg(feature = "discord")]
        if emojis.is_some() {
            page.seen = seen;
        }
        page.answered(emojis);
        match (upload, result) {
            (true, Ok(())) => page.upload = None,
            (true, Err(why)) => {
                if let Some(upload) = &mut page.upload {
                    upload.saving = false;
                    upload.error = Some(why);
                }
            }
            (false, result) => error = result.err(),
        }
        if let Some(settings) = &mut self.state.server_settings {
            settings.error = error;
        }
    }

    pub(crate) fn sticker_input(&mut self, input: StickerInput) -> Vec<Effect> {
        let Some(server) = self.settings_server() else {
            return vec![];
        };
        let rules = self.expression_rules(&server);
        let (manage, create, me) = (rules.manage, rules.create, rules.me.map(str::to_owned));
        let rules = ExpressionRules {
            manage,
            create,
            me: me.as_deref(),
        };
        let Some(page) = self.stickers_page() else {
            return vec![];
        };
        let owner = |page: &StickersPage, id: &str| {
            page.stickers
                .iter()
                .find(|sticker| sticker.id == id)
                .map(|sticker| sticker.user_id.clone())
        };
        let saving = page.draft.as_ref().is_some_and(|draft| draft.saving);
        let action = match input {
            StickerInput::Upload => {
                if (manage || create) && !page.full() && !saving {
                    page.draft = Some(StickerDraft::default());
                }
                return vec![];
            }
            StickerInput::Edit(id) => {
                let may = owner(page, &id).is_some_and(|owner| rules.may_change(owner.as_deref()));
                let sticker = page.stickers.iter().find(|sticker| sticker.id == id);
                if let Some(sticker) = sticker.filter(|_| may && !saving) {
                    page.draft = Some(StickerDraft {
                        editing: Some(id),
                        form: sticker.form.clone(),
                        ..StickerDraft::default()
                    });
                }
                return vec![];
            }
            StickerInput::Name(text) => {
                page.write(|form| &mut form.name, text, STICKER_NAME_LIMIT);
                return vec![];
            }
            StickerInput::Tags(text) => {
                page.write(|form| &mut form.tags, text, STICKER_TAGS_LIMIT);
                return vec![];
            }
            StickerInput::Description(text) => {
                page.write(
                    |form| &mut form.description,
                    text,
                    STICKER_DESCRIPTION_LIMIT,
                );
                return vec![];
            }
            StickerInput::Cancel => {
                if !saving {
                    page.draft = None;
                }
                return vec![];
            }
            StickerInput::Save => {
                let Some(draft) = page.draft.as_mut().filter(|draft| draft.ready()) else {
                    return vec![];
                };
                draft.saving = true;
                draft.error = None;
                let form = StickerForm {
                    name: draft.form.name.trim().to_owned(),
                    tags: draft.form.tags.trim().to_owned(),
                    description: draft.form.description.trim().to_owned(),
                };
                match (&draft.editing, &draft.file) {
                    (Some(id), _) => StickerAction::Edit {
                        id: id.clone(),
                        form,
                    },
                    (None, Some(file)) => StickerAction::Upload {
                        form,
                        file: file.clone(),
                    },
                    (None, None) => return vec![],
                }
            }
            StickerInput::Delete(id) => {
                if !owner(page, &id).is_some_and(|owner| rules.may_change(owner.as_deref())) {
                    return vec![];
                }
                page.stickers.retain(|sticker| sticker.id != id);
                StickerAction::Delete(id)
            }
        };
        page.pending += 1;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::Stickers {
                server,
                action: Box::new(action),
            },
        ))]
    }

    pub(crate) fn stickers_changed(
        &mut self,
        server: String,
        form: bool,
        result: Result<(), String>,
        stickers: Option<Vec<ServerSticker>>,
    ) {
        if self.settings_server().as_deref() != Some(&server) {
            return;
        }
        let mut error = None;
        let Some(page) = self.stickers_page() else {
            return;
        };
        page.answered(stickers);
        match (form, result) {
            (true, Ok(())) => page.draft = None,
            (true, Err(why)) => {
                if let Some(draft) = &mut page.draft {
                    draft.saving = false;
                    draft.error = Some(why);
                }
            }
            (false, result) => error = result.err(),
        }
        if let Some(settings) = &mut self.state.server_settings {
            settings.error = error;
        }
    }

    pub(crate) fn server_stickers(
        &mut self,
        server: String,
        stickers: Vec<ServerSticker>,
    ) {
        self.follow_picker_stickers(&server, &stickers);
        if self.settings_server().as_deref() != Some(&server) {
            return;
        }
        if let Some(page) = self.stickers_page().filter(|page| page.pending == 0) {
            page.follow(stickers);
        }
    }

    #[cfg(feature = "discord")]
    pub(super) fn follow_emojis(&mut self) -> Vec<Effect> {
        let Some(server) = self.settings_server() else {
            return vec![];
        };
        let Some(now) = self
            .discord_place(&server)
            .map(|(known, _, _)| known.emojis.clone())
        else {
            return vec![];
        };
        let Some(page) = self.emoji_page() else {
            return vec![];
        };
        let changed = page
            .seen
            .as_ref()
            .is_some_and(|seen| !Arc::ptr_eq(seen, &now));
        if page.seen.is_none() || page.pending > 0 {
            page.seen = Some(now);
            return vec![];
        }
        if !changed {
            return vec![];
        }
        page.seen = Some(now);
        page.pending += 1;
        vec![Effect::Backend(Command::Discord(DiscordCommand::Emoji {
            server,
            action: EmojiAction::Reload,
        }))]
    }

    fn settings_server(&self) -> Option<String> {
        self.state
            .server_settings
            .as_ref()
            .map(|settings| settings.server.clone())
    }

    fn emoji_page(&mut self) -> Option<&mut EmojiPage> {
        match self.state.server_settings.as_mut()?.page.as_mut()? {
            Page::Emoji(page) => Some(page),
            _ => None,
        }
    }

    fn stickers_page(&mut self) -> Option<&mut StickersPage> {
        match self.state.server_settings.as_mut()?.page.as_mut()? {
            Page::Stickers(page) => Some(page),
            _ => None,
        }
    }
}
