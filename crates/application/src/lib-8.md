# `lib.rs` (8)

## `Action::ChooseForward`

Choose a conversation to forward that message to, or leave it out.

## `Action::SearchForward`

Search the conversations it may go to.

## `Action::Forward`

Forward it to those chosen, with this message added.

## `Action::ToggleSwitcher`

Open the quick switcher, or close it if it's open.

## `Action::SearchSwitcher`

Search the places it goes to.

## `Action::SwitchTo`

Go to a conversation or server it found, and close it.

## `Action::Stage`

Add files to the selected room's next message.

## `Action::Unstage`

Take the file at this index out of the next message.

## `Action::ToggleSpoiler`

Mark the file at this index of the next message as a spoiler, or not.

## `Action::SaveAttachment`

Save the attachment at `index` of an item.

## `Action::BridgeFetch`

Download the file of the attachment at `index` of an item of another
messenger, which waited for this in a conversation not trusted yet.

## `Action::TrustMedia`

Choose whether the files of a messenger's conversation download by
themselves there.

## `Action::ProtectMedia`

Whether files of messenger conversations not trusted wait for their
Download button (on unless turned off).

## `Action::CopyAttachment`

Copy the picture of the attachment at `index` of an item.

## `Action::ViewImage`

Show an item's image attachment large.

## `Action::PlayVideo`

Play an item's video attachment where it shows, at most `width` by
`height` pixels.

## `Action::Video`

Control the video playing.

## `Action::ToggleVoiceMessage`

Play an item's voice message, or pause it while it plays.

## `Action::CycleVoiceMessageSpeed`

Play voice messages at the next speed: 1, 1.5, then 2 times as fast.

## `Action::VoiceMessageVolume`

Play voice messages this loud, from 0 to 1 as the slider stands,
unmuting them; 0 mutes them.

## `Action::MuteVoiceMessages`

Mute voice messages, or unmute them at the volume they had.

## `Action::MoveVoiceMessage`

Move an item's voice message this far through it, from 0 to 1.

## `Action::StepImage`

Show the message's next image, or with -1 its previous one, wrapping around.

## `Action::Earlier`

Load the page of history before the selected room's oldest loaded
message, as the timeline does when scrolled near its top, unless one
is on its way or the first message is loaded.

## `Action::VisibleMessages`

Items in or near the selected timeline's viewport, in timeline order,
and whether it follows the newest message.

## `Action::Jump`

Show the selected room's message with this item; see
[`AppState::jump`]. When the timeline doesn't have it, the messages
around it load in its place; see [`AppState::detached`].

## `Action::JumpInRoom`

Open a room, unless it's open, and show its message with this item,
as [`Action::Jump`] does.

## `Action::JumpToUnread`

Show the selected room's first unread message; see
[`AppState::first_unread`].

## `Action::Reading`

Whether the newest message of the selected room is in view, with the
window in front and no jump settling; see [`AppState::reading`].

## `Action::Later`

Load the page after the newest message of a window of older ones,
as the timeline does when scrolled near its end, unless one is on
its way.

## `Action::JumpToPresent`

Show the selected room's newest messages again in place of a window
of older ones.

## `Action::LoadPictures`

Download pictures that show outside the state, such as the emoji
picker's; see [`DiscordCommand::Pictures`].

## `Action::LoadPicturesFirst`

Download pictures the emoji picker shows or is about to, nearest
first, ahead of those it asked for before: one already on its way moves
up rather than going twice. Nothing on screen changes until they come.

## `Action::UnloadEmojiPictures`

The emoji picker closed: lets go of the custom emoji pictures in memory
but those the messages on screen show, since the disk cache holds them
and the next look reads them again.

## `Action::KeepEmojiPictures`

The emoji picker scrolled on: lets go of the custom emoji pictures
but these, which are near what it shows, and those shown elsewhere.

## `Action::CacheEmojiPictures`

The emoji picker opened: every custom emoji's picture not yet in the
disk cache is fetched to it, once a session, after whatever shows.

## `Action::Reconnect`

Offline, connects Discord again now.

## `Action::StartVideoCall`

Join a room's call with the camera on, as Discord's video call button does.

## `Action::NavigateBack`

Go back to the conversation visited before this one, as Discord's
title bar arrow and Alt+Left do.

## `Action::NavigateForward`

Go forward again after going back.

## `Action::AcceptCall`

Answer a Discord DM call ringing this account: join it, leaving any
other call, without opening the conversation; or decline it.

## `Action::Befriend`

Send a Discord user a friend request, or accept theirs.

## `Action::OpenDmScreen`

Show a screen of the DM list in place of the conversation.
