use std::collections::BTreeMap;

use super::Kept;
use crate::Plugin;

pub fn switch(kept: &mut BTreeMap<String, Kept>, listed: &[Plugin], plugin: &Plugin, on: bool) {
    if on {
        let rivals = listed.iter().filter(|other| {
            other.id != plugin.id
                && other.capabilities.iter().any(|capability| {
                    !capability.shared() && plugin.capabilities.contains(capability)
                })
        });
        for rival in rivals {
            if let Some(found) = kept.get_mut(&*rival.id) {
                found.active = false;
            }
        }
    }
    if let Some(found) = kept.get_mut(&*plugin.id) {
        found.active = on;
    }
}
