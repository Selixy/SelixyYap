use std::path::{Path, PathBuf};

pub fn program(folder: &Path, keeps: &str) -> PathBuf {
    let path = folder.join("sidecar.sh");
    let written = std::process::Command::new("sh")
        .arg("-c")
        .arg("printf '#!/bin/sh\\ncat > %s\\n' \"$1\" > \"$0\" && chmod 755 \"$0\"")
        .arg(&path)
        .arg(keeps)
        .status()
        .unwrap();
    assert!(written.success());
    path
}
