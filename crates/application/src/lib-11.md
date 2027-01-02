# `lib.rs` (11)

## `Action::AuditLog`

Something done on Audit Log in a server's settings.

## `Action::ChooseMfa`

Answer the two-factor prompt: use another method, or with none
list them; write the code; have Discord text it again; confirm; or
cancel, which fails the request waiting on it.

## `Action::ChangeRelationship`

Change how the Discord account stands with someone, from `location`
in Discord's client, such as "ContextMenu". Unfriending and blocking
ask first, through [`Action::AskPerson`].

## `Action::AskPerson`

Open a dialog about a Discord user, from their DM's menu or
`location` in Discord's client; carry out what it asks for, with the
note or nickname written; or close it.

## `Action::SaveNote`

Save this account's note on a Discord user, as the full profile's
note field does; empty removes it.

## `Action::MentionPerson`

Put a mention of someone in the open channel's composer.

## `Action::CallPerson`

Open the DM with someone and start its call, starting the DM first
with a friend SelixyYap has none with.

## `Action::AskMember`

Open a dialog about a member of a Discord server, by its server id
or one of its channels' room ids, when this account may. With
[`PersonAsk::ServerNickname`] and this account's own id it changes
its own nickname there.

## `Action::ChoosePersonOption`

Choose a timeout's length or how much a ban deletes, by its index in
[`TIMEOUT_TIMES`] or [`BAN_HISTORY`].

## `Action::ChangeMember`

Give a member a role or take it away, or end their timeout, when this
account may; the rest of [`chat::MemberChange`] goes through
[`Action::AskMember`].

## `Action::OpenAddFriend`

Open the dialog that adds a friend by Discord username, send the
request, or close it.

## `Action::LinkDiscord`

Link a Discord account by QR code, or start again with a new code;
link one with a pasted token; open the captcha Discord asked for
again; stop linking; or forget the linked account on this device.

## `Action::BridgeWarn`

Another messenger's linking: show its risk warning, link after it,
answer what linking asked for, stop, or forget the account.

## `Action::BridgeResync`

Load a connected messenger's conversations again, without linking again.

## `Action::BridgePlugins`

The programs of the messengers that are on, after the plugins changed.

## `Action::OpenStatusEditor`

Open the custom status dialog, set the status, clear it, or close it.
The emoji is a Unicode one or a custom one's `:name:`, which needs Nitro.

## `Action::SetStatus`

Set the Discord status: `online`, `idle`, `dnd` or `invisible`.

## `Action::ShowGame`

Share the game the Discord account plays, or stop.

## `Action::Display`

Change how things show on the Discord account: its UI density, its
time format, how messages show and when pictures move.

## `Action::StreamPreviews`

Show others a preview of the Discord account's streams, or stop.

## `Action::DeveloperMode`

Turn the Discord account's Developer Mode on or off.

## `Action::ChangePrivacy`

Change the Discord account's privacy settings.

## `Action::SoundboardVolume`

Set how loud the Discord account's soundboard plays, on its slider
from 0 to 100.

## `Action::AfkTimeout`

Set how long, in seconds, nobody uses a client before the Discord
account's notifications go to its phone.

## `Action::SetClientTheme`

Keep a standard theme and a client theme (a gradient, or none) on
the Discord account, and show them at once.

## `Action::ShowClientTheme`

Show a client theme in the window without keeping it, `Some(None)`
for none; `None` shows the account's again.

## `Action::LoadSoundCatalog`

List the sounds the Discord account may join calls with.

## `Action::SetJoinSound`

Set the Discord account's join sound for `server`, or for every
server, to the sound with this id, or take it away.

## `Action::Inactive`

Nobody has used SelixyYap since then, in Unix milliseconds, or someone is
using it again; and whether that may show Discord idle.

## `Action::ShowVoicePerson`

Someone in a voice channel was clicked in the channel list, by
user id: watch their stream, joining the call first, which asks if
it isn't joined yet; or, with only a camera on, show the call.

## `Action::UnmuteOnJoin`

Turn the microphone on as a call connects, as a preference asks; quietly,
since joining already made a sound.

## `Action::DeafenOnJoin`

Deafen as a call connects, as a preference asks; quietly too.

## `Action::ShowHiddenChannels`

List Discord channels this account can't see, locked.

## `Action::ReplyPing`

Whether new replies notify the person they reply to.

## `Action::ToggleReplyPing`

Switch whether the reply being written notifies its author: in the
thread beside's composer, or the selected room's.

## `Action::StripTracking`

Take tracking parameters out of links in sent messages.

## `Action::HideNameplates`

Turns nameplates off, or on again.

## `Action::HideBlocked`

Leave out messages from people this account blocked, rather than
collapsing them.

## `Action::SkipCallPrompt`

Whether a call from someone's menu starts without asking first.

## `Action::WindowFocused`

The window gained or lost focus.

## `Action::ActivityCardsHidden`

Hides or shows the cards in the member list's Activity panel.
