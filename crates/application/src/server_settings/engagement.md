# `engagement.rs`

Engagement: where system messages go and which, how members who set
nothing are notified, and where idle members move, as Discord's client
shows them on that page and saves them with `PATCH /guilds/{id}`.

## `WELCOME`

System messages' toggles, each the bit of `system_channel_flags` that
turns it off: a welcome message when someone joins, a sticker reply to
it, a message when someone boosts, and server setup tips. Bits SelixyYap
doesn't show stay as they are.

## `AFK_TIMEOUTS`

How long a member stays idle before moving to the inactive channel, in
seconds, as Discord offers it.

## `EngagementPage`

Engagement, with its draft.

## `EngagementPage::original`

What Discord has.

## `EngagementPage::sends`

Whether a system message is sent: its bit is off.

## `EngagementPage::follow`

Takes what changed elsewhere, unless the draft changed it.

## `EngagementPage::change`

What saving would change; none when nothing does.
