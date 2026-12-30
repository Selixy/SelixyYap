use std::path::Path;

const DATA_DIR: &str = "--data-dir";

#[cfg(unix)]
const WAIT_THEN_START: &str = r#"
old=$1
shift
while kill -0 "$old" 2>/dev/null; do
    sleep 0.1
done
exec "$@"
"#;

#[cfg(unix)]
const OLD_MOUNT: [&str; 4] = ["APPIMAGE", "APPDIR", "ARGV0", "OWD"];

pub fn kept_arguments(given: &[String]) -> Vec<String> {
    given
        .windows(2)
        .find(|pair| pair[0] == DATA_DIR)
        .map(<[String]>::to_vec)
        .unwrap_or_default()
}

#[cfg(unix)]
pub(super) fn relaunch(program: &Path, arguments: &[String]) -> Result<(), String> {
    use std::{
        os::unix::process::CommandExt,
        process::{Command, Stdio},
    };
    let mut waiting = Command::new("/bin/sh");
    for name in OLD_MOUNT {
        waiting.env_remove(name);
    }
    waiting
        .args(["-c", WAIT_THEN_START, "sh"])
        .arg(std::process::id().to_string())
        .arg(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(drop)
        .map_err(|error| error.to_string())
}

#[cfg(not(unix))]
pub(super) fn relaunch(_: &Path, _: &[String]) -> Result<(), String> {
    Err(selixyyap_core::i18n::tr("AppImages are for Linux.").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_data_folder_is_handed_to_the_new_program() {
        let given = [
            "--background",
            "--data-dir",
            "/a b",
            "discord://-/channels/@me",
        ]
        .map(str::to_owned);
        assert_eq!(kept_arguments(&given), ["--data-dir", "/a b"]);
        assert!(kept_arguments(&given[..1]).is_empty());
    }
}
