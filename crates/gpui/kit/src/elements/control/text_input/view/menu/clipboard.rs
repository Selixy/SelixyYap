use gpui::{ClipboardItem, Context, Window};

use super::items::leave;
use crate::{CopyText, CutText, MenuItem, PasteText, TextInput, TextMenu};

const CUT: &str = "X";
const COPY: &str = "C";
const PASTE: &str = "V";

fn shortcut(key: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("\u{2318}{key}")
    } else {
        format!("Ctrl+{key}")
    }
}

fn run(
    cx: &Context<'_, TextInput>,
    act: fn(&mut TextInput, &mut Window, &mut Context<'_, TextInput>),
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static {
    let this = cx.weak_entity();
    move |_, window, cx| leave(&this, window, cx, act)
}

fn paste_through_window(
    cx: &Context<'_, TextInput>,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static {
    let this = cx.weak_entity();
    move |_, window, cx| {
        leave(&this, window, cx, |_, _, _| {});
        window.defer(cx, |window, cx| window.dispatch_action(Box::new(PasteText), cx));
    }
}

pub(super) fn clipboard(
    input: &TextInput,
    labels: &TextMenu,
    cx: &mut Context<'_, TextInput>,
) -> Vec<MenuItem> {
    let mut items = Vec::new();
    if input.selected_text().is_some() {
        items.push(
            MenuItem::new("text-cut", labels.cut.clone())
                .shortcut(shortcut(CUT))
                .on_click(run(cx, |input, window, cx| input.cut(&CutText, window, cx))),
        );
        items.push(
            MenuItem::new("text-copy", labels.copy.clone())
                .shortcut(shortcut(COPY))
                .on_click(run(cx, |input, window, cx| input.copy(&CopyText, window, cx))),
        );
    }
    items.push(
        MenuItem::new("text-paste", labels.paste.clone())
            .shortcut(shortcut(PASTE))
            .on_click(paste_through_window(cx)),
    );
    let mixed = cx
        .read_from_clipboard()
        .is_some_and(|item: ClipboardItem| item.text().is_some() && item.entries().len() > 1);
    if mixed {
        items.push(
            MenuItem::new("text-paste-plain", labels.paste_plain.clone()).on_click(run(
                cx,
                |input, window, cx| input.paste(&PasteText, window, cx),
            )),
        );
    }
    items
}
