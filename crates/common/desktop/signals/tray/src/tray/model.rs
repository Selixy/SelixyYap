#[cfg(target_os = "linux")]
pub(crate) static TOKEN: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn take_activation_token() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        TOKEN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Open,
    Disconnect,
    Quit,
    Available,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub unread: bool,
    pub call: bool,
}

pub type Chosen = std::sync::Arc<dyn Fn(Choice) + Send + Sync>;
