use std::{path::PathBuf, sync::Arc};

use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::{
    chat::{self, Command, Event, Start},
    runtime::{BackgroundRuntime, BackgroundTask},
};

pub struct Backend {
    commands: UnboundedSender<Command>,
    _actor: BackgroundTask<()>,
    _runtime: Arc<BackgroundRuntime>,
}

impl Backend {
    pub fn start(
        runtime: Arc<BackgroundRuntime>,
        root: PathBuf,
        start: Start,
    ) -> (Self, UnboundedReceiver<Event>) {
        let (commands, receiver) = mpsc::unbounded_channel();
        let (sender, events) = mpsc::unbounded_channel();
        let actor = runtime.spawn(chat::run(root, start, receiver, sender));
        (
            Self {
                commands,
                _actor: actor,
                _runtime: runtime,
            },
            events,
        )
    }

    pub fn send(&self, command: Command) -> Result<(), Command> {
        self.commands.send(command).map_err(|error| error.0)
    }
}
