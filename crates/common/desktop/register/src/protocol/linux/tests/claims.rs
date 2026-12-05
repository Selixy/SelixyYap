use super::{folders, read};
use crate::{
    entry::write,
    protocol::linux::{
        apply::{apply, enabled_in},
        desktop,
    },
};

#[test]
fn claims_and_gives_back_the_lines_as_they_were() {
    let folders = folders();
    let current = "[Added Associations]\n\
        x-scheme-handler/discord=other.desktop;\n\
        \n\
        [Default Applications]\n\
        text/html=browser.desktop;\n\
        x-scheme-handler/discord = discord.desktop;vesktop.desktop;\n\
        \n\
        [Removed Associations]\n";
    write(&folders.list, current.as_bytes()).unwrap();
    assert!(!enabled_in(&folders.list));
    apply(&folders.list, &folders.previous, true).unwrap();
    assert!(enabled_in(&folders.list));
    let claimed = read(&folders.list);
    let ours = format!("x-scheme-handler/discord={};", desktop());
    assert!(claimed.contains(&format!("text/html=browser.desktop;\n{ours}\n")));
    assert!(claimed.contains("[Added Associations]\nx-scheme-handler/discord=other.desktop;"));
    assert!(claimed.contains(&format!(
        "x-scheme-handler/selixyyap={};\n\n[Removed",
        desktop()
    )));
    apply(&folders.list, &folders.previous, true).unwrap();
    apply(&folders.list, &folders.previous, false).unwrap();
    assert_eq!(read(&folders.list), current);
    assert!(!enabled_in(&folders.list));
    assert!(!folders.previous.exists());
}

#[test]
fn takes_out_a_line_there_was_none_of() {
    let folders = folders();
    apply(&folders.list, &folders.previous, true).unwrap();
    assert_eq!(
        read(&folders.list),
        format!(
            "[Default Applications]\nx-scheme-handler/discord={0};\nx-scheme-handler/selixyyap={0};\n",
            desktop()
        )
    );
    apply(&folders.list, &folders.previous, false).unwrap();
    assert_eq!(read(&folders.list), "[Default Applications]\n");
    assert!(!enabled_in(&folders.list));
}
