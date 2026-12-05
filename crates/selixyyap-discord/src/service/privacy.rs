use anyhow::Result;

use super::Discord;
use crate::display_settings::Part;
use crate::privacy::{self, Change};

impl Discord {
    pub async fn change_privacy(&self, change: &Change) -> Result<()> {
        if privacy::in_text(change) {
            let change = change.clone();
            return self
                .change_part(Part::TextAndImages, move |text| {
                    privacy::rewrite(text, &change)
                })
                .await;
        }
        let current = self.api.user_settings().await?;
        self.api
            .set_user_settings(&privacy::write(&current, change))
            .await
    }
}
