mod api;
mod apply;
mod lines;
#[cfg(test)]
mod tests;
mod write;

pub use api::*;

use selixyyap_instance::APP_ID;

const SCHEMES: [&str; 2] = ["x-scheme-handler/discord", "x-scheme-handler/selixyyap"];
const DEFAULTS: &str = "[Default Applications]";
const PREVIOUS: &str = "discord-protocol-previous";

fn desktop() -> String {
    format!("{APP_ID}.desktop")
}
