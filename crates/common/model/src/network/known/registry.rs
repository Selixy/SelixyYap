use std::sync::{LazyLock, RwLock};

use super::{super::Network, Messenger};

static KNOWN: LazyLock<RwLock<Vec<&'static Messenger>>> = LazyLock::new(|| RwLock::new(first()));

#[cfg(any(test, feature = "stand-ins"))]
fn first() -> Vec<&'static Messenger> {
    super::stand_ins::all()
}

#[cfg(not(any(test, feature = "stand-ins")))]
fn first() -> Vec<&'static Messenger> {
    Vec::new()
}

pub(in crate::network) fn find(wanted: impl Fn(&Messenger) -> bool) -> Option<Network> {
    let known = KNOWN.read().unwrap_or_else(|error| error.into_inner());
    let place = known.iter().position(|messenger| wanted(messenger))?;
    Some(Network::Plugin(u8::try_from(place).ok()?))
}

pub(in crate::network) fn at(place: u8) -> Option<&'static Messenger> {
    let known = KNOWN.read().unwrap_or_else(|error| error.into_inner());
    known.get(usize::from(place)).copied()
}

pub fn register(messenger: Messenger) -> Option<Network> {
    let mut known = KNOWN.write().unwrap_or_else(|error| error.into_inner());
    let place = known.iter().position(|found| {
        found.label == messenger.label
            || (!found.prefix.is_empty() && found.prefix == messenger.prefix)
    });
    if place.is_some_and(|place| *known[place] == messenger) {
        return Some(Network::Plugin(u8::try_from(place?).ok()?));
    }
    let index = u8::try_from(place.unwrap_or(known.len())).ok()?;
    let kept: &'static Messenger = Box::leak(Box::new(messenger));
    match place {
        Some(place) => known[place] = kept,
        None => known.push(kept),
    }
    Some(Network::Plugin(index))
}

pub fn of_plugin(id: &str) -> Option<Network> {
    find(|known| !id.is_empty() && known.plugin == id)
}

pub fn messengers() -> Vec<Network> {
    let known = KNOWN.read().unwrap_or_else(|error| error.into_inner());
    (0..=u8::MAX)
        .zip(known.iter())
        .filter(|(_, messenger)| !messenger.plugin.is_empty())
        .map(|(place, _)| Network::Plugin(place))
        .collect()
}
