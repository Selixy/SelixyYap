use gpui::{AppContext, Context, DismissEvent, Entity, EventEmitter, SharedString, Subscription};
use selixyyap_call::person_slider;
use selixyyap_core::{i18n::tr, volume::Kind};
use selixyyap_gpui_session::Session;

use crate::common::{Slider, SliderEvent, observe_prefs, set_person_volume};

pub(crate) struct PersonMenu {
    pub(super) session: Entity<Session>,
    pub(super) room: String,
    pub(super) person: String,
    pub(super) name: SharedString,
    pub(super) sliders: Vec<Entity<Slider>>,
    _follows: Vec<Subscription>,
}

impl EventEmitter<DismissEvent> for PersonMenu {}

fn found(session: &Session, room: &str, user: &str) -> (String, String, bool, bool) {
    let in_call = session
        .state()
        .voice
        .participants
        .iter()
        .find(|person| person.person == user || person.id == user);
    let listed = session.app().voice_person(room, user);
    let person = in_call.map_or(user, |person| &person.person);
    let name = in_call
        .map(|person| person.user.clone())
        .or_else(|| listed.map(|person| person.name.clone()))
        .unwrap_or_default();
    let live = in_call.map_or_else(
        || listed.is_some_and(|person| person.streaming),
        |person| person.streaming,
    );
    let local = in_call.is_some_and(|person| person.local);
    (person.to_owned(), name, live, local)
}

fn volume(
    session: &Entity<Session>,
    (kind, person): (Kind, String),
    cx: &mut Context<'_, PersonMenu>,
) -> (Entity<Slider>, Subscription) {
    let label = if kind == Kind::Stream {
        tr("call.person.stream_volume")
    } else {
        tr("call.person.user_volume")
    };
    let value = person_slider(kind, &person);
    let slider = cx.new(|_| Slider::new(label, value, selixyyap_call::MOST_VOLUME));
    let session = session.clone();
    let moved = cx.subscribe(&slider, move |_, _, event, cx| {
        let (value, done) = match event {
            SliderEvent::Moved(value) => (*value, false),
            SliderEvent::Released(value) => (*value, true),
        };
        set_person_volume(&session, (kind, &person), value, done, cx);
    });
    (slider, moved)
}

impl PersonMenu {
    pub(crate) fn new(
        session: Entity<Session>,
        (room, user): (String, String),
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let (person, name, live, local) = found(session.read(cx), &room, &user);
        let kinds = [(Kind::Voice, !local), (Kind::Stream, !local && live)];
        let mut follows = vec![
            cx.observe(&session, |_, _, cx| cx.notify()),
            observe_prefs(cx),
        ];
        let mut sliders = Vec::new();
        for (kind, _) in kinds.into_iter().filter(|(_, shown)| *shown) {
            let (slider, moved) = volume(&session, (kind, person.clone()), cx);
            sliders.push(slider);
            follows.push(moved);
        }
        Self {
            session,
            room,
            person,
            name: name.into(),
            sliders,
            _follows: follows,
        }
    }
}
