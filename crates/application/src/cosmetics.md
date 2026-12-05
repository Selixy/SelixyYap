# `cosmetics.rs`

Which of the cosmetics people wear show, as Settings → Appearance →
Profiles says. What's off is never asked for: the pictures the core
downloads, and the rows the window draws, go through these first, so an
effect, decoration or tag badge that's off is neither fetched nor
decoded. Nameplates have their own switch, `AppState::hide_nameplates`.

## `Cosmetics`

The profile switches. Off is the cheaper side of each, which fetches and
decodes nothing of it; see "Profile switches" in `docs/discord/people.md`.

## `Cosmetics::effects`

Profile effects play over cards: a request for what the effect is
made of, then its pictures decoded frame by frame.

## `Cosmetics::decorations`

Avatar decorations show.

## `Cosmetics::moving`

Decorations and nameplates play their animated pictures. Off, only
their stills are fetched.

## `Cosmetics::name_styles`

Display names show in the font and colours their person picked.

## `Cosmetics::server_tags`

Server tags show beside names, with their badges.

## `Cosmetics::frames`

Profile frames show around profile cards: a request for what the
frame is made of, then its stills.

## `Cosmetics::default`

Everything on, as Discord's client draws a profile; each switch turns
its cosmetic off.

## `Cosmetics::decoration`

The address of a decoration around an avatar, if decorations show.

## `Cosmetics::tag`

A server tag beside a name, if tags show.

## `Cosmetics::style`

A display name's style, if styles show.

## `Cosmetics::frame`

A profile's frame, if frames show.

## `Cosmetics::effect`

A profile's effect, if effects play.
