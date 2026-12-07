use gpui::{Context, SharedString};
use selixyyap_gpui_kit::Icon;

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
    pub leading: Option<Icon>,
    pub small: bool,
    pub area: Option<f32>,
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
            leading: None,
            small: false,
            area: None,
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

    pub fn search(mut self, small: bool) -> Self {
        self.leading = Some(Icon::Search);
        self.small = small;
        self
    }
}
