use selixyyap_client::client::Client;
use selixyyap_core::application::{Action, Application};

pub trait Dispatcher {
    fn app(&self) -> &Application;

    fn send(&mut self, action: Action);
}

impl Dispatcher for Client {
    fn app(&self) -> &Application {
        &self.app
    }

    fn send(&mut self, action: Action) {
        self.dispatch(action);
    }
}
