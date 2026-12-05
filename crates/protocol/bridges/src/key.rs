use anyhow::{Result, anyhow};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use keyring::Entry;

const SERVICE: &str = "dev.selixy.SelixyYap";
const ACCOUNT: &str = "bridges-key";

pub type Key = [u8; 32];

pub fn load() -> Result<Key> {
    let entry = Entry::new(SERVICE, ACCOUNT)
        .map_err(|_| anyhow!("could not access the OS credential store"))?;
    match entry.get_password() {
        Ok(text) => {
            if let Some(key) = decode(&text) {
                return Ok(key);
            }
        }
        Err(keyring::Error::NoEntry) => {}
        Err(_) => return Err(anyhow!("could not read the key from the OS credential store")),
    }
    let key: Key = rand::random();
    entry
        .set_password(&STANDARD.encode(key))
        .map_err(|_| anyhow!("could not save the key in the OS credential store"))?;
    Ok(key)
}

pub fn forget() {
    if let Ok(entry) = Entry::new(SERVICE, ACCOUNT) {
        let _ = entry.delete_credential();
    }
}

fn decode(text: &str) -> Option<Key> {
    STANDARD.decode(text).ok()?.try_into().ok()
}
