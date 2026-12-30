use selixyyap_desktop_update::{
    Outcome, Release, Version,
    build_info::BuildInfo,
    check, decide,
    install::{Target, target},
    source,
};

pub(super) enum Found {
    Nothing,
    Update {
        release: Box<Release>,
        target: Target,
    },
    Page {
        page: String,
    },
}

pub(super) async fn find(
    build: BuildInfo<'static>,
    nightlies: bool,
    skipped: Option<String>,
) -> Result<Found, String> {
    let Some(current) = Version::parse(build.version()) else {
        return Ok(Found::Nothing);
    };
    let releases = check().await?;
    let outcome = decide(
        &releases,
        &current,
        build.channel(),
        nightlies,
        skipped.as_deref(),
    );
    let Outcome::Available(release) = outcome else {
        return Ok(Found::Nothing);
    };
    if source().manager().is_some() {
        return Ok(Found::Nothing);
    }
    Ok(match target(&release) {
        Ok(target) => Found::Update {
            release: Box::new(release),
            target,
        },
        Err(reason) => {
            tracing::info!(reason, "a newer SelixyYap has to be installed by hand");
            Found::Page { page: release.page }
        }
    })
}
