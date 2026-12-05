# `signature.rs`

Checks a release's `SHA256SUMS.txt` against the minisign signature
published beside it, `SHA256SUMS.txt.minisig`, before any of its sums is
trusted.

Two kinds of key sign releases, and each is accepted only for its own kind:
the stable keys, kept off GitHub on the maintainer's machine, for every
version that isn't a nightly; the nightly key, which the Nightly workflow
holds, for nightlies only. Someone with the nightly key can reach only the
people who chose nightlies. The signature's trusted comment names the
release's tag, so a signed file can't be passed off as another release's,
an older one say. See docs/packaging.md.

## `FILE`

The signature's name on a release.

## `LIMIT`

The largest signature read; minisign's are about 300 bytes.

## `Keys`

The keys of the two kinds of release, as `minisign -G` writes them.

## `Keys::stable`

For stable releases and every prerelease but a nightly.

## `KEYS`

The keys built in. The stable list has the key in use and a backup kept
apart from it, for when the first is lost.

The tests' own keys, which `testdata/sign` signs with.

## `comment`

The trusted comment a signature of `tag`'s sums carries.

## `verify`

Whether `signature` is one of `keys` for `release`'s kind over `sums`, with
the release's own tag in its trusted comment. The reason it isn't is what
About shows.

## `tests::the_built_in_keys_are_keys_and_the_kinds_share_none`

The keys a release build carries, which the tests above don't use.
