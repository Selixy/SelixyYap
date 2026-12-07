# `i18n_plugins.rs`

The translations a plugin ships in its own folder, read at start and
when a plugin is added or switched, for the plugins that are on only:
`<data>/plugins/<plugin>/lang/<code>/LC_MESSAGES/*.po`. A plugin
names its texts itself, and a language without one reads English.

## `FOLDERS`

The `lang/` folders of the plugins that are on, as the last `load` gave them.

## `TEXTS`

Each language code's texts, from those files. Loaded texts are
leaked: they are few and they must be `&'static str` like the built-in ones.

## `load`

Takes the plugins that are on and reads their translation files under `root`,
replacing what was read. With none on, no file is looked at.

## `reload`

Reads those folders again; the language changed.

## `text`

The text a plugin gave `id` in the language `code`, if it gave one.
