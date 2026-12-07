use anyhow::Result;

use super::Discord;

impl Discord {
    pub async fn email_settings(&self) -> Result<Vec<(String, bool)>> {
        self.api.email_settings().await
    }

    pub async fn set_email_settings(
        &self,
        changes: &[(String, bool)],
    ) -> Result<Vec<(String, bool)>> {
        self.api.set_email_settings(changes).await
    }
}
