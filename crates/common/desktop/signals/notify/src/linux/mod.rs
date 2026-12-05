mod image;
mod listen;
mod run;
#[cfg(test)]
mod tests;

pub(crate) use run::*;

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
