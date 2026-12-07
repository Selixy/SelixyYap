// The categories folded on this device, and what a category's menu folds.
use std::rc::Rc;

use gpui::{App, Context};

use super::Sidebar;
use crate::{common::Folding, sidebar::model::Line};

impl Sidebar {
    pub(crate) fn toggle_category(&mut self, fold: &str, cx: &mut Context<'_, Self>) {
        let Some(server) = self.server.clone() else {
            return;
        };
        let folded = self.collapsed.entry(server).or_default();
        if !folded.remove(fold) {
            folded.insert(fold.to_owned());
        }
        self.refresh(cx);
        cx.notify();
    }

    fn collapse_all_categories(&mut self, cx: &mut Context<'_, Self>) {
        let Some(server) = self.server.clone() else {
            return;
        };
        let headings = self.headings();
        self.collapsed.entry(server).or_default().extend(headings);
        self.refresh(cx);
        cx.notify();
    }

    fn headings(&self) -> Vec<String> {
        let (rows, _) = self.rows.shared();
        rows.iter()
            .filter_map(|line| match line {
                Line::Heading { fold, .. } => Some(fold.clone()),
                _ => None,
            })
            .collect()
    }

    pub(super) fn folding(&self, place: &str, cx: &Context<'_, Self>) -> Option<Folding> {
        let server = self.server.as_deref()?;
        if !self.session.read(cx).state().is_category(place) {
            return None;
        }
        let folded = self.collapsed.get(server);
        let is_folded = |fold: &str| folded.is_some_and(|folded| folded.contains(fold));
        let (toggle, all) = (cx.entity(), cx.entity());
        let key = place.to_owned();
        Some(Folding {
            folded: is_folded(place),
            all_folded: self.headings().iter().all(|fold| is_folded(fold)),
            toggle: Some(Rc::new(move |cx: &mut App| {
                toggle.update(cx, |sidebar, cx| sidebar.toggle_category(&key, cx));
            })),
            fold_all: Rc::new(move |cx: &mut App| {
                all.update(cx, Sidebar::collapse_all_categories);
            }),
        })
    }
}
