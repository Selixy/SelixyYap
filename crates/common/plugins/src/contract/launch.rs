use std::{
    ffi::OsString,
    path::Path,
    process::{Command, Stdio},
};

const PASSED: [&str; 6] = ["LANG", "LC_ALL", "LC_CTYPE", "SystemRoot", "TEMP", "TMP"];

fn libraries(binary: &Path) -> Option<OsString> {
    let known = std::env::var_os("LD_LIBRARY_PATH");
    let mut paths = vec![binary.parent()?.to_path_buf()];
    paths.extend(known.iter().flat_map(std::env::split_paths));
    std::env::join_paths(paths).ok()
}

pub fn command(binary: &Path, data: &Path) -> Command {
    let mut command = Command::new(binary);
    command.env_clear();
    for name in PASSED {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    if let Some(libraries) = libraries(binary) {
        command.env("LD_LIBRARY_PATH", libraries);
    }
    command
        .arg("--data")
        .arg(data)
        .current_dir(data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    command
}
