use selixyyap_model::chat::{GuildSettings, ServerSettingsChange};

pub const HIGHEST_VERIFICATION: u8 = 4;
pub const FILTER_ALL: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafetyChoice {
    Verification(u8),
    ContentFilter(u8),
    RequireMfa(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MfaRule {
    May,
    OwnerWithoutMfa,
    NotOwner,
}

#[derive(Clone, Debug)]
pub struct SafetyPage {
    pub settings: GuildSettings,
    pub choosing: Option<SafetyChoice>,
}

impl SafetyPage {
    pub(super) fn new(settings: GuildSettings) -> Self {
        Self {
            settings,
            choosing: None,
        }
    }

    pub fn community(&self) -> bool {
        self.settings.has("COMMUNITY")
    }

    pub fn verification(&self) -> u8 {
        match self.choosing {
            Some(SafetyChoice::Verification(level)) => level,
            _ => self.settings.verification_level,
        }
    }

    pub fn content_filter(&self) -> u8 {
        match self.choosing {
            Some(SafetyChoice::ContentFilter(level)) => level,
            _ => self.settings.explicit_content_filter,
        }
    }

    pub fn requires_mfa(&self) -> bool {
        match self.choosing {
            Some(SafetyChoice::RequireMfa(on)) => on,
            _ => self.settings.mfa_level == 1,
        }
    }

    pub fn offers_verification(&self, level: u8) -> bool {
        level <= HIGHEST_VERIFICATION && (level > 0 || !self.community())
    }

    pub fn offers_filter(&self, level: u8) -> bool {
        level <= FILTER_ALL && (level == FILTER_ALL || !self.community())
    }

    pub fn mfa_lock(&self, rule: MfaRule) -> Option<&'static str> {
        if self.settings.mfa_level == 1 && self.settings.has("DISCOVERABLE") {
            return Some("2FA is required while this server is in Server Discovery");
        }
        match rule {
            MfaRule::May => None,
            MfaRule::OwnerWithoutMfa => {
                Some("To change this setting, first enable 2FA on your account.")
            }
            MfaRule::NotOwner => Some(
                "This setting can only be changed by a server owner with 2FA enabled on their account.",
            ),
        }
    }

    pub(super) fn choose(
        &self,
        choice: SafetyChoice,
        rule: MfaRule,
    ) -> Option<ServerSettingsChange> {
        let settings = &self.settings;
        let guild = |verification_level, explicit_content_filter| ServerSettingsChange::Guild {
            system_channel: None,
            system_flags: None,
            default_notifications: None,
            afk_channel: None,
            afk_timeout: None,
            banner: None,
            splash: None,
            progress_bar: None,
            verification_level,
            explicit_content_filter,
        };
        match choice {
            SafetyChoice::Verification(level)
                if self.offers_verification(level) && level != settings.verification_level =>
            {
                Some(guild(Some(level), None))
            }
            SafetyChoice::ContentFilter(level)
                if self.offers_filter(level) && level != settings.explicit_content_filter =>
            {
                Some(guild(None, Some(level)))
            }
            SafetyChoice::RequireMfa(on)
                if self.mfa_lock(rule).is_none() && on != (settings.mfa_level == 1) =>
            {
                Some(ServerSettingsChange::MfaLevel(u8::from(on)))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_community_server_keeps_its_lowest_choices_out_of_reach() {
        let mut page = SafetyPage::new(GuildSettings {
            verification_level: 1,
            ..Default::default()
        });
        assert!(page.offers_verification(0) && page.offers_filter(0));
        page.settings.features = vec!["COMMUNITY".into()];
        assert!(!page.offers_verification(0) && page.offers_verification(4));
        assert!(!page.offers_filter(1) && page.offers_filter(2));
        assert!(
            page.choose(SafetyChoice::Verification(0), MfaRule::May)
                .is_none()
        );
        assert!(matches!(
            page.choose(SafetyChoice::Verification(3), MfaRule::May),
            Some(ServerSettingsChange::Guild {
                verification_level: Some(3),
                explicit_content_filter: None,
                ..
            })
        ));
    }

    #[test]
    fn only_an_owner_with_2fa_changes_whether_moderators_need_it() {
        let mut page = SafetyPage::new(GuildSettings::default());
        let on = SafetyChoice::RequireMfa(true);
        assert!(page.choose(on, MfaRule::NotOwner).is_none());
        assert!(page.choose(on, MfaRule::OwnerWithoutMfa).is_none());
        assert!(matches!(
            page.choose(on, MfaRule::May),
            Some(ServerSettingsChange::MfaLevel(1))
        ));
        page.settings.mfa_level = 1;
        page.settings.features = vec!["DISCOVERABLE".into()];
        assert_eq!(
            page.mfa_lock(MfaRule::May),
            Some("2FA is required while this server is in Server Discovery")
        );
    }
}
