use super::*;

fn strings(arguments: &[&str]) -> Vec<String> {
    arguments
        .iter()
        .map(|&argument| argument.to_owned())
        .collect()
}

#[test]
fn a_handed_link_is_never_read_as_an_option() {
    let mut arguments = strings(&["--data-dir", "folder", OPEN_LINK, "--preview"]);
    assert_eq!(handed_link(&mut arguments), Ok(Some("--preview".into())));
    assert_eq!(arguments, ["--data-dir", "folder"]);
    let mut arguments = strings(&[
        OPEN_LINK,
        "discord://-/channels/1/2",
        "--data-dir",
        r"\\host\share",
    ]);
    assert_eq!(handed_link(&mut arguments), Err(3));
    assert!(arguments.is_empty());
    let mut arguments = strings(&["--background", OPEN_LINK]);
    assert_eq!(handed_link(&mut arguments), Ok(None));
    assert_eq!(arguments, ["--background"]);
}

#[test]
fn every_link_argument_is_taken_out() {
    let mut arguments = strings(&[
        "--data-dir",
        "folder",
        "discord://-/library",
        "SELIXYYAP://channels/@me",
        "https://example.com/channels/10/11",
    ]);
    assert_eq!(
        link_arguments(&mut arguments, |_| None),
        ["discord://-/library", "SELIXYYAP://channels/@me"]
    );
    assert_eq!(
        arguments,
        ["--data-dir", "folder", "https://example.com/channels/10/11"]
    );
}
