use std::{path::PathBuf, sync::Arc};

use super::Messenger;
use crate::Capability;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plugin {
    pub id: Arc<str>,
    pub name: Arc<str>,
    pub description: Arc<str>,
    pub binary: Arc<str>,
    pub capabilities: Vec<Capability>,
    pub messenger: Option<Messenger>,
    pub home: PathBuf,
}
