use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use selixyyap_call::{FRAME_RATES, RESOLUTIONS};
use selixyyap_core::{i18n, i18n::tr, voice::Resolution};
use selixyyap_gpui_kit::{Button, Icon, Scrollbar, Scroller, Spinner, floating_surface, metrics};

use super::{
    SharePicker,
    picker::Listed,
    rows::{row, screen_card},
};
use crate::common::heading;

const WIDTH: f32 = 336.0;
const LIST_HEIGHT: f32 = 420.0;

fn resolution(resolution: Resolution) -> &'static str {
    match resolution {
        Resolution::P720 => "720p",
        Resolution::P1080 => "1080p",
        Resolution::Source => tr("call.share.source"),
    }
}

impl SharePicker {
    fn sources(&self, listed: &Listed, cx: &mut Context<'_, Self>) -> Vec<AnyElement> {
        let sources = &listed.sources;
        let mut all = Vec::new();
        if !sources.screens.is_empty() {
            all.push(heading(tr("call.share.screens"), cx).into_any_element());
            let cards = sources.screens.iter().zip(&listed.pictures);
            let cards = cards.enumerate().map(|(index, (title, picture))| {
                screen_card(index, title, picture.clone(), self.pick == index, cx)
            });
            let cards: Vec<_> = cards.collect();
            let grid = div().flex().flex_wrap().gap(px(metrics::SPACE_XXS));
            all.push(grid.children(cards).into_any_element());
        }
        let dialog = sources.screens.len() + sources.windows.len();
        let mut group = |title: &'static str, titles: &[String], first: usize| {
            if titles.is_empty() {
                return;
            }
            all.push(heading(title, cx).into_any_element());
            for (index, title) in titles.iter().enumerate() {
                let at = first + index;
                let id = format!("call-source-{at}");
                let item = row(id, title.clone(), self.pick == at, cx, move |picker| {
                    picker.pick = at;
                });
                all.push(item.into_any_element());
            }
        };
        group(
            tr("call.share.windows"),
            &sources.windows,
            sources.screens.len(),
        );
        if sources.dialog && !sources.cameras.is_empty() {
            let label = tr("call.share.screen_or_window");
            let item = row(
                "call-dialog",
                label,
                self.pick == dialog,
                cx,
                move |picker| {
                    picker.pick = dialog;
                },
            );
            let item = item.sublabel(tr("call.share.picked_in_the_system_s_dialog"));
            all.push(heading(tr("call.share.screen"), cx).into_any_element());
            all.push(item.into_any_element());
        }
        let cameras = dialog + usize::from(sources.dialog);
        let camera = |index: usize, title: &String| {
            let at = cameras + index;
            let id = format!("call-source-{at}");
            let item = row(id, title.clone(), self.pick == at, cx, move |picker| {
                picker.pick = at;
            });
            item.into_any_element()
        };
        let listed: Vec<_> = sources
            .cameras
            .iter()
            .enumerate()
            .map(|(index, title)| camera(index, title))
            .collect();
        if !listed.is_empty() {
            all.push(heading(tr("call.share.cameras"), cx).into_any_element());
            all.extend(listed);
        }
        all
    }

    fn qualities(&self, cx: &mut Context<'_, Self>) -> Vec<AnyElement> {
        let quality = self.quality;
        let mut all = vec![heading(tr("call.share.resolution"), cx).into_any_element()];
        for each in RESOLUTIONS {
            let id = format!("call-resolution-{each:?}");
            let checked = quality.resolution == each;
            let item = row(id, resolution(each), checked, cx, move |picker| {
                picker.quality.resolution = each;
            });
            all.push(item.into_any_element());
        }
        all.push(heading(tr("call.share.frame_rate"), cx).into_any_element());
        for fps in FRAME_RATES {
            let label = i18n::fill(tr("call.share.fps"), &[&fps]);
            let id = format!("call-fps-{fps}");
            let item = row(id, label, quality.fps == fps, cx, move |picker| {
                picker.quality.fps = fps;
            });
            all.push(item.into_any_element());
        }
        all.push(heading(tr("call.share.encoding"), cx).into_any_element());
        let label = tr("call.share.higher_quality");
        let high = row("call-high", label, quality.high_quality, cx, |picker| {
            picker.quality.high_quality = !picker.quality.high_quality;
        });
        let high = high.sublabel(tr("call.share.sharper_at_twice_the_cpu"));
        all.push(high.into_any_element());
        all
    }
}

impl Render for SharePicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let panel = floating_surface(cx)
            .w(px(WIDTH))
            .flex()
            .flex_col()
            .p(px(metrics::SPACE_XS))
            .gap(px(metrics::SPACE_XS))
            .text_size(px(metrics::SMALL_TEXT_SIZE));
        let Some(listed) = &self.listed else {
            return panel
                .items_center()
                .child(Spinner::new("call-share-listing"));
        };
        let mut choices = self.sources(listed, cx);
        if !listed.switching {
            choices.extend(self.qualities(cx));
        }
        let label = if listed.switching {
            tr("call.share.switch")
        } else {
            tr("call.share.go_live")
        };
        let list = Scroller::new("call-share-list")
            .bar(Scrollbar::ThinFade)
            .max_h(px(LIST_HEIGHT))
            .children(choices);
        let go = Button::new("call-share-go", label)
            .icon(Icon::ScreenShare)
            .on_click(cx.listener(|picker, _, _, cx| picker.go(cx)));
        panel.child(list).child(go)
    }
}
