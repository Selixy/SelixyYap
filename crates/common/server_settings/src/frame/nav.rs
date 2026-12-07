use selixyyap_core::{application::Application, chat::SettingsSection, i18n::tr};

use super::label::group;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavRow {
    Heading(String),
    Section(SettingsSection),
    Line,
    AppDirectory,
    DeleteServer,
}

fn parts(row: &NavRow) -> bool {
    matches!(row, NavRow::Heading(_) | NavRow::Line)
}

fn tidy(rows: Vec<NavRow>) -> Vec<NavRow> {
    let mut kept: Vec<NavRow> = Vec::with_capacity(rows.len());
    for row in rows {
        if parts(&row) && matches!(kept.last(), Some(NavRow::Heading(_))) {
            kept.pop();
        }
        kept.push(row);
    }
    if kept.last().is_some_and(parts) {
        kept.pop();
    }
    kept
}

pub fn nav_rows(app: &Application, server: &str) -> Vec<NavRow> {
    nav_rows_where(app, server, |_| true)
}

pub fn nav_rows_where(
    app: &Application,
    server: &str,
    keep: impl Fn(&NavRow) -> bool,
) -> Vec<NavRow> {
    let name = app
        .state
        .servers
        .iter()
        .find(|known| known.id == server)
        .map(|known| known.name.clone())
        .unwrap_or_default();
    let mut rows = vec![NavRow::Heading(name)];
    let mut shown = "";
    for section in app.settings_sections(server) {
        if !keep(&NavRow::Section(section)) {
            continue;
        }
        if section == SettingsSection::Safety && keep(&NavRow::AppDirectory) {
            rows.push(NavRow::Heading(
                tr("server_settings.nav.applications").into(),
            ));
            rows.push(NavRow::AppDirectory);
        }
        if section == SettingsSection::Template {
            rows.push(NavRow::Line);
        }
        let heading = group(section);
        if heading != shown && !heading.is_empty() {
            shown = heading;
            rows.push(NavRow::Heading(heading.into()));
        }
        rows.push(NavRow::Section(section));
    }
    if app.may_give_up(server) && keep(&NavRow::DeleteServer) {
        if rows.last() != Some(&NavRow::Section(SettingsSection::Template)) {
            rows.push(NavRow::Line);
        }
        rows.push(NavRow::DeleteServer);
    }
    tidy(rows)
}
