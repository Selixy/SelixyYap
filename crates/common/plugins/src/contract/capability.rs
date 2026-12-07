pub const CONTRACT: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Capability {
    Words,
    Learn,
    Emojis,
}
