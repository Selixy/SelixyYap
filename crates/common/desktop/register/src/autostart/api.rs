use super::platform;
use crate::quote::path_text;

pub const SUPPORTED: bool = cfg!(any(target_os = "linux", windows));

pub fn enabled() -> bool {
    platform::enabled()
}

pub fn set(on: bool) -> std::io::Result<()> {
    match on {
        true => platform::write(&command()?),
        false => platform::remove(),
    }
}

pub fn refresh() {
    if enabled()
        && let Err(error) = set(true)
    {
        tracing::warn!(%error, "could not update starting at sign-in");
    }
}

fn command() -> std::io::Result<Vec<String>> {
    let program = std::env::current_exe()?;
    #[cfg(target_os = "linux")]
    let program = crate::entry::appimage(&program).unwrap_or(program);
    let mut command = vec![path_text(program)?, "--background".to_owned()];
    let arguments: Vec<String> = std::env::args().collect();
    if let Some(index) = arguments
        .iter()
        .position(|argument| argument == "--data-dir")
        && let Some(folder) = arguments.get(index + 1)
    {
        let folder = std::path::absolute(folder)?;
        command.extend(["--data-dir".to_owned(), path_text(folder)?]);
    }
    Ok(command)
}
