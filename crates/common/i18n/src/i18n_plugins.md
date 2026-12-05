# `i18n_plugins.rs`

The translations a plugin ships in its own folder, read when the plugins
start and when one is added or switched on:
`<data>/plugins/<plugin>/lang/<code>/LC_MESSAGES/*.po`. A plugin
names its texts itself, and a language without one reads English.

## `ROOT`

The data folder the plugins are read from, as the last `load` gave it.

## `TEXTS`

Each language code's texts, from every plugin's files. Loaded texts are
leaked: they are few and they must be `&'static str` like the built-in ones.

## `load`

Reads every plugin's translation files under `root`, replacing what was read.

## `reload`

Reads the plugins' files again, from the folder the last `load` gave; the
language changed. Nothing when no plugins were loaded yet.

## `text`

The text a plugin gave `id` in the language `code`, if it gave one.
