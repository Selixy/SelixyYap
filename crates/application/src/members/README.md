# crates/application/src/members

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `fixture.rs`

A Discord server to check a member's menu in, for this crate's tests and
other crates' through the `test-fixtures` feature.

#### `member_server`

Alice, "1", is Staff in a server Owen, "99", owns. Her roles let her
kick, ban, time out, rename and manage roles below Staff. Cara, a Lead,
is above her; Dave, her friend, has no role; Gus holds Wardens, a low
role with Administrator; Hal is timed out. Everyone may change their own
nickname, and Alice has #general open, "discord:10:11", in the server
"discord:10". "8" is a bot. `alice` names her roles: "30" for Staff,
who may also mute, deafen and move members in voice. Dave, server
muted, and Alice, on another client, are in the voice channel Lounge,
"discord:10:12"; Den, "13", is another, and Vault, "14", is closed to
everyone but Leads.

#### `with_clubs`

`app` with Alice free to invite to "Test" and in two more servers:
"Club", where she may invite but not to #staff, and whose #news comes
first by position though its category lists it after #lobby; and "Den",
where only #den's overwrite lets her invite.

### `tests.rs`

#### `nobody_acts_on_those_above_them_or_the_owner`

An equal: Staff can't act on Staff.
