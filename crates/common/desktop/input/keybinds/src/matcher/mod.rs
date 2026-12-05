mod compiled;
mod hold;
mod press;
mod query;
#[cfg(test)]
pub(crate) mod tests;

pub(crate) use compiled::Compiled;

use selixyyap_core::keybinds::Action;

pub(crate) struct Matcher {
    pub(crate) codes: Vec<u32>,
    held: Vec<bool>,
    bindings: Vec<Compiled>,
    holding: [u8; 2],
}

pub(crate) type Out<'a> = &'a mut dyn FnMut(Action, bool);
