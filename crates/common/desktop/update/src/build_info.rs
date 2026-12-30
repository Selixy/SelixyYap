use selixyyap_core::i18n::tr;

const SHORT_COMMIT: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Stable,
    Nightly,
    Prerelease,
    Development,
}

impl Channel {
    pub fn label(self) -> &'static str {
        match self {
            Channel::Stable => tr("Stable"),
            Channel::Nightly => tr("Nightly"),
            Channel::Prerelease => tr("Pre-release"),
            Channel::Development => tr("Development build"),
        }
    }

    pub fn tone(self) -> i32 {
        match self {
            Channel::Stable => 0,
            Channel::Nightly | Channel::Prerelease => 1,
            Channel::Development => 2,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BuildInfo<'a> {
    version: &'a str,
    release: bool,
    commit: Option<&'a str>,
    date: Option<&'a str>,
}

impl<'a> BuildInfo<'a> {
    pub fn new(
        version: &'a str,
        release: bool,
        commit: Option<&'a str>,
        date: Option<&'a str>,
    ) -> Self {
        Self {
            version,
            release,
            commit: commit
                .map(str::trim)
                .filter(|commit| !commit.is_empty())
                .map(|commit| commit.get(..SHORT_COMMIT).unwrap_or(commit)),
            date: date.map(str::trim).filter(|date| !date.is_empty()),
        }
    }

    pub fn version(&self) -> &str {
        self.version
    }

    pub fn channel(&self) -> Channel {
        if self.version.contains("-nightly.") {
            Channel::Nightly
        } else if !self.release {
            Channel::Development
        } else if self.version.contains('-') {
            Channel::Prerelease
        } else {
            Channel::Stable
        }
    }

    pub fn headline(&self) -> String {
        match (self.channel(), self.commit) {
            (Channel::Development, Some(commit)) => format!("SelixyYap {commit}"),
            (Channel::Development, None) => "SelixyYap".into(),
            _ => format!("SelixyYap v{}", self.version),
        }
    }

    pub fn details(&self) -> String {
        let commit = self
            .commit
            .filter(|_| self.channel() != Channel::Development);
        [commit, self.date]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn summary(&self) -> String {
        let version = format!("SelixyYap v{}", self.version);
        [
            Some(version.as_str()),
            Some(self.channel().label()),
            self.commit,
            self.date,
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build<'a>(
        version: &'a str,
        release: bool,
        commit: Option<&'a str>,
        date: Option<&'a str>,
    ) -> BuildInfo<'a> {
        BuildInfo::new(version, release, commit, date)
    }

    const COMMIT_FULL: &str = "59391f96a1b2c3d4e5f60718293a4b5c6d7e8f90";

    #[test]
    fn a_release_without_a_prerelease_part_is_stable() {
        let info = build("0.4.0", true, Some(COMMIT_FULL), Some("2026-11-07"));
        assert_eq!(info.channel(), Channel::Stable);
        assert_eq!(info.headline(), "SelixyYap v0.4.0");
        assert_eq!(info.channel().label(), "Stable");
        assert_eq!(info.details(), "59391f96 · 2026-11-07");
        assert_eq!(
            info.summary(),
            "SelixyYap v0.4.0 · Stable · 59391f96 · 2026-11-07"
        );
    }

    #[test]
    fn a_nightly_names_itself_in_its_version() {
        let info = build(
            "0.4.0-nightly.20261107.12",
            true,
            Some(COMMIT_FULL),
            Some("2026-11-07"),
        );
        assert_eq!(info.channel(), Channel::Nightly);
        assert_eq!(info.headline(), "SelixyYap v0.4.0-nightly.20261107.12");
        assert_eq!(info.details(), "59391f96 · 2026-11-07");
        assert_eq!(
            info.summary(),
            "SelixyYap v0.4.0-nightly.20261107.12 · Nightly · 59391f96 · 2026-11-07"
        );
    }

    #[test]
    fn a_nightly_is_one_even_if_the_release_flag_was_lost() {
        let info = build("0.4.0-nightly.20261107.12", false, None, None);
        assert_eq!(info.channel(), Channel::Nightly);
    }

    #[test]
    fn another_prerelease_is_a_prerelease() {
        let info = build("0.5.0-rc.1", true, None, None);
        assert_eq!(info.channel(), Channel::Prerelease);
        assert_eq!(info.channel().label(), "Pre-release");
        assert_eq!(info.channel().tone(), 1);
    }

    #[test]
    fn a_build_outside_the_release_packaging_is_a_development_build() {
        let info = build("0.4.0", false, Some(COMMIT_FULL), Some("2026-11-09"));
        assert_eq!(info.channel(), Channel::Development);
        assert_eq!(info.channel().label(), "Development build");
        assert_eq!(info.channel().tone(), 2);
        assert_eq!(info.headline(), "SelixyYap 59391f96");
        assert_eq!(info.details(), "2026-11-09");
        assert_eq!(
            info.summary(),
            "SelixyYap v0.4.0 · Development build · 59391f96 · 2026-11-09"
        );
    }

    #[test]
    fn a_build_that_knows_no_commit_leaves_it_out() {
        let development = build("0.4.0", false, None, None);
        assert_eq!(development.headline(), "SelixyYap");
        assert_eq!(development.details(), "");
        assert_eq!(development.summary(), "SelixyYap v0.4.0 · Development build");
        let release = build("0.4.0", true, None, Some("2026-11-07"));
        assert_eq!(release.details(), "2026-11-07");
        assert_eq!(release.summary(), "SelixyYap v0.4.0 · Stable · 2026-11-07");
    }

    #[test]
    fn a_commit_is_shortened_without_breaking_a_character() {
        assert_eq!(build("1.0.0", true, Some("abc"), None).commit, Some("abc"));
        assert_eq!(build("1.0.0", true, Some("  "), None).commit, None);
        assert_eq!(
            build("1.0.0", true, Some("0123456789\n"), None).commit,
            Some("01234567")
        );
        assert!(build("1.0.0", true, Some("ééééé"), None).commit.is_some());
    }
}
