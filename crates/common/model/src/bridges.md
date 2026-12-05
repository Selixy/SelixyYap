# `bridges.rs`

What the window and the sidecar's actor say to each other, in every build.

## `BridgeCommand`

Linking and unlinking a messenger, and its pictures.

## `BridgeCommand::PluginChanged`

A messenger's plugin was switched on or off, by its id in `layout.json`:
its program starts or stops.

## `BridgeCommand::Link`

Starts linking: the sidecar answers with a code to scan or a field to fill.

## `BridgeCommand::Answer`

The code, captcha result or cookies a field asked for.

## `BridgeCommand::Unlink`

Forgets the account on this device.

## `BridgeCommand::Resync`

Forces the messenger to load its conversations again, without
linking the account again.

## `BridgeCommand::Pictures`

Reads pictures the sidecar saved, by their `file:` addresses.

## `BridgeCommand::Media`

Downloads attachments of an open conversation's messages, by message
item and index: those on screen, or one the Download button asked for.

## `BridgeCommand::Trust`

Whether a conversation's files download by themselves, as the
person chose.

## `BridgeCommand::Protect`

Whether files of conversations not trusted wait for their button.

## `BridgeCommand::Archive`

Archives a conversation of a messenger that keeps the archive on the
account, or takes it out: the sidecar's `chat.archive`.

## `BridgeCommand::Leave`

Leaves a group or a community of a messenger that allows it: the
sidecar's `chat.leave`. [`crate::chat::Event::Left`] follows, and the
conversation goes from the lists.

## `BridgeCommand::Members`

Who is in a conversation; [`crate::chat::Event::Members`] follows,
with a list or an error.

## `BridgeCommand::Person`

What the messenger says of the other person of a one-to-one
conversation; [`BridgeEvent::Person`] follows.

## `PersonInfo`

What a messenger says of a person, each field empty or absent when it
gave nothing.

## `PersonInfo::handle`

A number or a username.

## `PersonInfo::about`

Their own words: WhatsApp's About, LinkedIn's headline.

## `PersonInfo::last_seen`

Unix seconds.

## `AskKind`

What a field asked for while linking.

## `AskKind::Password`

A name and a password, answered as `name\npassword`.

## `AskKind::PairCode`

A code the messenger shows to be typed on the phone: nothing to answer.

## `AskKind::Pin`

A six-digit PIN, secret; an empty answer goes on without it.

## `BridgeStatus`

Where a messenger stands, for the settings page.

## `BridgeStatus::Starting`

Linking started; the sidecar's first answer is on its way.

## `BridgeStatus::Qr`

A code to show as a QR code, which the phone scans.

## `BridgeStatus::Ask`

A field to fill: `prompt` says what, `url` where to get it, if anywhere.

## `BridgeStatus::linked`

An account is linked, whether or not it is connected now.

## `BridgeStatus::linking`

Linking is under way.

## `BridgeEvent`

What the sidecar's actor tells the application.

## `BridgeEvent::Rooms`

Every conversation of every linked messenger, as they stand.

## `BridgeEvent::Resynced`

The sidecar answered a resync, or can't any more.

## `BridgeEvent::MediaTrust`

The conversations whose files download by themselves.

## `BridgeEvent::Person`

What the messenger said of the other person of a conversation.

## `OWN_AUTHOR`

What a message of this account is shown under while its messenger has not
named it.

## `AVAILABLE`

Whether this build carries the other messengers.
