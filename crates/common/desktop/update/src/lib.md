# `update.rs`

Whether a newer SelixyYap has been released, and how this one was installed.

Settings' About page can look the releases up on GitHub, say what it found
and, when a person presses Update and restart, install it ([`install`]).
The decisions are pure functions of the release list, this build and where
its program sits, so tests cover them without a network. [`check`] is the
one small request when a person turns the check on or presses Check now.

The check is off until it's turned on: SelixyYap makes no request of its own
to GitHub otherwise, and it installs only what a person asked for. See
docs/packaging.md.

## `RELEASES`

Where SelixyYap's releases are listed. Thirty reach the newest stable release
behind a run of nightlies.

## `RELEASES_LIMIT`

The most [`check`] reads of the list of releases: 8 MiB.

## `PAGES`

Where a release's page is, for the browser to open: only this project's.

## `Version`

A SemVer version, as `scripts/set-version` allows them: a core of three
numbers and a dotted prerelease part. Build metadata is dropped, as it
doesn't take part in precedence.

## `Version::parse`

Reads `0.4.0`, `v0.4.0` and `0.5.0-nightly.20261107.12`; anything else
is not a version of SelixyYap's.

## `Asset`

A file on a release.

## `Release`

A published release of SelixyYap.

## `Release::tag`

The tag, such as `v0.4.0`, which Skip remembers.

## `Release::page`

The release's page, where its notes and files are.

## `Release::notes`

What's new, as plain lines ([`notes_of`]). Only the newest stable
release and the newest nightly keep theirs, so the thirty listed don't
stay in memory for hours.

## `parse_releases`

Reads GitHub's list of releases (`GET /repos/{owner}/{repo}/releases`),
leaving out drafts and tags that aren't versions.

## `NOTES_LIMIT`

The longest notes kept, in characters; the release's page has the rest.

## `notes_of`

A release's description as plain lines for About: without the install
instructions, the commit list's folded part, links and the footer, and
with a changelog line's `feat(scope): ` before and ` by @name in <sha>`
after it taken off. Headings of the release's own sections stay as lines.

## `is_commit_kind`

Whether `kind` is a Conventional Commits prefix such as `fix` or `feat(ui)!`.

## `entry`

A changelog entry as the release's page writes it, such as
`fix(ui): keep a link underlined by @name in 0a1b2c3`, without the type,
the scope and the credit.

## `Outcome`

What a look at the releases found.

## `Outcome::UpToDate`

This build is the newest, or newer than any release.

## `Outcome::Available`

A newer release, which the person hasn't skipped.

## `Outcome::Skipped`

A newer release, which the person skipped.

## `Outcome::FromSource`

A build from source says nothing about releases.

## `decide`

Compares `current` with `releases`. Nightlies count only where
`nightlies` is set. A build from source isn't compared: its version is the
release it grew from, so every later release would look like news.

## `Source`

How this copy of SelixyYap was put on the computer, which decides who
updates it.

## `Source::AppImage`

A Linux AppImage, which replaces itself with a newer file.

## `Source::Installer`

Windows' installer, whose newer installer replaces the program.

## `Source::Manager`

A package manager owns the files, and updates them: its name.

## `Source::Other`

A folder the person unpacked, or a build of their own.

## `Source::manager`

The package manager that updates this copy, if one does.

## `classify`

Where the running program came from: `exe` is its path, `appimage` the
`APPIMAGE` environment variable and `flatpak` whether `FLATPAK_ID` is set.
Paths are matched in lower case with `/` for `\`, so one list serves both
systems.

## `source`

[`classify`] for the running program.

## `client`

The client every request here uses: the program's name and version, no
cookies, HTTPS only, and the same process-wide TLS provider the other
connections install. A download that stops for a minute is given up.

## `check`

Asks GitHub for the releases: one request, with no account or identifier
beyond the program's name and version, read up to [`RELEASES_LIMIT`].
