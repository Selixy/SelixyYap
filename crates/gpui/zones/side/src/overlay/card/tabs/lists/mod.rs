mod friends;
mod row;
mod servers;

use std::{collections::HashMap, sync::Arc};

use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::Cosmetics,
    chat::Friend,
};

pub use friends::friends;
pub use servers::servers;

pub type Known<'a> = (
    &'a ChatContext,
    Cosmetics,
    &'a [Friend],
    &'a HashMap<String, (Arc<str>, bool)>,
);
