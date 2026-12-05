use selixyyap_desktop_update::build_info::BuildInfo;

pub fn current() -> BuildInfo<'static> {
    BuildInfo::new(
        env!("CARGO_PKG_VERSION"),
        option_env!("SELIXYYAP_BUILD_RELEASE").is_some(),
        option_env!("SELIXYYAP_BUILD_COMMIT"),
        option_env!("SELIXYYAP_BUILD_DATE"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_build_describes_itself() {
        let info = current();
        assert!(info.summary().starts_with("SelixyYap v"));
        assert!(info.summary().contains(info.channel().label()));
    }
}
