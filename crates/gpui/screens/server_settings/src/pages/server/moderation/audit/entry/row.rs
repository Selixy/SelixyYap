use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::{Action, AuditInput, AuditKind, AuditLogPage, AuditRow},
    clock,
};
use selixyyap_gpui_kit::{Glyph, Icon, border_subtle, color, metrics, theme};

use super::words::words;
use crate::common::{Ui, avatar, line, rule, stack};

const ITEM_INDENT: f32 = 52.0;

fn kind_icon(kind: AuditKind) -> Icon {
    match kind {
        AuditKind::Create => Icon::CirclePlus,
        AuditKind::Delete => Icon::Trash2,
        AuditKind::Update => Icon::Pencil,
    }
}

fn span(ui: Ui<'_>, entry: &AuditRow, now: u64) -> String {
    let twelve_hour = ui.handle.session().read(ui.cx).twelve_hour();
    let when = |seconds: u64| clock::calendar(seconds, now, twelve_hour);
    let (start, end) = (when(entry.start), when(entry.end));
    if start == end {
        start
    } else {
        format!("{start}\u{2014}{end}")
    }
}

fn head(ui: Ui<'_>, page: &AuditLogPage, index: usize, now: u64) -> AnyElement {
    let entry = &page.rows[index];
    let actor = entry
        .actor
        .and_then(|at| page.actors.get(at as usize))
        .map(|(_, user)| user);
    let (url, name) = actor.map_or(("", ""), |user| (user.avatar.as_str(), user.name.as_str()));
    let open = page.open == Some(index);
    let expandable = !entry.lines.is_empty();
    let text = stack()
        .flex_1()
        .min_w_0()
        .gap_0()
        .child(
            div()
                .line_height(px(metrics::AUDIT_LINE_HEIGHT))
                .child(words(
                    ui,
                    &entry.title,
                    metrics::TEXT_SIZE,
                    ui.ink(|theme| theme.text),
                    now,
                )),
        )
        .child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .text_color(ui.ink(|theme| theme.muted))
                .child(span(ui, entry, now)),
        );
    let caret = expandable.then(|| {
        Glyph::new(if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        })
        .size(metrics::ICON_MEDIUM)
        .color(ui.ink(|theme| theme.muted))
    });
    let hover = ui.ink(|theme| theme.row_hover);
    let kind = Glyph::new(kind_icon(entry.kind))
        .size(metrics::AUDIT_KIND_ICON)
        .color(kind_colour(ui, entry.kind));
    let head = line()
        .id(("audit-row", index))
        .pl(px(metrics::AUDIT_HEAD_START))
        .pr(px(metrics::AUDIT_HEAD_END))
        .py(px(metrics::AUDIT_HEAD_START))
        .gap(px(metrics::AUDIT_HEAD_GAP))
        .rounded(px(metrics::RADIUS_SM))
        .child(kind)
        .child(avatar(
            ui,
            ("audit-face", index),
            (url, name),
            metrics::AVATAR,
        ))
        .child(text)
        .children(caret);
    if !expandable {
        return head.into_any_element();
    }
    let press = ui
        .handle
        .send(move || Action::AuditLog(AuditInput::Toggle(index)));
    head.cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(press)
        .into_any_element()
}

fn kind_colour(ui: Ui<'_>, kind: AuditKind) -> gpui::Hsla {
    match kind {
        AuditKind::Create => ui.ink(|theme| theme.live),
        AuditKind::Delete => ui.ink(|theme| theme.danger),
        AuditKind::Update => ui.ink(|theme| theme.loud),
    }
}

fn lines(ui: Ui<'_>, entry: &AuditRow, now: u64) -> AnyElement {
    let colour = kind_colour(ui, entry.kind);
    let mut list = stack().gap(px(metrics::SPACE_XXS)).p(px(metrics::SPACE_SM));
    for (number, entry_line) in entry.lines.iter().enumerate() {
        list = list.child(
            line()
                .items_start()
                .gap(px(6.0))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(metrics::SMALL_TEXT_SIZE))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(colour)
                        .child(format!("{:02}\u{2014}", number + 1)),
                )
                .child(words(
                    ui,
                    &entry_line.words,
                    metrics::SMALL_TEXT_SIZE,
                    ui.ink(|theme| theme.secondary),
                    now,
                )),
        );
        for item in &entry_line.items {
            list = list.child(
                div()
                    .pl(px(ITEM_INDENT))
                    .text_size(px(13.0))
                    .text_color(ui.ink(|theme| theme.muted))
                    .child(item.clone()),
            );
        }
    }
    list.into_any_element()
}

pub(crate) fn audit_row(ui: Ui<'_>, page: &AuditLogPage, index: usize) -> AnyElement {
    let now = clock::now_ms() / 1000;
    let mut card = stack()
        .p(px(metrics::AUDIT_ROW_PADDING))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(color(border_subtle(ui.cx)))
        .bg(color(theme(ui.cx).raised))
        .child(head(ui, page, index, now));
    if page.open == Some(index) {
        card = card.child(rule()).child(lines(ui, &page.rows[index], now));
    }
    div()
        .w_full()
        .pb(px(metrics::SPACE_XS))
        .child(card)
        .into_any_element()
}
