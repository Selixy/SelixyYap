use std::sync::Arc;

use selixyyap_core::{
    application::{AppState, ProfileEditor, ProfileText, ProfileView},
    chat::{self, ProfilePicture},
    clock::render_timestamps,
};
use selixyyap_nav::account_presence;

pub fn preview(state: &AppState, editor: &ProfileEditor) -> ProfileView {
    let fallback = editor.profile.as_ref().map(|profile| &profile.fallback);
    let text = |text: Option<&String>| text.cloned().unwrap_or_default();
    let written = |written: &str, fallback: Option<&String>| {
        let written = written.trim();
        if written.is_empty() {
            text(fallback)
        } else {
            written.to_owned()
        }
    };
    let picture = |kind: ProfilePicture, own: Option<&String>| match editor.picture(kind) {
        (_, Some(_)) => Some(picked_url(kind, editor.picture_edits)),
        (Some(kept), None) => Some(kept.to_owned()),
        (None, None) => own.cloned(),
    };
    let kept_accent = editor.profile.as_ref().and_then(|profile| profile.accent);
    let accent = if editor.may_write(ProfileText::Colour) {
        editor.accent().unwrap_or(kept_accent)
    } else {
        kept_accent
    };
    let tag = match &editor.chosen_tag {
        None => fallback.and_then(|own| own.tag.clone()),
        Some(None) => None,
        Some(Some(chosen)) => state
            .servers
            .iter()
            .find(|server| server_id(&server.id) == chosen)
            .and_then(|server| server.tag.clone()),
    };
    let profile = chat::Profile {
        id: fallback
            .map(|own| own.id.clone())
            .or_else(|| state.discord_user.clone())
            .unwrap_or_default(),
        name: written(&editor.name, fallback.map(|own| &own.name)),
        handle: text(fallback.map(|own| &own.handle)),
        avatar: picture(
            ProfilePicture::Avatar,
            fallback.and_then(|own| own.avatar.as_ref()),
        ),
        banner: picture(
            ProfilePicture::Banner,
            fallback.and_then(|own| own.banner.as_ref()),
        ),
        accent: accent.or_else(|| fallback.and_then(|own| own.accent)),
        pronouns: written(&editor.pronouns, fallback.map(|own| &own.pronouns)),
        bio: render_timestamps(&written(&editor.bio, fallback.map(|own| &own.bio))),
        created: fallback.and_then(|own| own.created.clone()),
        joined: fallback.and_then(|own| own.joined.clone()),
        server_name: text(fallback.map(|own| &own.server_name)),
        server_icon: fallback.and_then(|own| own.server_icon.clone()),
        theme: editor.theme().ok().flatten(),
        style: editor.name_style().map(Arc::new),
        widgets: fallback.map(|own| own.widgets.clone()).unwrap_or_default(),
        board_asked: fallback.is_some_and(|own| own.board_asked),
        board_named: fallback.is_some_and(|own| own.board_named),
        wishlist_place: fallback.and_then(|own| own.wishlist_place.clone()),
        wishlist: editor.wishlist.clone(),
        tag,
        decoration: fallback.and_then(|own| own.decoration.clone()),
        effect: fallback.and_then(|own| own.effect.clone()),
        badges: fallback.map(|own| own.badges.clone()).unwrap_or_default(),
        connections: fallback
            .map(|own| own.connections.clone())
            .unwrap_or_default(),
        presence: account_presence(state).filter(|_| editor.main()),
        activity: fallback.and_then(|own| own.activity.clone()),
        activities: fallback
            .map(|own| own.activities.clone())
            .unwrap_or_default(),
        ..Default::default()
    };
    ProfileView {
        profile,
        ..Default::default()
    }
}

pub fn picked_url(kind: ProfilePicture, edits: u32) -> String {
    let kind = match kind {
        ProfilePicture::Avatar => "avatar",
        ProfilePicture::Banner => "banner",
    };
    format!("picked:{kind}:{edits}")
}

pub fn server_id(id: &str) -> &str {
    id.rsplit(':').next().unwrap_or(id)
}
