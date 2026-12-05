use std::path::PathBuf;

use anyhow::bail;
use selixyyap_core::discord::discord_link;
use selixyyap_desktop_launch::{flag_argument, handed_link, link_arguments};

const PREVIEW: &str = "--preview";
const DATA_DIR: &str = "--data-dir";
const BACKGROUND: &str = "--background";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Arguments {
    pub preview: bool,
    pub folder: Option<PathBuf>,
    pub background: bool,
    pub link: Option<String>,
}

impl Arguments {
    pub fn read(given: &[String]) -> anyhow::Result<Self> {
        let mut given = given.to_vec();
        let link = link_of(&mut given)?;
        let background = flag_argument(&mut given, BACKGROUND);
        let (preview, rest) = match given.as_slice() {
            [first, rest @ ..] if first == PREVIEW => (true, rest),
            rest => (false, rest),
        };
        let folder = match rest {
            [] => None,
            [option, path] if option == DATA_DIR => Some(PathBuf::from(path)),
            _ => bail!("usage: selixyyap [--preview] [--data-dir PATH] [--background] [LINK]"),
        };
        Ok(Self {
            preview,
            folder,
            background,
            link,
        })
    }
}

fn link_of(given: &mut Vec<String>) -> anyhow::Result<Option<String>> {
    let handed = handed_link(given).unwrap_or_else(|refused| {
        tracing::warn!(
            refused,
            "a handed link came as several arguments; starting without it"
        );
        None
    });
    let mut links: Vec<String> = handed.into_iter().collect();
    links.extend(link_arguments(given, discord_link));
    if links.len() > 1 {
        bail!("specify one Discord link");
    }
    Ok(links.pop().and_then(|link| {
        let written = discord_link(&link);
        if written.is_none() {
            tracing::info!(
                "SelixyYap has no place for the link it was handed; starting without it"
            );
        }
        written
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_discord_web_link_is_taken_out_and_written_as_one_word() {
        let given = ["https://discord.com/channels/10/11?a b".to_owned()];
        let read = Arguments::read(&given).unwrap();
        assert_eq!(
            read.link.as_deref(),
            Some("https://discord.com/channels/10/11?a%20b")
        );
        assert_eq!(read.folder, None);
    }
}
