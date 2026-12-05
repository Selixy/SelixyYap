mod command;
mod links;
mod registry;
#[cfg(test)]
mod tests;

pub use links::*;
pub use registry::set_string;

const PROTOCOL: &str = r"Software\Classes\discord";
const SELIXYYAP_PROTOCOL: &str = r"Software\Classes\selixyyap";
const SELIXYYAP_COMMAND: &str = r"Software\Classes\selixyyap\shell\open\command";
const SELIXYYAP_ICON: &str = r"Software\Classes\selixyyap\DefaultIcon";
const COMMAND: &str = r"Software\Classes\discord\shell\open\command";
const BACKUP: &str = r"Software\SelixyYap\DiscordProtocol";
const PREVIOUS_COMMAND: &str = "PreviousCommand";
const HAD_COMMAND: &str = "HadCommand";
const HAD_URL_PROTOCOL: &str = "HadUrlProtocol";
