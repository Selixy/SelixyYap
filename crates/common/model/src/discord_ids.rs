pub const PREFIX: &str = "discord:";

pub const DM_GUILD: &str = "@me";

pub fn server_id(guild: &str) -> String {
    format!("{PREFIX}{guild}")
}

pub fn room_id(guild: &str, channel: &str) -> String {
    format!("{PREFIX}{guild}:{channel}")
}

pub fn sender_id(user: &str) -> String {
    format!("{PREFIX}{user}")
}

pub fn item_order(item: &str) -> Option<u64> {
    item.strip_prefix("d:")?.parse().ok()
}
