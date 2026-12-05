# `places.rs` (2)

## `Application::join_thread`

Joins a Discord thread from a menu, or leaves it. It lists, or
stops listing, once Discord confirms it; one left stays open, as in
Discord's client.

## `Application::list_choice`

What a Discord channel's or category's menu, by its room id, offers
for the channel list while it shows only the channels this account
follows, as Discord's client offers it: to stop following the
category a channel is followed through, else to add the channel or
category, or to remove it. None while Discord is away, and for a
thread.

## `Application::follow_channel`

Asks Discord to add a channel or category to the channel list that
shows only those this account follows, or to remove it, from its
menu: its override's flags, as Discord's client writes them. The
list changes when Discord confirms it.

## `Application::show_all_channels`

Asks Discord to show every channel of a server in its channel list,
or only those this account follows, from the server's menu. Turning
Show All Channels off with nothing followed follows every channel
this account sees, as Discord's client does, so the list doesn't
empty. The list changes when Discord confirms it.

## `Application::channel_pinned`

Whether this account pinned a Discord channel, by its room id, to
the top of its server's channel list.

## `Application::pin_channel`

Asks Discord to pin a channel to the top of its server's channel
list, or to unpin it, from its menu: its override's flags with the
pin set or cleared, as Discord's client writes them. The list
changes when Discord confirms it.

## `Application::invite_channel`

The channel an invite from a Discord server's or channel's menu
lands people in, by its room id: the channel itself, or for the
server the open channel, else the first in Discord's order, as
Discord's client picks; each only if this account may invite there.

## `Application::make_invite`

Asks Discord for a new link for the invite dialog, unless one is on
its way or the choices are none Discord's dialog offers.

## `Application::invite_servers`

The Discord servers someone's Invite to server submenu lists, in the
rail's order, as Discord's client lists them: those where this
account may create invites, and has a channel to invite to, but not
the server whose member they're shown as. Discord doesn't leave out
other servers they're in. None for oneself, a bot, or someone
blocked or ignored. Built when their menu opens.

## `Application::offer_invite`

Puts Invite to server in someone's menu where Discord's has it,
before how this account stands with them, when it lists a server.

## `Application::person_invite_channel`

The channel an invite from someone's menu lands them in, as Discord's
client picks it: of the text and announcement channels this account
may see and invite to, the first by position, else such a voice
channel. Not the server's order in the channel list, which goes by
category first.

## `Application::invite_to_server`

Sends someone an invite to a server their menu's submenu lists.

## `Application::invite_sent`

Says why an invite didn't go. One that went shows in the DM, which
lists it, as Discord's client shows it.

## `Application::category_choices`

A category's menu: marking its channels read, then its notification
choices, then copying its id, as Discord's has them.

## `Application::unread_in_category`

The room ids of a Discord category's listed channels with messages to read.

## `Application::categories`

A Discord server's categories this account may see, in Discord's
order; none for any other server.

## `Application::new_channel`

Opens the dialog that makes a channel of `kind` from a Discord
server's menu, or from a channel's, one like it in its category.

## `Application::ask_channel`

Opens a Discord channel's or category's dialog from its menu: to
copy it, or to make sure before deleting it.

## `Application::server_of`

The server id of the Discord server a room id names.

## `Application::save_channel`

Carries out the channel dialog with what it was given: of `kind`, text
or voice, for a channel it makes.

## `Application::channel_saved`

Closes the channel dialog once Discord did what it asked, opening a
text channel it made, as Discord's client does; or says why not.
