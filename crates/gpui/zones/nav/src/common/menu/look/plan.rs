// Which groups a menu shows, which choices it leaves out and what it folds.
use selixyyap_core::application::MenuChoice;

use super::{Groups, Scope, groups};
use crate::common::menu::act::Folding;

pub(crate) struct Plan<'a> {
    pub(crate) scope: Scope,
    pub(crate) layout: Groups,
    pub(crate) skip: &'a [MenuChoice],
    pub(crate) folding: Option<&'a Folding>,
}

impl Plan<'_> {
    pub(crate) fn of(scope: Scope) -> Self {
        Self {
            scope,
            layout: groups(scope),
            skip: &[],
            folding: None,
        }
    }
}
