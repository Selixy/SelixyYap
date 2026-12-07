pub use selixyyap_plugins::Kept;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Animate {
    #[default]
    Focused,
    Always,
    Never,
}
