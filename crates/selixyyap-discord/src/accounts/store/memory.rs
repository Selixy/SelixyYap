use std::{collections::HashMap, sync::Mutex};

use anyhow::Result;

use super::Vault;

#[derive(Default)]
pub struct Memory {
    secrets: Mutex<HashMap<String, String>>,
}

impl Memory {
    fn secrets(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.secrets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Vault for Memory {
    fn get(&self, name: &str) -> Result<Option<String>> {
        Ok(self.secrets().get(name).cloned())
    }

    fn set(&self, name: &str, secret: &str) -> Result<()> {
        self.secrets().insert(name.to_owned(), secret.to_owned());
        Ok(())
    }

    fn delete(&self, name: &str) -> Result<()> {
        self.secrets().remove(name);
        Ok(())
    }
}
