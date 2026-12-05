use selixyyap_core::{
    application::{Action, MenuChoice},
    chat::MemberChange,
    voice::Command,
    volume::{self, Kind},
};

pub const MOST_VOLUME: u32 = 200;

pub fn person_slider(kind: Kind, person: &str) -> u32 {
    volume::to_slider(volume::get(kind, person)).round() as u32
}

pub fn person_gain(kind: Kind, slider: u32) -> f32 {
    let default = kind.default_gain();
    if (slider as f32 - volume::to_slider(default)).abs() < 1.0 {
        default
    } else {
        volume::from_slider(slider as f32)
    }
}

pub fn person_action(room: &str, person: &str, choice: MenuChoice, ticked: bool) -> Option<Action> {
    let member = |change| Action::ChangeMember {
        place: room.to_owned(),
        user: person.to_owned(),
        change,
    };
    Some(match choice {
        MenuChoice::SelfMute => Action::Voice(Command::Mute(ticked)),
        MenuChoice::SelfDeafen => Action::Voice(Command::Deafen(ticked)),
        MenuChoice::ServerMute => member(MemberChange::ServerMute(ticked)),
        MenuChoice::ServerDeafen => member(MemberChange::ServerDeafen(ticked)),
        MenuChoice::Disconnect => member(MemberChange::Move(None)),
        _ => return None,
    })
}
