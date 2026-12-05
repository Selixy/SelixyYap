# `build_info.rs`

Which build of SelixyYap this is: its version, its channel, and the commit
it was built from. Settings shows it under the sections, and
`selixyyap --version` prints it, so a report says at once whether it comes
from a stable release, a nightly or a build from source.

The channel follows from how the build was made, not from a guess at its
version: Cargo.toml's version is a stable release's only after
`scripts/set-version`, so a checkout's would read as one. The release
packaging (`scripts/build-windows`, `nix/package.nix`'s release build and
the Arch PKGBUILD) sets `SELIXYYAP_RELEASE`, and `build.rs` passes that on;
every other build is a development build. A nightly's version names it.

## `SHORT_COMMIT`

How many characters of a commit's hash SelixyYap shows.

## `Channel::Stable`

A release with no prerelease part in its version.

## `Channel::Nightly`

A build of `main` that the Nightly workflow published.

## `Channel::Prerelease`

Any other release with a prerelease part, such as `0.5.0-rc.1`.

## `Channel::Development`

A build from a checkout, such as `cargo run`.

## `Channel::tone`

How loud the window draws the label: 0 for a release, 1 for a
prerelease, 2 for a development build.

## `current`

This build's own.

## `BuildInfo::headline`

The first line: a release's version, as its tag names it, or a
development build's commit, which says more than the version of the
release it grew from.

## `BuildInfo::details`

What follows the channel's label on the second line: the commit, which
the first line has already given for a development build, and the day
it was made.

## `BuildInfo::summary`

Everything on one line, for a bug report and `--version`.
