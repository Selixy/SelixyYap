// Les entrées du haut d'un serveur : événements, salons, membres, boosts.

use selixyyap_core::{
    application::Application,
    chat::{ChatServer, Permission},
    i18n::tr,
};

use crate::sidebar::model::{Line, TopKind};

pub(crate) struct Access {
    pub(crate) events: bool,
    pub(crate) members: bool,
}

const MODERATION: [Permission; 4] = [
    Permission::ManageServer,
    Permission::Kick,
    Permission::Ban,
    Permission::Moderate,
];

impl Access {
    pub(crate) fn of(app: &Application, server: &str) -> Self {
        Self {
            events: app.may_in_server(server, Permission::CreateEvents),
            members: MODERATION
                .into_iter()
                .any(|permission| app.may_in_server(server, permission)),
        }
    }
}

fn events(server: &ChatServer, access: &Access) -> Option<Line> {
    if server.events.is_empty() && !access.events {
        return None;
    }
    let label = match server.events.len() {
        0 => tr("sidebar.top.server_events").to_owned(),
        1 => tr("sidebar.top.1_event").to_owned(),
        count => tr("sidebar.top.events_2").replace("{}", &count.to_string()),
    };
    Some(Line::top(TopKind::Events, &label, None, false))
}

fn browse(server: &ChatServer, selected: bool) -> Option<Line> {
    let label = match server.onboarding {
        true => tr("sidebar.top.channels_and_roles"),
        false => tr("sidebar.rows.browse_channels"),
    };
    server
        .community
        .then(|| Line::top(TopKind::Browse, label, None, selected))
}

fn members(server: &ChatServer, access: &Access) -> Option<Line> {
    (server.community && access.members)
        .then(|| Line::top(TopKind::Members, tr("sidebar.top.members"), None, false))
}

pub(crate) fn server_top(server: &ChatServer, access: &Access, browsing: bool) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    if let Some(boosts) = server.boosts {
        lines.push(Line::Boost { boosts });
    }
    lines.extend(events(server, access));
    lines.extend(browse(server, browsing));
    lines.extend(members(server, access));
    if server.boosts.is_none() {
        let label = tr("sidebar.top.server_boosts");
        lines.push(Line::top(TopKind::Boosts, label, None, false));
    }
    if !lines.is_empty() {
        lines.push(Line::Divider);
    }
    lines
}
