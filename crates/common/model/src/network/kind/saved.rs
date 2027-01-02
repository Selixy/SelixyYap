use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

use super::{
    super::{Messenger, known},
    Network,
};

impl Serialize for Network {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.label())
    }
}

impl<'de> Deserialize<'de> for Network {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let label = String::deserialize(deserializer)?;
        if label == Self::Discord.label() {
            return Ok(Self::Discord);
        }
        known::find(|known| known.label == label)
            .or_else(|| {
                known::register(Messenger {
                    label,
                    ..Messenger::default()
                })
            })
            .ok_or_else(|| D::Error::custom("too many messengers"))
    }
}
