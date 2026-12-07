#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerTemplate {
    pub code: String,
    pub name: String,
    pub description: String,
    pub dirty: bool,
    pub updated: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplateAction {
    Create { name: String, description: String },
    Sync(String),
    Delete(String),
}
