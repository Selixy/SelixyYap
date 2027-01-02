use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Messenger {
    pub plugin: String,
    pub prefix: String,
    pub label: String,
    pub logo: Option<PathBuf>,
    pub archives: bool,
    pub leaves_groups: bool,
}
