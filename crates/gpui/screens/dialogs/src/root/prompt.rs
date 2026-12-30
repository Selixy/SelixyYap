// Draws every prompt the window asks for with the kit's modal, never the engine's plain box.
// The first answer is the one asked for, shown last; Escape and the backdrop give the last one.
use gpui::{
    App, AppContext, Context, EventEmitter, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, PromptButton, PromptLevel, PromptResponse, Render,
    SharedString, Styled, Window, div,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Modal, ModalSize};

struct Asked {
    title: SharedString,
    detail: Option<SharedString>,
    answers: Vec<SharedString>,
    critical: bool,
    focus: FocusHandle,
}

impl EventEmitter<PromptResponse> for Asked {}

impl Focusable for Asked {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Asked {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let last = self.answers.len().saturating_sub(1);
        let mut modal = Modal::new("prompt")
            .title(self.title.clone())
            .size(ModalSize::Alert)
            .on_dismiss({
                let asked = cx.entity();
                move |_, cx| asked.update(cx, |_, cx| cx.emit(PromptResponse(last)))
            });
        if let Some(detail) = &self.detail {
            modal = modal.subtitle(detail.clone());
        }
        for (index, label) in self.answers.iter().enumerate().rev() {
            let kind = match index {
                0 if self.critical => ButtonKind::Danger,
                0 => ButtonKind::Primary,
                _ => ButtonKind::Secondary,
            };
            let button = Button::new(("prompt-answer", index), label.clone())
                .kind(kind)
                .size(ButtonSize::Lg)
                .flex_1()
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(PromptResponse(index))));
            modal = modal.footer(button);
        }
        div()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(move |_, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    cx.emit(PromptResponse(last));
                }
            }))
            .child(modal)
    }
}

pub fn install_prompts(cx: &mut App) {
    cx.set_prompt_builder(|level, title, detail, answers, handle, window, cx| {
        let asked = cx.new(|cx| Asked {
            title: title.to_owned().into(),
            detail: detail.map(|detail| detail.to_owned().into()),
            answers: answers.iter().map(PromptButton::label).cloned().collect(),
            critical: level == PromptLevel::Critical,
            focus: cx.focus_handle(),
        });
        handle.with_view(asked, window, cx)
    });
}
