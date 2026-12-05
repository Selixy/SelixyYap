use selixyyap_core::application::{
    Action, BanInput, ChannelInput, ChannelSettingsScreen, EmojiInput, InviteInput, OwnershipInput,
    RoleInput, ServerSettings, SettingsPage, StickerInput,
};

#[derive(Clone, Debug)]
pub enum Cancel {
    Ownership(OwnershipInput),
    Role(RoleInput),
    Ban(BanInput),
    Invite(InviteInput),
    Emoji(EmojiInput),
    Sticker(StickerInput),
}

impl From<Cancel> for Action {
    fn from(cancel: Cancel) -> Self {
        match cancel {
            Cancel::Ownership(input) => Self::Ownership(input),
            Cancel::Role(input) => Self::Roles(input),
            Cancel::Ban(input) => Self::Bans(input),
            Cancel::Invite(input) => Self::Invites(input),
            Cancel::Emoji(input) => Self::Emoji(input),
            Cancel::Sticker(input) => Self::Stickers(input),
        }
    }
}

pub fn server_cancel(core: &ServerSettings) -> Option<Cancel> {
    if core.ownership.is_some() {
        return Some(Cancel::Ownership(OwnershipInput::Cancel));
    }
    match core.page.as_ref()? {
        SettingsPage::Roles(page) if page.confirm.is_some() => {
            Some(Cancel::Role(RoleInput::Cancel))
        }
        SettingsPage::Roles(page) if page.adding.is_some() => {
            Some(Cancel::Role(RoleInput::CloseAdding))
        }
        SettingsPage::Bans(page) if page.open.is_some() => Some(Cancel::Ban(BanInput::Close)),
        SettingsPage::Invites(page) if page.security.is_some() => {
            Some(Cancel::Invite(InviteInput::CloseSecurity))
        }
        SettingsPage::Emoji(page) if page.upload.is_some() => {
            Some(Cancel::Emoji(EmojiInput::Cancel))
        }
        SettingsPage::Stickers(page) if page.draft.is_some() => {
            Some(Cancel::Sticker(StickerInput::Cancel))
        }
        _ => None,
    }
}

pub fn channel_cancel(core: &ChannelSettingsScreen) -> ChannelInput {
    if core.permissions.adding.is_some() {
        ChannelInput::Adding(false)
    } else if core.permissions.confirm.is_some() {
        ChannelInput::Cancel
    } else {
        ChannelInput::Close
    }
}
