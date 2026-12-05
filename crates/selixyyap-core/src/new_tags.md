# `new_tags.rs`

NEW tags: a small mark beside a setting that came with an update, until
the person has looked at the page it is on, worked out once for both
clients.

[`NEW`] lists the tagged settings: each one's key, the Settings page it
is on and the release it first shipped in (`since`). A setting is new
to a person when it is newer than the version their layout counts as
having met (`first_version` in `layout.json`) and they haven't left its
page since (`seen_new`). Leaving the page (or closing Settings) keeps
its keys as seen ([`leave`]), so the mark never comes back.

A fresh install has met every setting that exists, so nothing is new
to it until an update brings one. A layout from before the tags existed
has met the release before them ([`BEFORE_TAGS`]), so everything tagged
since shows. Updating over several releases without opening Settings
shows what each one added.

To tag a setting that ships later: add its key, page and release to
[`NEW`], and mark its row in the window (`self.fresh("<key>")` on its
`form::Switch`). Take an entry off once its release is old; its key is
then dropped from the layout.

## `Tag`

A tagged setting.

## `Tag::page`

The Settings page it's on.

## `Tag::since`

The release that first has the setting.

## `Page`

The Settings pages a tagged setting can be on.

## `BEFORE_TAGS`

The release before NEW tags: what a layout that predates them has met.

## `release`

A release's three numbers, from `0.4.0`, `v0.4.0` or `0.5.0-nightly.1`.

## `first_version`

What `first_version` is for a layout that has none yet: for one that
was there before (`fresh` false) the release before the tags; for a
fresh install the running release, or the latest a tag names, as a
development build runs ahead of a release that isn't out yet.

## `is_new`

Whether `tag` is new to a layout that has met `first_version` and seen
the keys in `seen`.

## `page_new`

Whether anything on `page` is new.

## `leave`

Settings left `page`: its keys are seen, and keys no longer listed go.
Whether `seen` changed, which is then kept.
