# `build.rs` (racine)

Gives the Windows executable its icon: compiles packaging/windows/selixyyap.rc
with the available resource compiler and links the result. Tells the
program which build it is.

## `build_info`

Hands src/build_info.rs the commit and its date, and whether this is a
release build. Nix's sandbox has no Git, so nix/package.nix gives the
first two in `SELIXYYAP_COMMIT` and `SELIXYYAP_COMMIT_DATE`; a build in a
checkout asks Git. Without either, the build names no commit. Only a
release's packaging sets `SELIXYYAP_RELEASE`: every other build, such as
`cargo run`, is a development build.

## `git`

What `git` prints for `arguments`, when it runs here and succeeds.
