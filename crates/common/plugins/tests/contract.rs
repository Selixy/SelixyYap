#![cfg(unix)]

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use selixyyap_plugins::{Capability, ContractError, command, hello, reply, welcome};

const FAKE: &str = r#"#!/bin/sh
export -p > "$2/environment"
printf '%s\n' "$@" > "$2/arguments"
read -r line
printf '%s\n' "$line" > "$2/received"
printf '%s\n' '{"id":9,"ok":true}' '{"id":1,"ok":true,"protocol":1}'
while read -r line; do :; done
"#;

fn fake(folder: &Path) -> PathBuf {
    let program = folder.join("fake");
    fs::write(&program, FAKE).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    program
}

#[test]
fn a_plugin_greets_then_stops_when_its_input_closes() {
    let folder = tempfile::tempdir().unwrap();
    let data = folder.path().join("data");
    fs::create_dir(&data).unwrap();
    let mut child = command(&fake(folder.path()), &data).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(input, "{}", hello(1)).unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let answer = lines
        .find_map(|line| reply(&line.unwrap(), 1))
        .unwrap()
        .unwrap();
    assert_eq!(welcome(&answer, Capability::Words), Ok(()));
    drop(input);
    assert!(child.wait().unwrap().success());
    let received = fs::read_to_string(data.join("received")).unwrap();
    assert!(received.contains(r#""op":"hello""#));
    assert!(received.contains(r#""contract":1"#));
}

#[test]
fn a_plugin_sees_its_data_folder_and_none_of_our_environment() {
    let folder = tempfile::tempdir().unwrap();
    let data = folder.path().join("data");
    fs::create_dir(&data).unwrap();
    let mut child = command(&fake(folder.path()), &data).spawn().unwrap();
    writeln!(child.stdin.take().unwrap(), "{}", hello(1)).unwrap();
    child.wait_with_output().unwrap();
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    assert!(std::env::var_os("HOME").is_some());
    let seen = fs::read_to_string(data.join("environment")).unwrap();
    for name in ["CARGO_", "HOME=", "DBUS_", "XDG_", "SELIXYYAP"] {
        assert!(!seen.contains(name), "{name} reached the plugin");
    }
    let arguments = fs::read_to_string(data.join("arguments")).unwrap();
    assert_eq!(arguments, format!("--data\n{}\n", data.display()));
}

#[test]
fn a_wrong_version_a_missing_capability_and_a_refusal_are_errors() {
    let answer = |text: &str| reply(text, 1).unwrap().unwrap();
    assert_eq!(
        welcome(&answer(r#"{"id":1,"protocol":2}"#), Capability::Words),
        Err(ContractError::Version(Some(2)))
    );
    assert_eq!(
        welcome(
            &answer(r#"{"id":1,"protocol":1,"capabilities":[]}"#),
            Capability::Words
        ),
        Err(ContractError::Capability(Capability::Words))
    );
    assert_eq!(
        reply(r#"{"id":1,"ok":false,"error":"no"}"#, 1),
        Some(Err(ContractError::Refused("no".to_owned())))
    );
    assert_eq!(reply("noise", 1), Some(Err(ContractError::Unreadable)));
    assert_eq!(reply(r#"{"id":null,"ok":false}"#, 1), None);
}
