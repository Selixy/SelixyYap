use gpui::{AnyElement, Entity};
use selixyyap_gpui_profile::ProfileEditor;

use super::Section;
use crate::{
    common::{PINNED_JUMP, Ui},
    pages::{
        appearance::appearance_sections,
        general::{
            account_sections, activity_sections, developer_sections, notifications_sections,
            plugins_sections, profile_page,
        },
        inputs::{
            accessibility_preview, accessibility_sections, keybinds_sections, language_sections,
            voice_sections,
        },
        messaging::messaging_sections,
    },
};

pub(crate) fn page_sections(
    ui: Ui<'_>,
    section: Section,
    profile: &Entity<ProfileEditor>,
) -> Vec<AnyElement> {
    match section {
        Section::Profile => profile_page(ui, profile),
        Section::Account => account_sections(ui),
        Section::Messaging => messaging_sections(ui),
        Section::Notifications => notifications_sections(ui),
        Section::VoiceVideo => voice_sections(ui),
        Section::Appearance => appearance_sections(ui),
        Section::Accessibility => accessibility_sections(ui),
        Section::System => keybinds_sections(ui),
        Section::Language => language_sections(ui),
        Section::ActivityPrivacy => activity_sections(ui),
        Section::Developer => developer_sections(ui),
        Section::Plugins => plugins_sections(ui),
        Section::DataPrivacy
        | Section::Nitro
        | Section::ServerBoost
        | Section::Subscriptions
        | Section::GiftInventory
        | Section::Billing
        | Section::ConnectedApps => Vec::new(),
    }
}

pub(crate) fn page_pinned(ui: Ui<'_>, section: Section) -> Option<AnyElement> {
    (section == Section::Accessibility).then(|| accessibility_preview(ui))
}

pub(crate) fn pinned_lift(section: Section) -> f32 {
    if section == Section::Accessibility {
        PINNED_JUMP
    } else {
        0.
    }
}
