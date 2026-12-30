use super::*;

impl Application {
    pub(super) fn logout(&mut self) -> Vec<Effect> {
        if self.state.busy || self.state.sending.is_some() {
            return vec![];
        }
        if self.state.preview {
            self.reset();
            vec![]
        } else if self.state.account.is_some() {
            self.state.busy = true;
            self.state.notice = Some(crate::notice::said("notice.signing_out", &[]));
            vec![Effect::Backend(Command::Logout)]
        } else {
            vec![]
        }
    }

    pub fn backend_failed(&mut self, command: &Command) {
        match command {
            Command::Discord(DiscordCommand::Pictures(_) | DiscordCommand::CancelPictures(_))
            | Command::Bridge(selixyyap_model::bridges::BridgeCommand::Pictures(_)) => {
                return;
            }
            Command::Voice(_) => {
                self.state.voice.error = Some("Voice is unavailable. Reconnect and retry.".into());
                return;
            }
            Command::Send { room, .. } | Command::Edit { room, .. } => {
                if self.state.sending.as_ref() == Some(room) {
                    self.state.sending = None;
                }
            }
            Command::Earlier(room) => {
                if self.state.selected.as_ref() == Some(room) {
                    self.state.loading_history = false;
                    self.state.history_failed = true;
                }
            }
            Command::StartDm { .. } => {
                if let Some(new_dm) = &mut self.state.new_dm {
                    new_dm.starting = false;
                }
                self.starting_dm = false;
            }
            Command::Logout => {
                self.state.busy = false;
            }
            _ => {}
        }
        self.stop_waiting();
        self.state.online = false;
        self.state.notice = Some(crate::notice::said(STOPPED, &[]));
    }

    fn stop_waiting(&mut self) {
        if let Some(dialog) = self
            .state
            .add_friend
            .as_mut()
            .filter(|dialog| dialog.sending)
        {
            dialog.sending = false;
            dialog.outcome = Some(Err(crate::notice::said(STOPPED, &[])));
        }
        if let Some(editor) = self
            .state
            .status_editor
            .as_mut()
            .filter(|editor| editor.saving)
        {
            editor.saving = false;
            editor.error = Some(crate::notice::said(STOPPED, &[]));
        }
        let views = [&mut self.state.profile, &mut self.state.panel_profile];
        for view in views
            .into_iter()
            .flatten()
            .filter(|view| view.loading)
            .map(Arc::make_mut)
        {
            view.loading = false;
            view.note = Some("Discord didn't share the rest of this profile.".into());
        }
    }

    pub fn stopped(&mut self) {
        let was_busy = self.state.busy;
        self.state.busy = false;
        self.state.online = false;
        self.state.sending = None;
        self.state.loading_history = false;
        self.stop_waiting();
        if self.state.account.is_some() && (self.state.notice.is_none() || was_busy) {
            self.state.notice = Some(crate::notice::said(STOPPED, &[]));
        }
    }

    pub(super) fn reset(&mut self) {
        let selection_version = self.state.selection_version.wrapping_add(1);
        let reset_version = self.state.reset_version.wrapping_add(1);
        let people_changes = self.state.people_changes.wrapping_add(1);
        let reaction_uses = std::mem::take(&mut self.reaction_uses);
        let pinned = std::mem::take(&mut self.state.pinned);
        let drafts = std::mem::take(&mut self.state.drafts);
        *self = Self::default();
        self.reaction_uses = reaction_uses;
        self.state.pinned = pinned;
        self.state.drafts = drafts;
        self.state.selection_version = selection_version;
        self.state.reset_version = reset_version;
        self.state.people_changes = people_changes;
    }
}
