use gpui::{Entity, SharedString};
use selixyyap_call::person_action;
use selixyyap_core::{application::MenuChoice, i18n::tr, volume};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;

use crate::common::{dispatch, set_person_muted};

fn label(choice: MenuChoice) -> Option<&'static str> {
    Some(match choice {
        MenuChoice::LocalMute | MenuChoice::SelfMute => tr("common.mute"),
        MenuChoice::SoundboardMute => tr("place_menus.mute_soundboard"),
        MenuChoice::SelfDeafen => tr("common.deafen"),
        MenuChoice::ServerMute => tr("place_menus.server_mute"),
        MenuChoice::ServerDeafen => tr("place_menus.server_deafen"),
        MenuChoice::Disconnect => tr("place_menus.disconnect"),
        _ => return None,
    })
}

fn ticked(session: &Session, (room, person): (&str, &str), choice: MenuChoice) -> Option<bool> {
    let voice = &session.state().voice;
    let listed = session.app().voice_person(room, person);
    Some(match choice {
        MenuChoice::LocalMute => volume::muted(person),
        MenuChoice::SoundboardMute => volume::soundboard_muted(person),
        MenuChoice::SelfMute => voice.muted,
        MenuChoice::SelfDeafen => voice.deafened,
        MenuChoice::ServerMute => listed.is_some_and(|person| person.server_muted),
        MenuChoice::ServerDeafen => listed.is_some_and(|person| person.server_deafened),
        _ => return None,
    })
}

pub(super) fn choice_item(
    session: &Entity<Session>,
    place: (&str, &str),
    choice: MenuChoice,
    state: &Session,
) -> Option<MenuItem> {
    let label = label(choice)?;
    let ticked = ticked(state, place, choice);
    let id = SharedString::from(format!("call-person-{choice:?}"));
    let item = MenuItem::new(id, label);
    let item = match ticked {
        Some(ticked) => item.checked(ticked),
        None => item.danger(),
    };
    let on = !ticked.unwrap_or_default();
    let (session, room, person) = (session.clone(), place.0.to_owned(), place.1.to_owned());
    Some(item.on_click(move |_, _, cx| match choice {
        MenuChoice::LocalMute | MenuChoice::SoundboardMute => {
            let soundboard = choice == MenuChoice::SoundboardMute;
            set_person_muted(&session, (soundboard, &person), on, cx);
        }
        _ => {
            if let Some(action) = person_action(&room, &person, choice, on) {
                dispatch(&session, action, cx);
            }
        }
    }))
}
