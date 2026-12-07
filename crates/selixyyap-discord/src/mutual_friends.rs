use serde_json::Value;

use crate::{profile::MutualFriend, ready};

pub(crate) fn mutual_friends(value: &Value) -> Vec<MutualFriend> {
    let mut friends: Vec<&Value> = value.as_array().into_iter().flatten().collect();
    friends.sort_by_cached_key(|friend| friend["username"].as_str().map(str::to_lowercase));
    friends
        .into_iter()
        .filter_map(|friend| {
            let id = friend["id"].as_str()?;
            Some(MutualFriend {
                id: id.to_owned(),
                name: ready::display_name(friend)?.to_owned(),
                avatar: ready::avatar(id, friend["avatar"].as_str()),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::mutual_friends;

    #[test]
    fn lists_friends_by_username_as_discord_does() {
        let friends = mutual_friends(&serde_json::json!([
            {"id": "1", "username": "zoe", "global_name": "Anna"},
            {"id": "2", "username": "Bob", "global_name": "Zed"},
            {"id": "3", "username": "amy", "global_name": "Mia"},
        ]));
        let names: Vec<&str> = friends.iter().map(|friend| friend.name.as_str()).collect();
        assert_eq!(names, ["Mia", "Zed", "Anna"]);
    }
}
