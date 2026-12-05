use std::{fs::File, io};

use crate::listen::Listener;

pub enum Start {
    Run(Instance),
    Handed,
}

#[derive(Debug)]
pub enum Refused {
    Running,
    Unknown(io::Error),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    pub token: Option<String>,
    pub link: Option<String>,
}

#[derive(Default)]
pub struct Instance {
    pub(crate) _lock: Option<File>,
    pub(crate) listener: Option<Listener>,
}

impl Instance {
    pub fn listen(&mut self, opened: impl Fn(Launch) + Send + 'static) {
        if let Some(listener) = self.listener.as_mut() {
            listener.listen(opened);
        }
    }
}
