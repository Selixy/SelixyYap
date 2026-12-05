# `settings.rs`

The account's status as Discord's user settings keep it: online, idle, do not
disturb or invisible, and a custom status; and its server list's order and
folders.
The settings are a protobuf message, `PreloadedUserSettings`, in base64;
SelixyYap reads its `status` and `guild_folders` fields and writes only those,
by hand, each always whole: Discord resets what a write of it leaves out. `status`
also says whether the account shares the game it plays.

Each session tells the gateway its presence, so SelixyYap sends the status the
settings hold once connected, and again when they change.

## `STATUS`

`PreloadedUserSettings.status`.

## `VOICE_AND_VIDEO`

Voice and video settings, and in them the AFK timeout.

## `VOICE_DISABLE_STREAM_PREVIEWS`

`VoiceAndVideoSettings.disable_stream_previews`, a `BoolValue`: whether
clients leave out the preview of a stream they start.

## `STATUS_STATUS`

`StatusSettings.status`, a `StringValue`, and `StatusSettings.custom_status`.

## `STATUS_SHOW_GAME`

`StatusSettings.show_current_game`, a `BoolValue`: whether the account
shares the game it plays and the Rich Presence games send.

## `TEXT_AND_IMAGES`

`PreloadedUserSettings.text_and_images`, and in it `view_nsfw_commands`,
a `BoolValue`: age-restricted commands are offered in DMs.

## `STATUS_EXPIRES`

`StatusSettings.status_expires_at_ms`, a `fixed64`, and
`status_created_at_ms`, a `UInt64Value`: when a status set for a while
ends, and when it was set.

## `CUSTOM_TEXT`

`CustomStatus`'s fields.

## `CUSTOM_CREATED`

`CustomStatus.created_at_ms`, a `fixed64`: when it was set.

## `GUILD_FOLDERS`

`PreloadedUserSettings.guild_folders`, a `GuildFolders`: its `folders`, in
the order the server list shows them, and `guild_positions`, the order
older clients kept.

## `FOLDER_GUILDS`

`GuildFolder.guild_ids`: one server outside a folder, or a folder's.

## `FOLDER_ID`

`GuildFolder`'s `id`, an `Int64Value` that only a folder has; its `name`,
a `StringValue`; and its `color`, a `UInt64Value` holding RGB.

## `CustomStatus`

A custom status: its text, its emoji, and when it ends.

## `CustomStatus::emoji_name`

A Unicode emoji, or a custom emoji's name.

## `CustomStatus::emoji_id`

A custom emoji's id.

## `CustomStatus::expires_at_ms`

Unix milliseconds when it clears itself; none when it stays.

## `CustomStatus::expired`

Whether it has ended by `now_ms`.

## `StatusSettings`

What the settings say of the status. `None` where they don't say: a
partial update leaves the rest as it was.

## `StatusSettings::status`

`online`, `idle`, `dnd` or `invisible`.

## `StatusSettings::custom`

The custom status, `Some(None)` when it's cleared.

## `StatusSettings::afk_timeout`

How long, in seconds, nobody uses a client before it tells Discord
it's away from the keyboard.

## `StatusSettings::show_game`

Whether the account shares the game it plays.

## `StatusSettings::nsfw_commands_in_dms`

Whether apps' age-restricted commands are offered in DMs.

## `StatusSettings::stream_previews_disabled`

Whether the previews of this account's streams are left out.

## `read`

The status in base64 settings, as READY's `user_settings_proto` or a
USER_SETTINGS_PROTO_UPDATE carries them.

## `bool_value`

A `BoolValue`'s value, which leaves out a false one.

## `message`

The last field `number` of `data` that holds a message.

## `without`

`message` with its field `number` taken out, the rest as it was.

## `write_stream_previews`

Base64 settings holding the whole of `voice_and_video` from `current`,
the account's settings, with the previews of its streams left out
(`disabled`) or shown. A PATCH puts each top-level field it carries in
place of the old one, so the rest of it has to come along.

## `Folder`

A folder in the account's server list.

## `Folder::id`

Discord's id for it.

## `Folder::name`

Its name; none when it has none, and the rail names it by its servers.

## `Folder::color`

Its colour as RGB; none for Discord's default.

## `Folder::servers`

Its servers' ids, in order.

## `ServerList`

The account's server list, as its settings keep it.

## `ServerList::order`

Every server it places, in order, each folder's in its place.

## `ServerList::of`

The list `entries` make, an entry with an empty `id` being a server
outside any folder, as [`write_server_list`] has them.

## `server_list`

The account's server list. `None` when the settings don't say: a partial
update leaves it as it was.

## `wrapped_varint`

The value of a wrapper such as `Int64Value`, whose field 1 is a varint;
0, protobuf's default, when it's left out.

## `write_server_order`

Base64 settings holding only a server order: each folder's servers, a
server outside a folder as a folder of one.

## `write_server_list`

Base64 settings holding only a server list. An entry with an empty `id`
is a server outside any folder. What Discord's client writes when the
list is moved: `guild_folders`, whole.
