use std::{io::Write, os::unix::net::UnixStream, path::Path};

use crate::claim::Launch;

pub(super) const SOCKET: &str = "instance.socket";

pub(crate) fn ask(root: &Path, launch: &Launch) -> std::io::Result<()> {
    let mut stream = UnixStream::connect(root.join(SOCKET))?;
    writeln!(stream, "{}", launch_line(launch))
}

pub(super) fn launch_line(launch: &Launch) -> String {
    format!(
        "open {} {}",
        launch.token.as_deref().unwrap_or("-"),
        launch.link.as_deref().unwrap_or("-")
    )
}

pub(super) fn launch_from_line(line: &str) -> Option<Launch> {
    let mut words = line.split_whitespace();
    if words.next() != Some("open") {
        return None;
    }
    let field = |word: Option<&str>| match word {
        None | Some("-") => None,
        Some(word) => Some(word.to_owned()),
    };
    let token = field(words.next());
    let link = field(words.next());
    if words.next().is_some() {
        return None;
    }
    Some(Launch { token, link })
}
