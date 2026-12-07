# People and sign-in

## People

A person's row is built from `people.rs`: their face (avatar, decoration,
presence), their name in its style (`NameInk`), and a line under it. The
member list, the DMs, and the lists still to come build on it.

- The member list (`members.rs`) shows role groups with
  their counts, the offline section, each member's decoration, nameplate,
  name style, server tag, role icon, boosting gem, timeout clock and
  activity line; the nameplate and the decoration play under the pointer
  or while their card is open. Over the list, a server's Activity panel
  shows the first three cards of Discord's activity feed (what each person
  plays, listens to or watches, and since when); its eye hides the cards,
  kept in `layout.json`, and its arrow opens the whole feed. Under it a
  note says the list is loading, why it failed, or that no one else has
  joined. Hidden (its toggle off, a thread or search in its place), the
  list keeps no lines, cards or pictures and builds none as the roster
  changes; shown again, it's built as the roster is then.
- A DM's row (`sidebar/dms.rs`) shows the person's face, styled name and server
  tag (OFFICIAL on Discord's own), the voice channel they're in (a click
  goes to it, in its server) or what they're up to, a group's members, and its
  nameplate, dim at rest and playing under the pointer, filling the row to its edges and
  6 px corners; a new DM offers Wave, which sends 👋.
- A right click on a member, a DM or a message's author opens the person's
  menu (`person_menu.rs`), built from the core's `person_choices`:
  Profile, Mention, Message, Call, Add Note,
  the friend and block choices, Mute, Timeout, Kick and Ban by name, Pin,
  and Copy ID, each row with its icon (`place_menus::icon`, one for a
  choice in every menu that offers it). Roles, Invite to server, Mute and Apps open submenus built
  as the menu opens: the server's roles this account may give or take
  (ticked where held, each tick sent at once with the menu kept open), the
  servers to invite them to, how long to mute their DM, and the open
  room's user commands with their apps' names, which the menu's opening
  asks the core to fetch. A choice that asks first (remove friend, block, kick, ban,
  timeout and its length, a nickname, a note) opens the person dialog,
  with its options, field and "Don't ask again", and sends the
  answer to the core.
- Profiles (`profile/`): `look.rs` works out what a profile shows once
  each time the core's view of it changes (its theme's inks, the status's
  bubble, activities, the bio laid out, the mutual line, the tabs). A
  profile with theme colours is drawn in them as Discord's `.custom-user-profile-theme`
  does (`user-profile-sidebar` for the panel beside a DM, `user-profile-popout`
  for the card). Each card resolves its colours from its own person, as the
  client's `useProfileColors` does, never from this account's client theme:
  none unless they have Nitro itself (`premium_type` 2: Discord ranks Nitro
  Basic, 3, under Classic, 1, under Nitro, so Basic has no theme; the card is
  then `--background-surface-high`), else the theme colours they set (the server's
  before their own), else the first two colours of their avatar's palette
  (`colour_palette.rs`, the client's median cut over five colours). The card and the DM panel share `Inks`, whose note field is
  `--profile-gradient-note-background` (black or white at 30%) and whose plain
  buttons (View Full Profile, Message) are `--control-secondary-background-default`
  (white at 8%, 72% on a light profile) and `-hover`. The
  card (`body.rs`) shows the banner (moving
  ones play; with no banner, accent or theme, the avatar's dominant colour,
  as the core's `dominant_colour` works it out), the avatar on its ring with its decoration and presence, the
  status's bubble, Add Friend or Friends and More over it, the
  name drawn once in its style (on the card, a click on it opens the full
  profile, as the avatar does), the username, pronouns and server tag,
  the plain name and the username line selectable, to copy
  (`widgets::Selectable`; Ctrl+C sends `Event::Copy`, which the clipboard
  takes, and a press on them clears the timeline's selection),
  badges twelve to a row (beside the username, up to six on the floating
  card and any number in the DM's panel; more on the floating card go
  under the name, 2 px below it; their tooltips after half a second's
  rest; a
  badge that levels up has Discord's card, its level's picture over the
  kind, the level and the progress), the activities with their times (on the
  floating card each with Discord's more menu: View All Activity opens the
  full profile on Activity, and one's own game's Manage Privacy opens Game
  Activity's settings), the mutual line
  (which opens the full profile on its tab; in the docked card with no
  mutual friend it leads with the first three mutual servers' icons, 16 px
  and overlapping, then the servers' count), the bio cut to three lines
  with View full bio, the roles, and a box that messages them. The full
  profile (`full.rs`) has the card down its left, with Friends, Message and
  More under the name, Member Since, Friends Since, the roles, connections
  and the note (saved on Enter, and as the profile closes, grows or goes
  to another person; Escape puts back what was kept), and its tabs on the
  right: Board, Activity (with recent activity), Wishlist, Mutual Friends and
  Mutual Servers (a server clicked shows its card over the profile:
  its banner and icon, name, members and
  channels, their nickname there, and Go to server), the tab settled as
  the profile opens or goes to another person, so a Board that comes with
  Discord's answer doesn't take over, rows the shape of
  what's coming while Discord hasn't said, and Discord's words while a tab is empty. A one-to-one DM has the
  card docked beside it, with what the DM list knows of them now, and
  View Full Profile at its foot, a 40 px button; the docked card of a
  private profile (not this account's own) has a "Private Profile" bar, 32
  px, over its banner in the profile's colour, mostly dark, and a note under
  the mutual line that the profile is private and a friend would see more;
  its Member Since has no Discord logo and its mutual line is the faded
  ink; the header's profile button shows or
  hides it, kept in `layout.json`. Activities' times and a song's bar
  move each second as they're drawn. A profile's effect (`cosmetic.rs`)
  lies over the card, the docked one and the full
  profile's left, as Discord's client plays it: while moving pictures play,
  500 ms after its layers have come, each from its start for its duration,
  again after its delay when it loops, and it never ends (what loops with
  no delay plays on in its own picture). The pointer on the card fades it
  to 35%. While nothing plays it holds its reduced-motion picture, an
  intermittent effect (`animationType` 2) only when Messages' Animate is
  Never, and nothing otherwise. Its clock asks for a tick only when a layer
  shows or goes, and its layers are asked for only while pictures play. An
  avatar's decoration moves on the card, the docked card and the full
  profile while pictures play; in the member and friends lists it moves
  under the pointer, in the DM list under the pointer or when selected,
  and on the account bar it stays still. A profile's
  frame (`people/profile/cosmetic/frame.rs`) lies round the card, the
  docked card and the full profile as far past them as the frame's own
  measures say; the full profile's has none at the foot and shows only in
  a window over 785 px tall. Settings' cosmetics switches turn each off.
- A server tag on a message or a profile card (`tag_card.rs`) opens a
  card about its server beside it, 300 px
  wide: the server's icon, name and tag at once where this account is in
  it, then what `GET /guilds/{id}/profile` says (online and members,
  "Est." and the month, the description), Discord's words for a private
  or unknown server with a retry, and Go to Server, which goes there.
  Escape or a click outside closes it. See
  [server tags](../discord/people.md#profiles).
- The profile editor (`profile/editor/`: the card, its menus, the colours
  and the styles column each a file)
  opens from one's own card and full profile (Edit
  Profile), from Settings, which close under it, and from a server's Edit
  server profile and one's own member menu. Its card is a profile view of what's written over what Discord
  has, drawn with the card's own
  parts (a moving banner plays; with no banner, accent or theme, the
  avatar's colour lies behind it) and made again only when the core's
  editor changes; a picture
  just chosen shows from the core's preview of it. Each text is edited in
  place: the name and pronouns turn into fields when clicked, the bio into
  a plain text box of its own (Enter breaks a line) with what's left of
  Discord's 190 characters, and a click on the card that nothing on it
  takes ends the editing; the avatar and banner offer Change and Remove
  (Reset in a server) once there's one to remove, else open the file
  dialog, and without Nitro the main banner opens its colour, with
  swatches and "Not a colour". The main profile has the server tag's
  picker under the name, Message, the shop and More (Copy User ID), the
  custom status's thought (which opens its dialog), Connections and the
  note; down its left what it wears (`Main Profile`), which Hide Styles
  folds away, with the account's nameplate on its tile (still, the avatar
  and name over it), the avatar and banner tiles, the theme's two colours
  (Nitro) as handles that open their pickers (`widgets::ColourPad`:
  saturation across and brightness down a
  square of the hue, the hues under it, and the code, each following the
  others), the effect worn as its still
  over a little card, and the shop's for the rest; with Nitro the
  Display Name Style tile opens its window (`profile/name_style.rs`):
  the fonts' tiles (each one's name
  over it under the pointer), the effects' (each name drawn in the
  effect), and the colours: the effect's presets (gummy's as stripes),
  one's own colour on the eyedropper's pad, or for a gradient and a prism
  a bar with a handle for each colour, each opening the pad (the same
  `form::colour_card` as a theme colour's) over the row; beside them how
  it looks on the card, a message (its name plain, in the style's font)
  and a member row, those two in Discord's light mode or dark, and the
  note. Surprise Me picks at random; Apply, once something changed, hands
  the style to the core with the other edits, and a click on the dim
  closes it. Escape closes the pad, then the window. The main profile
  shows its Board, Activity and Wishlist tabs where the card is 880 px or
  wider, in the editor's words ("Your Widgets", "N Items", "Current
  activity", that adding more from SelixyYap is coming soon, and the board's
  note while the profile loads or after it failed to). A server's has what it edits over its banner and Nitro's offer
  over what takes it. Once something changed the form kit's
  `Unsaved` bar offers Reset and Save Changes, which waits while a text is
  too long or a picture is read. Escape ends the editing, closes what's
  open, then the editor.
- The Contacts page (`contacts/`; Discord's own screens, Requests and Archives, are in `contacts/discord/`), from Contacts on the DM home, which is also what a run opens on: SelixyYap is a book of people who gather several messengers. The header has three tabs, Contacts, Pending and Blocked, a Friend request button, always there whatever the tab, and a search field. Friend request opens a dialog (`contacts/page/dialogs/`): the network (Discord and the linked messengers; one that doesn't announce the `requests` capability is greyed, with a tooltip), the username or identifier, and Send request. Discord's goes by Discord's Add Friend, by username; a messenger's by `request.send` (`Ask::Befriend`), and the request then shows in Pending, where the sent and received requests stay. A card is never made empty: it always starts from an existing account (a Discord friend, a messenger's conversation or contact). The ⋯ menu of a friend and of a messenger's account has a + entry with two choices: New contact, which makes a card whose main account is that account, its identity taken from it, and opens it; and Add to a contact, which lists the cards under a search and adds the account to the linked accounts of the one chosen. An account already on a card offers Remove from the contact instead. A contact card is a person that gathers their accounts (Discord, WhatsApp, Messenger, Instagram, LinkedIn); the cards are local, kept by the window in `layout.json` (`contacts`) as `selixyyap_core::contacts::Book`, never in the messengers' accounts. The Contacts tab lists the cards, each with photo, name, a pastille per network and a kebab, over the Friends category: Discord's friends and the contacts of the messengers (a one-to-one conversation the sidecar calls `trusted`), not mere conversations. A banner "Merge {} with the card {}?" proposes a merge when an account no card holds looks like a card (`contacts/suggest/`): it gives the confidence (Certain, Probable, Uncertain) and the reason in one sentence ("Score 45 out of 100: same name."), the person merges or answers "Not the same person", and nothing merges by itself, whatever the confidence. The proofs are the same phone number (a WhatsApp conversation's identifier, or a name that is a number, as an encrypted Messenger thread is named; certain), the same name (probable) and the same first name (uncertain), with weights set in `suggest/score/weights.rs`. The banners come in order of confidence, then score; each account is proposed for the surest card only; a refused pair never comes back. Only one-to-one conversations and Discord friends are compared, so a group is never proposed. A card's identity is the profile of its main account: the one chosen, else the first Discord account, else the first linked; the person may type their own name. One abstraction, `ProfileSource`, gives the profile of an account (Discord is the rich one: name, picture, banner and badges as its profile has loaded them; a messenger gives name and picture). The open card (`contacts/page/tabs/contacts/card/`) shows banner and photo, the accounts with their pastilles, + Link an account (among the existing accounts only), the Main account choice and a button to open each conversation. A card is also a shortcut among the conversations (`sidebar/cards.rs`): a card with two accounts or more shows in the DM list as one row, for the one-to-one DMs of its accounts, with a pastille per account under the name (the network's logo in a round button, the open account's on the accent colour, the network's name in a tooltip; the stand-in disc with the initial when the logo file is missing); a pastille opens that account's conversation (`Card::Chat`, which for a Discord friend without a DM makes it), the one of the open conversation lit. The name opens the DM with the latest message, or the main account's DM when Appearance's "Open a contact on its main account" (`contact_main`) is on; the row is selected, and counts the unread and mentions, whichever DM of the card is open. The header of a DM of such a card shows the same pastilles under the name, to switch from one conversation to the other. Pending lists the requests received and sent on every network that has them, with Accept, Ignore or Cancel; Blocked lists the people blocked on every network, with Unblock; both disable an action a messenger doesn't support, with a tooltip (see `docs/bridges.md`). Block is in the menu of a card (for each account), of a friend, and of a messenger's one-to-one conversation. With the conversation at least 1000 px wide,
  Active Now (`active_now.rs`) stands beside the page: friends together in a
  voice channel, in one game party, or each doing something Discord can
  name, a card each, made as Discord's `NowPlayingViewStore` makes them,
  only while the list shows and has that room (narrower, none are made,
  timed or fetched for; the Add Friend page has none); a card's head
  opens its person's menu, a voice channel's row the channel. Its column
  is a shade darker than the conversation, each card 16 px round with a
  lighter head, the person's status dot on their avatar, no rules between
  rows, rows at least 83 px tall and a game's icon 24 px.
- Requests: friend requests and message requests, a person's on one row
  with Accept and Ignore (or Cancel for those sent) and their latest
  message, which opens the conversation, with its time today on the clock
  Settings choose, else its day; then those sent, and spam folded
  away. The Requests row counts a person's two requests once.
- Add Friend's page, on the Pending tab's button, and its dialog, anywhere else
  one is asked for, send a request by username and say how it went (Send
  Friend Request, in the same box as the field on the page, "Sent {name} a
  friend request." or Discord's words).
- Menus opened by a button rather than a right click open where it was
  pressed: the window notes each press's point (`RightPress::spot`).
- Escape closes a dialog whose field has the keys (Add Friend, a person's
  question, Forward), as the field alone would only let go of them.

## Sign-in

Without a saved account the window opens on the sign-in screen
(`signin.rs`): on the
left the network's sign-in, on the right "Just looking?" with the preview.
It starts on a saved account when the core can restore one (a Discord
login), so no notice shows
for one it can't. While that account is restored the window shows only
the core's notice ("Connecting to Discord..."), not the card: the card
would show for a moment at each start, and its
text, at sizes the workspace doesn't use, would stay in the renderer's
glyph cache. The card shows if the restore fails.

- Discord: "Show the code" asks the core to link
  (`Action::LinkDiscord`); the client runs `discord_link` on the runtime and
  hands each step to the core, and the screen shows the QR code (drawn once
  per code, whole pixels per module), who scanned it, the captcha's notice
  with "Open it again", or the error with "Try again". "Use a token" opens
  the field instead; Link checks it with Discord. A refused token stays
  to fix; once the account is linked it's let go, its field closed. A
  linked account starts the workspace. The screen's secrets (token,
  password, recovery key) are overwritten as they go and never show in a
  log line of the screen or what's typed.
- Discord's two-factor prompt (`mfa.rs`):
  for a request Discord holds back, with an authenticator's code, a text,
  the password or a backup code, the warning before a backup code and its
  ten seconds (one timer, only while the warning shows), and "Verify with
  something else".

Pages the core asks to open (the captcha) open in the browser
(`browser.rs`), never from tests or the private test display.

## In the GPUI window

### Moving pictures in the GPUI window

Moving pictures are drawn by `crates/gpui/kit/src/common/picture/`.
`Pictures::get_moving` gives an address's animated version if there is one, else
the address itself, and `Pictures::plays` the number of plays the file declares
(0 for no end). `animated` draws a picture, moving or not, on a clock common to all
pictures with no end; the place only says what it shows (`Motion`) and the kit's
rule decides whether it plays at once, under the pointer or not at all.
`animated_with` takes a `Playback`, the instant the picture
starts again and the plays of an APNG, after which it holds its last frame and
arms no timer. The frame shown is worked out from that clock (`cadence.rs`:
`frame_at`, and `played_at`, which holds the last frame after the last play; a
delay of 10 ms or less counts as 100 ms, as in a browser) and the window is woken
only at the due time of the next frame, while the element is drawn: its timer goes
with it, so there is no loop at 60 frames a second and a picture that is no
longer drawn costs nothing. A list's pictures are fixed: `Avatar::moving` sets
whether the face and the decoration of an avatar move, and without it they are
still images, as in the lists.

### Profile effect and frame

The data both windows read for the effect, the frame and the nameplate is
`crates/common/profile/src/cosmetic/`: `clock/` (which layers show at an
instant, the next change, the origin of a layer's round, the intro and the
fade), `worn.rs` (the effect a profile wears and its pictures, and the frame's),
`frame/` (the frame's layers, how far it reaches past the card and a layer's
height) and
`plate.rs` (the plate's colour by theme, its strength from left to right and the
ground's fade). The effect's clock counts milliseconds from the opening of the
card; each window reads it, draws what shows and asks to be woken at the next
change.

In the GPUI window (`crates/gpui/zones/side/src/people/profile/cosmetic/`) the
effect lies over the card (`effect_overlay`), and pointing at the card (the
`SHEET` group) fades it. Its clock starts at the first frame in which all its
layers have arrived with the profile received, and a new profile received starts
it again. With animations off (`look.cosmetics.moving`) the effect shows its still
image and no clock runs. Each layer due goes through `animated_with`; one timer waits for
the next start or end of a layer (`wait_for_change`), and when nothing changes
any more there is none. A closed card draws nothing and arms nothing.

The frame (`framed`) is laid by the card's drawing: the layers behind, the card,
the layers in front. How far it reaches past the card's top, sides and bottom
comes from that frame's own measures in the shop (`inner_width` and the
`overflow_*` values, in the picture's pixels for a card `inner_width` wide),
scaled to the card's width (`frame_overflow`). The popout beside the click, the
panel beside a DM (`inset`, which leaves room for the frame around it) and the
modal for the full profile (`PersonCard`) carry it. For the modal the kit's
`Modal::decorate` takes a closure that, given the modal's width and room,
returns the `Decor` (the elements `back` and `front`) drawn around it.

### Nameplates

`plate` (`crates/gpui/chat/people/src/plate/`) draws a row's plate: the picture at
its right end, as tall as the row, and the tint of its palette from left to right.
The strength of the picture and of the tint rises when the pointer is on the row
(the `group` the row carries) or when it is selected; an account's plate keeps its
tint between 0.1 and 0.4. The measures and strengths come from `selixyyap-profile`.
It's used for the members' rows, the DMs' rows and the account bar, and is not
drawn when the nameplates are turned off (`hide_nameplates`, the `plates` look).

