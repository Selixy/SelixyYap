// The account's own display name style, as the cosmetics settings let it show.

use super::*;
use selixyyap_model::chat::NameStyle;

impl AppState {
    pub fn account_style(&self) -> Option<&NameStyle> {
        self.cosmetics.style(
            self.account_profile
                .as_ref()
                .and_then(|profile| profile.style.as_deref()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use selixyyap_model::chat::Profile;

    #[test]
    fn the_account_style_comes_from_its_profile_unless_name_styles_are_off() {
        let style = NameStyle::new(13, 8, &[0xe9a9d5]);
        let mut state = AppState {
            account_profile: Some(Arc::new(Profile {
                style: Some(Arc::new(style)),
                ..Profile::default()
            })),
            ..AppState::default()
        };
        assert_eq!(state.account_style(), Some(&style));
        state.cosmetics.name_styles = false;
        assert_eq!(state.account_style(), None);
    }
}
