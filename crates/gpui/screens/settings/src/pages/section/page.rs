use gpui::{AnyElement, Entity};
use selixyyap_gpui_profile::ProfileEditor;

use super::Section;
use crate::{
    common::Ui,
    pages::{
        appearance::appearance_sections,
        general::{account_sections, activity_sections, notifications_sections, profile_page},
        inputs::{accessibility_sections, keybinds_sections, language_sections, voice_sections},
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
        Section::DataPrivacy
        | Section::Nitro
        | Section::ServerBoost
        | Section::Subscriptions
        | Section::GiftInventory
        | Section::Billing
        | Section::ConnectedApps
        | Section::Developer => Vec::new(),
    }
}

pub(crate) fn has_page(section: Section) -> bool {
    matches!(
        section,
        Section::Profile
            | Section::Account
            | Section::Messaging
            | Section::Notifications
            | Section::VoiceVideo
            | Section::Appearance
            | Section::Accessibility
            | Section::System
            | Section::Language
            | Section::ActivityPrivacy
    )
}
