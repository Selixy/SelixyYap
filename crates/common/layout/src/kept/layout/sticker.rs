use selixyyap_core::chat::Sticker;

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct KeptSticker {
    pub id: String,
    pub name: String,
    pub format: u64,
    pub picture: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub uses: u32,
}

fn is_zero(count: &u32) -> bool {
    *count == 0
}

impl KeptSticker {
    pub(crate) fn of(sticker: &Sticker, uses: u32) -> Self {
        Self {
            id: sticker.id.clone(),
            name: sticker.name.clone(),
            format: sticker.format,
            picture: sticker.picture.clone(),
            uses,
        }
    }

    pub(crate) fn is(&self, sticker: &Sticker, uses: u32) -> bool {
        self.uses == uses
            && self.id == sticker.id
            && self.name == sticker.name
            && self.format == sticker.format
            && self.picture == sticker.picture
    }

    pub(crate) fn sticker(&self) -> Sticker {
        Sticker {
            id: self.id.clone(),
            name: self.name.clone(),
            format: self.format,
            picture: self.picture.clone(),
            usable: true,
        }
    }
}
