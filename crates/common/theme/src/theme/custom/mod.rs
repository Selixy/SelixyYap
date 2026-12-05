mod ids;
mod lookup;
mod stored;
#[cfg(test)]
mod tests;

use crate::theme::Theme;

pub use ids::{new_id, tidy};
pub use lookup::{Start, chosen, lookup, starts};

#[derive(Clone, Debug, PartialEq)]
pub struct Custom {
    pub id: String,
    pub name: String,
    pub base: &'static str,
    pub theme: Theme,
}
