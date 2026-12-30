# install

Downloads a release and puts it in place of the running program, when a
person clicks the title bar's update icon.

Only two installs replace themselves, because only they own their files:

- **A Linux AppImage** is one file the person can write to. The release's
  AppImage is downloaded next to it, into a folder of its own made for
  this download alone, checked against the release's
  `SHA256SUMS.txt` once that file's signature is ([`super::signature`]),
  hashed again as it lies on disk, started once with `--smoke-test` to see
  that it runs on this computer, and renamed over the old file, which is
  atomic on one filesystem. The running copy keeps working from the file it has open.
- **Windows' installer** put the program in a folder with its uninstaller
  beside it. The release's installer is downloaded to a folder of its own
  in the temporary folder and checked; after SelixyYap has quit, a hidden `cmd` runs it silently,
  waits, and starts the program again, as a silent Inno Setup run starts
  nothing itself.

Every other copy (a package manager's, Flatpak, a portable ZIP, a build from
source) is left alone, with the reason. A release file is streamed to disk in
chunks, no larger than the release says it is, hashed as it arrives, and used only when its SHA-256 matches the sum
the release published and signed; a failure at any step leaves the old program
running and the downloaded file removed.

## `Target`

What an update will replace, and with which of the release's files.

## `Target::AppImage`

The AppImage at this path.

## `Target::Installer`

The installed program at this path.

## `Target::folder`

Where the download's own folder is made: beside the AppImage, so the
rename stays on one filesystem; the temporary folder for the installer.

## `Target::workspace`

The download's own folder in [`Target::folder`], named after
[`WORKSPACE`], the process and the time, so another program can't guess
it ahead.

## `WORKSPACE`

How a download's own folder is named before what makes it unique.

## `MOST`

The most an update downloads, whatever the release says: 1 GiB.

## `bound`

How many bytes a release file the release says is `size` bytes may be: an
eighth more and 1 MiB, up to [`MOST`]; [`MOST`] when the release gives no
size.

## `create_private`

Makes the download's folder and the file in it, both new and only for the
person (`0700` on Unix); either already there is an error, so nothing
another program put there is written to or run. A file name that is a path
isn't used.

## `FLAVOUR`

What this build's release files are named with after the version:
nothing for the release. An update installs its own flavour's file and
never another's.

## `FLAVOURS`

Every flavour's suffix but the release's, which has none.

## `of_flavour`

Whether a release file `name` is `flavour`'s file for this platform,
whose names end in `platform`: `SelixyYap-0.5.0-x86_64.AppImage` is the
release's and `SelixyYap-0.5.0-full-preview-x86_64.AppImage` the full
preview's, though both end the same.

## `target_for`

The release's file for this install, of this build's `flavour`. The
reason it has none is logged.

## `target`

[`target_for`] for the running program.

## `writable`

Whether a file can be made in `folder`.

## `sums_of`

The sums the release published for its files.

## `signature_of`

The signature of the release's sums.

## `UNSIGNED`

Why a release without a signature isn't installed.

## `parse_sums`

Reads `sha256sum`'s output: a hash, then the file's name, which a `*`
marks as read in binary mode.

## `Stage`

Where an update has got to, for a progress line.

## `Progress`

Progress the update task writes and a window can read on a timer, so no event
loop call comes from the download.

## `Progress::read`

The stage now, and how much of the download is done (0 to 1), or
nothing when it isn't known.

## `read_limited`

Reads a response whole, stopping with `too_large` once it is over `limit`
bytes, as soon as its length says so or as its chunks arrive.

## `fetch_small`

Reads a small file of the release's, the sums or their signature, whole;
one over `limit` bytes isn't the release's.

## `download`

Downloads `url` into the new `file` a chunk at a time, hashing as it goes,
and stops once it is over [`bound`] of the size the release gave; returns
the SHA-256 as lower-case hex.

## `hash_file`

The SHA-256 of a file as it lies on disk, as lower-case hex: the AppImage
is hashed again just before it runs.

## `hex`

Bytes as lower-case hexadecimal.

## `smoke_test`

Runs the downloaded AppImage's `--smoke-test` to see that it starts here,
giving up after a minute.

## `Prepared`

What [`prepare`] left ready, for the program to finish once it has quit.

## `Prepared::AppImage`

The new AppImage is checked and waiting beside the one it will replace.

## `Prepared::Installer`

The installer is checked and waiting; running it replaces the program.

## `prepare`

Downloads `target`'s file, checks it against the release's sums, and gets
it ready: an AppImage is tested and made `0755`; it or the installer waits in
the download's folder, which a failure removes.

## `windows_command`

The command line `cmd` runs on Windows: the installer, silent and waited
for, then the program again with the arguments it was started with (the
data folder it used, say), then the installer's file removed. `None` when a
path or argument holds a character `cmd` would read as more than a name
(`"` can't be in a Windows path; `%` would expand a variable).

## `run_installer`

Runs the installer once SelixyYap has quit, then starts the program again.
The caller returns right after, so the files can be replaced.

Only Windows has an installer to run.

## `tests::serve`

A small HTTP server on this computer that answers each request from `files`.

## `tests::INSTALLER_FOLDER`

The installer's download folder is shared, so the tests that use it
take turns.

## `tests::signed`

`testdata/NAME.minisig`, which `testdata/sign` made for what a test
serves as the sums.

## `tests::a_release_without_its_own_signature_is_not_downloaded`

A signature that is good, but the nightly key's on a stable release, or
that isn't there, stops the update before the download.

## `tests::served_release`

A release whose AppImage and sums are served from `base`.

## `finish.rs`

`Prepared::finish` puts the update in place and has the new program start once
this one has quit; the caller quits right after. `Prepared::discard` removes a
download nobody installed. `fetch` prepares a release with a client of its own,
after removing the download folders a crash left behind more than a day ago.

## `relaunch.rs`

A shell waits for this process to end, then starts the new AppImage, without
the variables of the old one's mount. `kept_arguments` hands it only the data
folder: the click came from the window, so it doesn't start in the background.
