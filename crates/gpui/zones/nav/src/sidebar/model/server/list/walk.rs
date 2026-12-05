use std::collections::BTreeSet;

use selixyyap_core::{application::AppState, i18n::tr};
use selixyyap_nav::{Step, join_threads, order_server, server_walk, shown_folded};

use super::top::{Access, server_top};
use crate::sidebar::model::{
    Line,
    server::row::{channel, people},
};

pub(crate) fn server_lines(
    state: &AppState,
    server: &str,
    access: &Access,
    folded: Option<&BTreeSet<String>>,
) -> Vec<Line> {
    let empty = || Line::Empty(tr("sidebar.rows.no_channels_in_this_server_that_you_can"));
    let Some(server) = state.servers.iter().find(|known| known.id == server) else {
        return vec![empty()];
    };
    let mut listed: Vec<_> = state.rooms_in_scope(false).collect();
    let pinned = order_server(&mut listed, server);
    let (mut lines, mut under_fold) = (Vec::new(), false);
    lines.extend(server_top(server, access, state.browse.is_some()));
    for step in server_walk(&listed, pinned) {
        match step {
            Step::Pinned => lines.push(Line::Pinned),
            Step::PinnedEnd => lines.push(Line::PinnedEnd),
            Step::Heading { name, fold } => {
                under_fold = folded.is_some_and(|folded| folded.contains(fold));
                lines.push(Line::Heading {
                    name: name.to_owned().into(),
                    fold: fold.to_owned(),
                    collapsed: under_fold,
                });
            }
            Step::Room { room, pinned } => {
                if pinned || !under_fold || shown_folded(state, room) {
                    lines.push(Line::Channel(Box::new(channel(state, room))));
                    lines.extend(people(state, room));
                }
            }
        }
    }
    join_threads(&mut lines);
    if listed.is_empty() {
        lines.push(empty());
    }
    lines
}
