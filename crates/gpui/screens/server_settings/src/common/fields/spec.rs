use gpui::{Context, SharedString};

use crate::root::ServerSettings;

pub(crate) type Typed = fn(&mut ServerSettings, &str, String, &mut Context<'_, ServerSettings>);
pub(crate) type Submitted = fn(&mut ServerSettings, &str, &mut Context<'_, ServerSettings>);

pub(crate) struct Want {
    pub key: &'static str,
    pub item: String,
    pub value: String,
    pub placeholder: SharedString,
    pub lines: usize,
    pub typed: Typed,
    pub submitted: Option<Submitted>,
    pub focus: bool,
}

impl Want {
    pub fn new(key: &'static str, value: impl Into<String>, typed: Typed) -> Self {
        Self {
            key,
            item: String::new(),
            value: value.into(),
            placeholder: SharedString::default(),
            lines: 1,
            typed,
            submitted: None,
            focus: false,
        }
    }

    pub fn hint(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn submit(mut self, submitted: Submitted) -> Self {
        self.submitted = Some(submitted);
        self
    }

    pub fn focused(mut self) -> Self {
        self.focus = true;
        self
    }
}
