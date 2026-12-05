use std::{cell::RefCell, ops::Range};

use gpui::{Context, FocusHandle, Pixels, Point, SharedString};

use crate::elements::control::text_input::{
    edit::{FormatState, bind_keys},
    model::TextMenu,
    spelling::Spelling,
    view::ViewState,
};

pub struct TextInput {
    pub(crate) focus: FocusHandle,
    pub(crate) content: String,
    pub(crate) placeholder: SharedString,
    pub(crate) selected: Range<usize>,
    pub(crate) reversed: bool,
    pub(crate) marked: Option<Range<usize>>,
    pub(crate) max_lines: usize,
    pub(crate) boxed: bool,
    pub(crate) sunken: bool,
    pub(crate) selecting: bool,
    pub(crate) goal: Option<Pixels>,
    pub(crate) view: ViewState,
    pub(crate) spelling: Option<RefCell<Spelling>>,
    pub(crate) menu: Option<TextMenu>,
    pub(crate) menu_at: Option<Point<Pixels>>,
    pub(crate) format: FormatState,
    pub(crate) masked: bool,
}

impl TextInput {
    pub fn new(cx: &mut Context<'_, Self>) -> Self {
        bind_keys(cx);
        Self {
            focus: cx.focus_handle(),
            content: String::new(),
            placeholder: SharedString::default(),
            selected: 0..0,
            reversed: false,
            marked: None,
            max_lines: 1,
            boxed: true,
            sunken: false,
            selecting: false,
            goal: None,
            view: ViewState::default(),
            spelling: None,
            menu: None,
            menu_at: None,
            format: FormatState::default(),
            masked: false,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn multiline(mut self, max_lines: usize) -> Self {
        self.max_lines = max_lines.max(1);
        self
    }

    pub fn context_menu(mut self, menu: TextMenu) -> Self {
        self.menu = Some(menu);
        self
    }

    pub fn bare(mut self) -> Self {
        self.boxed = false;
        self
    }

    pub fn sunken(mut self) -> Self {
        self.sunken = true;
        self
    }

    pub(crate) fn is_multiline(&self) -> bool {
        self.max_lines > 1
    }
}
