use selixyyap_i18n::i18n::later;

pub(super) const SENTENCES: [(u16, &str); 70] = [
    (1, later("server_settings.audit_log.made_changes_to")),
    (11, later("server_settings.audit_log.made_changes_to")),
    (12, later("server_settings.audit_log.removed")),
    (13, later("server_settings.audit_log.created_channel_overrides")),
    (14, later("server_settings.audit_log.updated_channel_overrides")),
    (15, later("server_settings.audit_log.removed_channel_overrides")),
    (20, later("server_settings.audit_log.kicked")),
    (22, later("server_settings.audit_log.banned")),
    (23, later("server_settings.audit_log.removed_ban")),
    (24, later("server_settings.audit_log.updated_member")),
    (25, later("server_settings.audit_log.updated_roles")),
    (28, later("server_settings.audit_log.added_to_server")),
    (30, later("server_settings.audit_log.created_role")),
    (31, later("server_settings.audit_log.updated_role")),
    (32, later("server_settings.audit_log.deleted_role")),
    (40, later("server_settings.audit_log.created_invite")),
    (41, later("server_settings.audit_log.updated_invite")),
    (42, later("server_settings.audit_log.deleted_invite")),
    (50, later("server_settings.audit_log.created_webhook")),
    (51, later("server_settings.audit_log.updated_webhook")),
    (52, later("server_settings.audit_log.deleted_webhook")),
    (60, later("server_settings.audit_log.created_emoji")),
    (61, later("server_settings.audit_log.updated_emoji")),
    (62, later("server_settings.audit_log.deleted_emoji")),
    (74, later("server_settings.audit_log.pinned_message")),
    (75, later("server_settings.audit_log.unpinned_message")),
    (80, later("server_settings.audit_log.added_integration")),
    (81, later("server_settings.audit_log.updated_integration")),
    (82, later("server_settings.audit_log.deleted_integration")),
    (83, later("server_settings.audit_log.started_stage")),
    (84, later("server_settings.audit_log.updated_stage")),
    (85, later("server_settings.audit_log.ended_stage")),
    (90, later("server_settings.audit_log.created_sticker")),
    (91, later("server_settings.audit_log.updated_sticker")),
    (92, later("server_settings.audit_log.deleted_sticker")),
    (100, later("server_settings.audit_log.scheduled_event")),
    (101, later("server_settings.audit_log.updated_event")),
    (102, later("server_settings.audit_log.canceled_event")),
    (111, later("server_settings.audit_log.changed_thread")),
    (112, later("server_settings.audit_log.deleted_thread")),
    (121, later("server_settings.audit_log.updated_permissions")),
    (130, later("server_settings.audit_log.uploaded_sound")),
    (131, later("server_settings.audit_log.updated_sound")),
    (132, later("server_settings.audit_log.deleted_sound")),
    (140, later("server_settings.audit_log.created_automod_rule")),
    (141, later("server_settings.audit_log.updated_automod_rule")),
    (142, later("server_settings.audit_log.deleted_automod_rule")),
    (143, later("server_settings.audit_log.automod_blocked")),
    (144, later("server_settings.audit_log.automod_flagged")),
    (145, later("server_settings.audit_log.automod_timed_out")),
    (146, later("server_settings.audit_log.automod_quarantined_profile")),
    (150, later("server_settings.audit_log.applied_monetization")),
    (151, later("server_settings.audit_log.accepted_monetization")),
    (163, later("server_settings.audit_log.created_question")),
    (164, later("server_settings.audit_log.updated_question")),
    (165, later("server_settings.audit_log.deleted_question")),
    (166, later("server_settings.audit_log.started_onboarding")),
    (167, later("server_settings.audit_log.updated_onboarding")),
    (172, later("server_settings.audit_log.removed_from_home")),
    (190, later("server_settings.audit_log.created_server_guide")),
    (191, later("server_settings.audit_log.updated_server_guide")),
    (192, later("server_settings.audit_log.set_voice_status")),
    (193, later("server_settings.audit_log.removed_voice_status")),
    (200, later("server_settings.audit_log.updated_recurrence")),
    (201, later("server_settings.audit_log.updated_recurrence")),
    (202, later("server_settings.audit_log.reset_recurrence")),
    (210, later("server_settings.audit_log.updated_application_settings")),
    (211, later("server_settings.audit_log.updated_profile_settings")),
    (212, later("server_settings.audit_log.updated_pin_permission")),
    (213, later("server_settings.audit_log.updated_slowmode_permission")),
];

pub(super) const MADE_CHANGES: &str = later("server_settings.audit_log.made_changes");
pub(super) const STAGE_ENDED_INACTIVE: &str =
    later("server_settings.audit_log.stage_ended_inactive");
pub(super) const AUTOMOD_FLAGGED_PROFILE: &str =
    later("server_settings.audit_log.automod_flagged_profile");
pub(super) const MOVED_CHANNELS: &str = later("server_settings.audit_log.moved_channels");
pub(super) const MOVED_ROLES: &str = later("server_settings.audit_log.moved_roles");
pub(super) const PRUNED: &str = later("server_settings.audit_log.pruned");
pub(super) const DELETED_MESSAGES_BY: &str = later("server_settings.audit_log.deleted_messages_by");
pub(super) const DELETED_MESSAGES_IN: &str = later("server_settings.audit_log.deleted_messages_in");
pub(super) const MOVED_USERS: &str = later("server_settings.audit_log.moved_users");
pub(super) const MOVED_SOME: &str = later("server_settings.audit_log.moved_some");
pub(super) const DISCONNECTED_USERS: &str = later("server_settings.audit_log.disconnected_users");
pub(super) const DISCONNECTED_SOME: &str = later("server_settings.audit_log.disconnected_some");

pub(super) const CHANNELS: (&str, &str) = (
    later("server_settings.audit_log.count_channels_one"),
    later("server_settings.audit_log.count_channels_other"),
);
pub(super) const MEMBERS: (&str, &str) = (
    later("server_settings.audit_log.count_members_one"),
    later("server_settings.audit_log.count_members_other"),
);
pub(super) const ROLES: (&str, &str) = (
    later("server_settings.audit_log.count_roles_one"),
    later("server_settings.audit_log.count_roles_other"),
);
pub(super) const MESSAGES: (&str, &str) = (
    later("server_settings.audit_log.count_messages_one"),
    later("server_settings.audit_log.count_messages_other"),
);
pub(super) const USERS: (&str, &str) = (
    later("server_settings.audit_log.count_users_one"),
    later("server_settings.audit_log.count_users_other"),
);
pub(super) const SOME_USERS: (&str, &str) = (
    later("server_settings.audit_log.count_some_users_one"),
    later("server_settings.audit_log.count_some_users_other"),
);
pub(super) const ACTIONS: (&str, &str) = (
    later("server_settings.audit_log.count_actions_one"),
    later("server_settings.audit_log.count_actions_other"),
);

pub(super) const USERS_OVER: &str = later("server_settings.audit_log.count_users_over");
