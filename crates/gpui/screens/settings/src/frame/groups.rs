use std::rc::Rc;

use super::logout_entry;
use crate::{
    common::{NavGroup, NavSection, NavSubSection},
    pages::{GROUPS, Section},
    root::Settings,
};
use gpui::{Context, Window};
use selixyyap_core::i18n::tr;

fn matches(section: Section, query: &str) -> bool {
    query.is_empty()
        || section.title().to_lowercase().contains(query)
        || section
            .subs()
            .iter()
            .any(|sub| sub.title.to_lowercase().contains(query))
}

fn entry(screen: &Settings, section: Section, cx: &mut Context<'_, Settings>) -> NavSection {
    let selected = screen.section == section;
    let current = screen.current_sub();
    let subs = if selected {
        section
            .subs()
            .into_iter()
            .enumerate()
            .map(|(index, sub)| NavSubSection {
                id: sub.id,
                label: sub.title.into(),
                selected: current == index,
                press: Rc::new(cx.listener(move |screen, _, _: &mut Window, cx| {
                    screen.go_to(index, cx);
                })),
            })
            .collect()
    } else {
        Vec::new()
    };
    NavSection {
        id: section.id(),
        label: section.title().into(),
        icon: section.icon(),
        selected,
        danger: false,
        press: Rc::new(cx.listener(move |screen, _, _, cx| {
            screen.select(section, cx);
        })),
        anchor: selected.then(|| screen.nav_anchor.clone()),
        subs,
    }
}

pub(crate) fn groups(
    screen: &Settings,
    query: &str,
    cx: &mut Context<'_, Settings>,
) -> Vec<NavGroup> {
    let query = query.trim().to_lowercase();
    let logout = logout_entry(&query, cx);
    let mut groups: Vec<NavGroup> = GROUPS
        .iter()
        .filter_map(|&(title, sections)| {
            let sections: Vec<NavSection> = sections
                .iter()
                .filter(|&&section| matches(section, &query))
                .map(|&section| entry(screen, section, cx))
                .collect();
            (!sections.is_empty()).then(|| NavGroup {
                title: title.map(|title| tr(title).into()),
                sections,
            })
        })
        .collect();
    if let Some(logout) = logout {
        match groups.last_mut() {
            Some(last) => last.sections.push(logout),
            None => groups.push(NavGroup {
                title: None,
                sections: vec![logout],
            }),
        }
    }
    groups
}
