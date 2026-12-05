mod keyring;
mod memory;

pub use self::{keyring::Keyring, memory::Memory};

use anyhow::Result;

pub trait Vault {
    fn get(&self, name: &str) -> Result<Option<String>>;
    fn set(&self, name: &str, secret: &str) -> Result<()>;
    fn delete(&self, name: &str) -> Result<()>;
}
