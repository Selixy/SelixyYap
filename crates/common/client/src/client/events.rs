use crate::client::*;

impl Client {
    pub fn server_owner(&self) -> Option<String> {
        self.app
            .state
            .selected
            .as_deref()
            .and_then(|room| self.app.server_owner(room))
    }

    pub fn take_events(&mut self) -> Option<UnboundedReceiver<Event>> {
        self.events.take()
    }

    pub fn take_saved_accounts(&mut self) -> Option<UnboundedReceiver<Event>> {
        self.saved_events.take()
    }

    pub fn dispatch(&mut self, action: Action) {
        let effects = self.app.dispatch(action);
        self.execute(effects);
    }

    pub fn apply(&mut self, event: Event) {
        let effects = self.app.apply(event);
        self.execute(effects);
    }
}
