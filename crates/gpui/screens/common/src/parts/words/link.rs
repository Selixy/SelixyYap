use gpui::{
    AnyElement, App, Div, HighlightStyle, InteractiveText, IntoElement, ParentElement,
    SharedString, Styled, StyledText, UnderlineStyle, div, px,
};
use selixyyap_gpui_kit::{link_text_color, metrics};

use crate::ui::Ui;

pub fn note_box<S>(ui: Ui<'_, S>) -> Div {
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.secondary))
}

pub fn phrase_link<S>(
    ui: Ui<'_, S>,
    id: &'static str,
    (words, phrase): (SharedString, &str),
    press: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let Some(start) = words.find(phrase) else {
        return StyledText::new(words).into_any_element();
    };
    let range = start..start + phrase.len();
    let link = HighlightStyle {
        color: Some(link_text_color(ui.cx)),
        ..Default::default()
    };
    let text = StyledText::new(words).with_highlights(vec![(range.clone(), link)]);
    InteractiveText::new(id, text)
        .on_click(vec![range], move |_, _, cx| press(cx))
        .into_any_element()
}

pub fn web_linked<S>(
    ui: Ui<'_, S>,
    id: &'static str,
    words: (SharedString, &str),
    url: &'static str,
) -> AnyElement {
    phrase_link(ui, id, words, move |cx| cx.open_url(url))
}

pub fn web_links<S>(
    ui: Ui<'_, S>,
    id: &'static str,
    words: SharedString,
    (underlined, links): (bool, &[(&str, &'static str)]),
) -> Div {
    let ink = HighlightStyle {
        color: (!underlined).then(|| link_text_color(ui.cx)),
        underline: underlined.then(|| UnderlineStyle {
            thickness: px(metrics::BORDER),
            ..Default::default()
        }),
        ..Default::default()
    };
    let (ranges, urls): (Vec<_>, Vec<_>) = links
        .iter()
        .filter_map(|(phrase, url)| {
            let start = words.find(phrase)?;
            Some((start..start + phrase.len(), *url))
        })
        .unzip();
    let marks = ranges
        .iter()
        .map(|range| (range.clone(), ink))
        .collect::<Vec<_>>();
    let text = StyledText::new(words).with_highlights(marks);
    let pressable = InteractiveText::new(id, text).on_click(ranges, move |index, _, cx| {
        cx.stop_propagation();
        if let Some(url) = urls.get(index) {
            cx.open_url(url);
        }
    });
    note_box(ui).child(pressable)
}

pub fn web_linked_note<S>(
    ui: Ui<'_, S>,
    id: &'static str,
    words: (SharedString, &str),
    url: &'static str,
) -> Div {
    note_box(ui).child(web_linked(ui, id, words, url))
}
