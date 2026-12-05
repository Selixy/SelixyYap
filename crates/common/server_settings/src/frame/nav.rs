use selixyyap_core::{application::Application, chat::SettingsSection};

use super::label::group;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavRow {
    Heading(String),
    Section(SettingsSection),
    Line,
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
        let heading = group(section);
        if heading != shown {
            shown = heading;
            rows.push(NavRow::Heading(heading.into()));
        }
        rows.push(NavRow::Section(section));
    }
    if app.may_give_up(server) && keep(&NavRow::DeleteServer) {
        rows.push(NavRow::Line);
        rows.push(NavRow::DeleteServer);
    }
    tidy(rows)
}
