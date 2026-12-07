use selixyyap_core::{chat::Friend, clock::profile_day};

pub fn friends_since(friends: &[Friend], user: &str) -> Option<String> {
    friends
        .iter()
        .find(|friend| friend.id == user)
        .and_then(|friend| friend.since)
        .map(|since| profile_day(since / 1000))
}

#[cfg(test)]
mod tests {
    use selixyyap_core::{chat::Friend, clock::profile_day};

    use super::friends_since;

    #[test]
    fn only_a_friend_with_a_date_says_since_when() {
        let friend = |id: &str, since| Friend {
            id: id.to_owned(),
            name: String::new(),
            username: None,
            nickname: None,
            avatar: None,
            decoration: None,
            presence: None,
            activity: None,
            activities: Default::default(),
            since,
            style: None,
            tag: None,
        };
        let friends = [friend("1", Some(1_782_820_800_000)), friend("2", None)];
        assert_eq!(
            friends_since(&friends, "1"),
            Some(profile_day(1_782_820_800))
        );
        assert_eq!(friends_since(&friends, "2"), None);
        assert_eq!(friends_since(&friends, "3"), None);
    }
}
