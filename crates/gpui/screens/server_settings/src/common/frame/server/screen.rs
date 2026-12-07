use gpui::{AnyElement, IntoElement};
use selixyyap_core::{
    application::{Action, ServerSettings, SettingsPage},
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;
use selixyyap_server_settings::section_label;

use super::nav::server_nav;
use crate::{
    common::{Sheet, Ui, Unsaved, note, problem},
    pages::{
        audit_page, bans_page, boost_page, checkout_dialog, emoji_page, engagement_page,
        expression_dialog, invites_page, learn_page, members_page, moderation_dialogs,
        ownership_dialog, perks_dialog, profile_page, roles_bare, roles_dialogs, roles_page,
        safety_page, security_dialog, sticker_page, template_dialog, template_page,
    },
};

fn server_page(ui: Ui<'_>, core: &ServerSettings, page: &SettingsPage) -> AnyElement {
    match page {
        SettingsPage::Profile(page) => profile_page(ui, core, page),
        SettingsPage::Engagement(page) => engagement_page(ui, core, page),
        SettingsPage::BoostPerks(page) => boost_page(ui, core, page),
        SettingsPage::Members(page) => members_page(ui, core, page),
        SettingsPage::Invites(page) => invites_page(ui, core, page),
        SettingsPage::Roles(page) => roles_page(ui, core, page),
        SettingsPage::Safety(page) => safety_page(ui, core, page),
        SettingsPage::AuditLog(page) => audit_page(ui, page),
        SettingsPage::Bans(page) => bans_page(ui, page),
        SettingsPage::Emoji(page) => emoji_page(ui, core, page),
        SettingsPage::Stickers(page) => sticker_page(ui, core, page),
        SettingsPage::Template(page) => template_page(ui, core, page),
    }
}

fn page_width(page: Option<&SettingsPage>) -> f32 {
    match page {
        Some(SettingsPage::Profile(_)) => metrics::LAYER_WIDE_WIDTH,
        Some(SettingsPage::Members(_)) => metrics::LAYER_TABLE_WIDTH,
        _ => metrics::LAYER_CONTENT_WIDTH,
    }
}

fn fills(page: &SettingsPage) -> bool {
    match page {
        SettingsPage::AuditLog(_)
        | SettingsPage::Bans(_)
        | SettingsPage::Members(_)
        | SettingsPage::Invites(_)
        | SettingsPage::Emoji(_) => true,
        _ => false,
    }
}

fn unsaved(ui: Ui<'_>, core: &ServerSettings) -> Option<AnyElement> {
    let busy = matches!(&core.page, Some(SettingsPage::Template(page)) if page.busy);
    ((core.changed() || core.saving) && !core.immediate() && !busy).then(|| {
        Unsaved {
            saving: core.saving,
            may_save: core.ready(),
            undo: || Action::UndoServerSettings,
            save: || Action::SaveServerSettings,
        }
        .view(ui)
    })
}

pub(crate) fn server_screen(ui: Ui<'_>, core: &ServerSettings) -> Vec<AnyElement> {
    let mut content = Vec::new();
    if core.loading() {
        content.push(note(ui, tr("common.loading")).into_any_element());
    }
    content.extend(core.page.as_ref().map(|page| server_page(ui, core, page)));
    for words in core.problem().into_iter().chain(core.error.clone()) {
        content.push(problem(ui, words).into_any_element());
    }
    let sheet = Sheet {
        page: section_label(core.section).into(),
        nav: server_nav(ui, core),
        content,
        width: page_width(core.page.as_ref()),
    };
    let close = ui.handle.act(|screen, _, cx| {
        screen.commit_rename(cx);
        screen.dispatch(Action::CloseServerSettings, cx);
    });
    let filled = core.page.as_ref().is_some_and(fills);
    let bare = matches!(&core.page, Some(SettingsPage::Roles(page)) if roles_bare(page));
    let bar = unsaved(ui, core);
    let frame = if bare {
        sheet.view_bare(ui, close, bar)
    } else if filled {
        sheet.view_filled(ui, close, bar)
    } else {
        sheet.view_with_bar(ui, close, bar)
    };
    let mut layers = vec![frame];
    layers.extend(expression_dialog(ui, core));
    layers.extend(ownership_dialog(ui, core));
    layers.extend(template_dialog(ui, core));
    layers.extend(perks_dialog(ui, core));
    layers.extend(learn_page(ui, core));
    layers.extend(checkout_dialog(ui, core));
    layers.extend(moderation_dialogs(ui, core));
    if let Some(SettingsPage::Invites(page)) = &core.page {
        layers.extend(security_dialog(ui, page));
    }
    if let Some(SettingsPage::Roles(page)) = &core.page {
        layers.extend(roles_dialogs(ui, page));
    }
    layers
}
