use super::line::{launch_from_line, launch_line};
use crate::claim::Launch;

fn launch(token: Option<&str>, link: Option<&str>) -> Launch {
    Launch {
        token: token.map(str::to_owned),
        link: link.map(str::to_owned),
    }
}

#[test]
fn launch_lines_carry_tokens_and_links() {
    let with_link = launch(
        Some("token-1"),
        Some("https://discord.com/channels/10/11/12"),
    );
    assert_eq!(
        launch_line(&with_link),
        "open token-1 https://discord.com/channels/10/11/12"
    );
    assert_eq!(launch_from_line(&launch_line(&with_link)), Some(with_link));
    assert_eq!(
        launch_from_line("open token-1"),
        Some(launch(Some("token-1"), None))
    );
    assert_eq!(
        launch_from_line("open - selixyyap://channels/@me/20"),
        Some(launch(None, Some("selixyyap://channels/@me/20")))
    );
    assert_eq!(launch_from_line("open"), Some(Launch::default()));
    let link = selixyyap_core::discord::discord_link("https://discord.com/channels/10/11?a b");
    let spaced = launch(None, link.as_deref());
    assert_eq!(launch_from_line(&launch_line(&spaced)), Some(spaced));
    assert_eq!(launch_from_line("open one two three"), None);
    assert_eq!(launch_from_line("close token-1"), None);
}
