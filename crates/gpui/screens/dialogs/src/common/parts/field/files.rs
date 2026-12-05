use std::path::{Path, PathBuf};

use gpui::{AnyElement, Context, ElementId, IntoElement, PathPromptOptions, SharedString};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Glyph, Icon, IconButton, ListItem, metrics};

use super::clicked;
use crate::common::{Dialog, Host};

pub(crate) fn pick_files<D: Dialog>(
    title: &'static str,
    action: impl FnOnce(Vec<PathBuf>) -> Action + 'static,
    cx: &mut Context<'_, Host<D>>,
) {
    let chosen = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: true,
        prompt: Some(SharedString::from(title)),
    });
    cx.spawn(async move |host, cx| {
        if let Ok(Ok(Some(paths))) = chosen.await {
            host.update(cx, |host, cx| host.send(action(paths), cx))
                .ok();
        }
    })
    .detach();
}

pub(crate) fn attached<D: Dialog>(
    id: ElementId,
    path: &Path,
    removed: Option<impl Fn(&mut D) -> Option<Action> + 'static>,
    cx: &Context<'_, Host<D>>,
) -> AnyElement {
    let name = path.file_name().unwrap_or(path.as_os_str());
    let remove = removed.map(|removed| {
        IconButton::new("file-remove", Icon::X)
            .tooltip(tr("common.remove"))
            .on_click(clicked(removed, cx))
    });
    let row = ListItem::new(id)
        .leading(Glyph::new(Icon::File).size(metrics::ICON_SMALL))
        .label(SharedString::from(name.to_string_lossy().into_owned()));
    match remove {
        Some(remove) => row.trailing(remove).into_any_element(),
        None => row.into_any_element(),
    }
}
