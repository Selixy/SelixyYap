use std::sync::Arc;

use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, RenderImage, SharedString, Styled, black,
    div, prelude::FluentBuilder, px,
};
use selixyyap_call::{Slot, share_status, speaking, status, watch_status};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{
    i18n::tr,
    voice::{CameraPhase, Participant, SharePhase, State},
};
use selixyyap_gpui_kit::{Icon, color, metrics, theme};

use super::{
    parts::{picture, pill, viewers},
    place::Placed,
};

const FACE_SHARE: f32 = 0.45;
const FACE_MOST: f32 = 80.0;

pub(super) struct Face {
    pub(super) content: AnyElement,
    pub(super) ground: Hsla,
    pub(super) name: SharedString,
    pub(super) marks: Vec<(Icon, Hsla)>,
    pub(super) live: bool,
    pub(super) ring: bool,
    pub(super) corners: Vec<AnyElement>,
    pub(super) watching: bool,
    pub(super) watch: Option<String>,
    pub(super) user: Option<String>,
}

fn said(words: impl Into<SharedString>) -> AnyElement {
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .text_center()
        .text_color(gpui::white())
        .child(words.into())
        .into_any_element()
}

fn screen(name: impl Into<SharedString>, content: AnyElement) -> Face {
    Face {
        content,
        ground: black(),
        name: name.into(),
        marks: Vec::new(),
        live: true,
        ring: false,
        corners: Vec::new(),
        watching: false,
        watch: None,
        user: None,
    }
}

fn watched(voice: &State, person: &Participant, image: Option<Arc<RenderImage>>, cx: &App) -> Face {
    let watching = voice
        .watching
        .as_ref()
        .filter(|seen| seen.user == person.id);
    let content = match (watching, image) {
        (Some(_), Some(image)) => picture(image),
        (Some(_), None) => said(watch_status(voice)),
        (None, _) => {
            let ground = color(theme(cx).danger);
            let offer = pill(Some(ground)).child(tr("common.watch_stream"));
            div()
                .flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(offer)
                .into_any_element()
        }
    };
    let mut face = screen(person.user.clone(), content);
    face.marks = vec![(Icon::ScreenShare, gpui::white())];
    face.watching = watching.is_some();
    face.watch = watching.is_none().then(|| person.id.clone());
    face.user = Some(person.id.clone());
    let shown = watching.and_then(|seen| viewers(voice, &seen.viewers, Some(&seen.user)));
    face.corners.extend(shown);
    face
}

fn avatar(person: &Participant, height: f32, chat: &ChatContext) -> AnyElement {
    let side = (height * FACE_SHARE).min(FACE_MOST).round();
    let id = SharedString::from(format!("call-face-{}", person.id));
    let face = Avatar::new(id, person.user.clone(), chat.clone())
        .size(side)
        .picture(person.avatar.as_deref());
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .pb(px(metrics::SPACE_MD))
        .when(!person.connected, |face| {
            face.opacity(metrics::DISABLED_OPACITY)
        })
        .child(face)
        .into_any_element()
}

pub(super) fn face(
    voice: &State,
    placed: &Placed,
    (image, chat): (Option<Arc<RenderImage>>, &ChatContext),
    cx: &App,
) -> Face {
    let index = match placed.slot {
        Slot::OwnScreen => {
            let sharing = voice.sharing.as_ref();
            let live = sharing.is_some_and(|shared| shared.phase == SharePhase::Live);
            let content = image.map_or_else(|| said(share_status(voice)), picture);
            let mut face = screen(tr("common.your_screen"), content);
            face.live = live;
            let shown = sharing.and_then(|shared| viewers(voice, &shared.viewers, None));
            face.corners.extend(shown);
            return face;
        }
        Slot::Stream(index) => return watched(voice, &voice.participants[index], image, cx),
        Slot::Person(index) => index,
    };
    let person = &voice.participants[index];
    let streams = person.streaming && !person.local && person.video.is_none();
    let mut face = if streams {
        watched(voice, person, image, cx)
    } else {
        let colors = theme(cx);
        let filmed = person.video.is_some().then_some(image).flatten();
        let ground = if filmed.is_some() {
            black()
        } else {
            color(colors.raised)
        };
        let content = filmed.map_or_else(|| avatar(person, placed.rect.height, chat), picture);
        let mut face = screen(person.user.clone(), content);
        face.ground = ground;
        face.live = person.streaming && (person.local || person.video.is_none());
        face.user = Some(person.id.clone());
        face
    };
    let danger = color(theme(cx).danger);
    if person.muted && !person.deafened {
        face.marks.push((Icon::MicOff, danger));
    }
    if person.deafened {
        face.marks.push((Icon::HeadphoneOff, danger));
    }
    face.ring = speaking(person);
    if person.problem.is_some() || !person.connected {
        let note = pill(None).child(status(person).to_owned());
        face.corners.push(note.into_any_element());
    }
    if person.local && voice.camera_phase == CameraPhase::Starting {
        let note = pill(None).child(tr("common.starting_camera"));
        face.corners.push(note.into_any_element());
    }
    face
}
