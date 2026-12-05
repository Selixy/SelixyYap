use serde::{Deserialize, Serialize};

use crate::network::Network;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Account {
    pub network: Network,
    pub id: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Contact {
    pub id: String,
    pub name: Option<String>,
    pub main: Option<Account>,
    pub accounts: Vec<Account>,
}

impl Contact {
    pub fn networks(&self) -> Vec<Network> {
        let mut networks = Vec::new();
        for account in &self.accounts {
            if !networks.contains(&account.network) {
                networks.push(account.network);
            }
        }
        networks
    }
}

impl Account {
    pub fn new(network: Network, id: impl Into<String>) -> Self {
        Self {
            network,
            id: id.into(),
        }
    }
}
