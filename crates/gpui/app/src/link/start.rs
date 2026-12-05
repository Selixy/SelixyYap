use std::{path::PathBuf, sync::Arc};

use selixyyap_client::client::Client;
use selixyyap_core::{application::Action, chat::can_restore, runtime::BackgroundRuntime};
use selixyyap_desktop_policy::starts_hidden;
use selixyyap_instance::Instance;

use super::{
    Arguments,
    folder::{hold, preview_folder},
    register,
};

pub struct Launched {
    pub client: Client,
    pub instance: Option<Instance>,
    pub background: bool,
    pub link: Option<String>,
}

pub fn start(arguments: Arguments) -> anyhow::Result<Option<Launched>> {
    selixyyap_core::init_tls()?;
    let runtime = Arc::new(BackgroundRuntime::new()?);
    if arguments.preview {
        return preview(runtime, arguments.folder).map(Some);
    }
    let root = match arguments.folder {
        Some(folder) => folder,
        None => selixyyap_core::default_directory()?,
    };
    let (background, link) = (arguments.background, arguments.link);
    Ok(hold(&root, background, link.as_deref())
        .map(|instance| account(runtime, root, instance, background, link)))
}

fn preview(runtime: Arc<BackgroundRuntime>, folder: Option<PathBuf>) -> anyhow::Result<Launched> {
    let root = match folder {
        Some(folder) => folder,
        None => preview_folder()?,
    };
    selixyyap_gpui_session::apply_language(&root);
    let mut client = Client::new(runtime, root);
    client.dispatch(Action::Preview);
    Ok(Launched {
        client,
        instance: None,
        background: false,
        link: None,
    })
}

fn account(
    runtime: Arc<BackgroundRuntime>,
    root: PathBuf,
    instance: Instance,
    background: bool,
    link: Option<String>,
) -> Launched {
    register::refresh(&root);
    selixyyap_core::keep_discord_files(&root);
    let restore = can_restore(&root);
    let mut client = Client::new(runtime, root);
    if restore {
        client.dispatch(Action::Restore);
    }
    Launched {
        client,
        instance: Some(instance),
        background: starts_hidden(background, false, restore, link.is_some()),
        link,
    }
}
