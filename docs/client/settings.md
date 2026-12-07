# Settings

Settings (`settings/`) is a card over the window dimmed by 70%, 72 px in
from its
edges and at most 1400 px wide, centred; on its left, on the chat's ground, the account with Edit Profile,
a search that keeps the sections whose names hold it, the sections under
General, Experience, Games & Apps and Other, in the order and under the
names Discord's settings give them (Discord and Registered Games only
outside the preview), Log Out as the last row, and which build this is,
which a click copies; what Discord has and SelixyYap has no function for is
left out, and `docs/discord-settings-parity.md` lists it; on
the right the section's title and the close button over its page, a
column at most 696 px wide that starts at its top for each section. The
account card's gear opens it on the section it last showed (My Account at
first), a device menu's Voice Settings on Voice & Video. Edit Profile
closes it under the profile editor. Escape closes an open dropdown, then stops recording a
key, then Settings; so does a click outside or the close button.

It's a screen on the contract in Screens: its
state (`Settings`)
lives in the app's slot only while it's open, and closing it lets go of
the theme being edited, the camera being tried, the gate's meter and the
recording. Each change is kept at once in
`layout.json` under its own key (`layout::Prefs` and
`layout::Voice` read them) and handed to the core.

- Account (`pages/`, a file a page, with the preferences' changes in
  its `mod.rs`): the account's card, where its login is kept,
  Reconnect while offline, Edit profile, the custom status, and Sign out
  (Back to sign in in the preview).
  Under them the Other messengers block (`messengers.rs`): linking WhatsApp,
  Messenger, Instagram and LinkedIn, which are accounts too, so they have no
  page of their own, each with Link, Unlink and Reload conversations; see [Other messengers](../bridges.md).
- Voice & Video (`voice/`, a file for each of Discord's categories), in
  Discord's order and under its names:
  - Voice (`devices.rs`): the microphone and the speaker, each a dropdown of
    the devices the core lists (listed again as the page shows) with its volume,
    the microphone's from 0% to 100% and the speaker's to 200%, which play
    while dragged and are kept when let go; Discord's mic test (Mic Test),
    which runs the gate's meter with playback and lights its notches to the
    level, with Discord's captions (read as they're drawn), and the call's
    deafening while it runs (see [Voice](../voice.md#microphone-test)); and
    joining a call with the microphone on.
  - Input Profile (`profile.rs`): Voice Isolation, Studio or Custom
    (`layout::InputProfile`, kept as `input_profile`). Choosing one sets the
    processing as Discord's presets do (`Voice::choose_profile`): Voice Isolation
    evens out the voice and suppresses noise at full strength; Studio sends
    the microphone as it is, in voice activity with the gate at -84 dBFS, and
    hides Push to Talk. Custom leaves each setting to the person: in
    Discord calls the gate's sensitivity over the microphone's level as the
    gate hears it (read as it's drawn, twenty times a second, only while it
    shows, and not in push to talk), Noise Suppression (DeepFilterNet, RNNoise
    or None) and its strength, and the room's echo. Push to Talk (any profile
    but Studio) is a switch, with its keybind and release delay under it
    while it's on; where no global key works (the root crate's `keybinds`
    says why), the window's own key events hold it while the window has
    the focus: an event filter hands each key's scan code to the root crate with
    no message. What the watcher tells of where keybinds work comes from its
    thread as a message (`Message::Keybinds`), kept by the root
    (`keybinds.rs`) for the note under the key whether Settings show or not.
    Record keybind records it as the Keybinds page records one (below).
    Show Advanced Voice Settings opens Automatic Gain Control (SelixyYap's
    "even out your voice") and, on Windows, Bypass System Audio Input
    Processing (the reverse of letting Windows process the microphone).
  - Camera (`camera.rs`): the preview, filmed only while Test Video is on
    (`camera:settings` among the window's video sources, at 400 by 225), and
    the camera to use.
  - Streaming (`streaming.rs`, with Discord linked): Show Stream Previews,
    which Discord keeps as `voice_and_video.disable_stream_previews`
    (reversed); off, a stream SelixyYap starts uploads no preview.
    Discord's quality and frame rate aren't on this page.
  - Sounds (`sounds.rs`): a switch for each sound SelixyYap plays in calls
    (deafen, undeafen, mute, unmute, user join and leave, stream started and
    stopped, viewer join and leave), each with its Preview Sound button, the
    first four and then Show more sounds; a sound turned off is kept in
    `layout.json` as `disabled_sounds` and plays at no volume. A line leads
    to Notifications, where the sounds for messages are.
  - Soundboard (`soundboard.rs`, with Discord linked): the soundboard's volume
    (Discord keeps it; the slider follows a drag and what it's left at is
    sent) and Entrance Sounds, for every server or one: Choose a sound, with
    Nitro, opens the sounds Discord has as the call's soundboard does
    (`soundboard::sound_board`), a click choosing one and Remove taking it
    away. Without Nitro the button has a lock and a click on a sound only
    shows its name in the box, for this visit, saving nothing; Get Nitro
    opens Discord's shop.
- Messaging Permissions (`pages/messaging.rs`, under General after Account,
  with Discord's other pages): the spam filter's three choices; Direct
  Messages and Message requests for every server or for the one a dropdown
  chooses, which for every server asks whether the change applies to the
  servers already joined; Friend Request Permissions (Everyone, Friend of
  friends, Server members); then Ignore & Block (`pages/blocked.rs`): the
  accounts blocked and those ignored, five more at a time, each with Unblock
  or Unignore. These are the account's own settings: a change shows at once
  and goes back if Discord refuses it, and
  [the Discord docs](../discord/people.md#privacy-settings) say how they are
  read and written. Content filters, Messaging in Connected Games and the
  notices for a guardian or an age group are left out.
- System (`pages/general.rs`): Discord's order. It opens with General, Discord's three switches under
  Discord's words with SelixyYap for Discord: Automatically open SelixyYap
  when your computer starts up (where the platform can), Minimize SelixyYap
  to System Tray, saying where there's no tray, and Enable Hardware
  Acceleration, the renderer's switch: while it differs from the renderer
  drawing, when it takes effect and Restart SelixyYap. Discord's Start
  Discord minimized has no counterpart: SelixyYap starts in the tray.
  Custom Keybinds (`keybinds.rs`), as Discord's page: Add a
  Keybind, Discord's subtitle (with SelixyYap for Discord) and, while there
  are none, "You haven't added any custom keybinds yet."; then each
  keybind on the sunken ground with its action (Discord's six), its keys
  with Record keybind, its switch (off, it keeps its action and keys but
  isn't watched), a remove button, Discord's words for what the
  action does, and what the desktop gave it while the desktop runs them;
  over them, where keybinds work. Discord's other actions (Priority push to
  talk, Go Live, overlay, soundboard, clips, navigation, voice channel
  switching) and its notice that keybinds rest while the page shows have no
  counterpart. Recording takes the keys pressed
  together, wherever the keys are, up to four, showing them as they're
  pressed, and ends once they're all up again (or the focus goes);
  Escape, pressed first, stops without changing anything; on Windows
  Mouse 4 and 5 record too. Each key is its scan code as winit gives it
  (iced's key codes are winit's by name), its name and its keysym, as the
  core's `keybinds::Key` keeps it, and the keybinds are kept in
  `layout.json` as `keybinds`. While one records, keybinds rest (the root
  crate's `pause`). The root crate's watcher watches push to talk's and
  the page's as one list, started again as they change; a toggle's press
  comes as a message and mutes, deafens or switches the input mode as
  its button does. [Keybinds](../keybinds.md) has the rest.
  Default Keybinds (`pages/default_keybinds.rs`), a read-only list of the
  keys the client answers, see [keybinds](../keybinds.md), and Advanced
  (`pages/advanced.rs`) closes the page, as Discord's does: none of
  Discord's Advanced (Discord Stats, Capture Performance Trace, tabs, new
  message formatting) has a function here, so it holds SelixyYap's own:
  Open Discord links in SelixyYap (outside the preview), Allow multiple
  windows and Encode streams with the GPU.
- Accessibility, Language & Time and the Messages under Appearance share
  `pages/messages.rs`: a message as the clock and text size show it.
  Accessibility has Discord's categories, with what SelixyYap does:
  - Text Readability: the text size in chat, a slider over Discord's stops
    (12 to 24 px; 15 px unless chosen, the size the timeline is drawn at;
    older versions kept 0, 1 and 2 for small, default and large, still
    read), with the timeline's lines at 1.3 times it, and Always underline
    links, which underlines the links to web addresses in messages instead
    of only the one under the pointer.
  - Visual Density: Space Between Message Groups, a slider over 0, 4, 8, 16
    and 24 px for the space above a group's first message (the timeline's
    own look until chosen, shown as Default), which row heights follow
    (`timeline::group_gap`); and Zoom level, a slider over eleven of the
    window's zoom levels, the same zoom Ctrl and + or - steps through.
  - Reduced Motion: Enable Reduced Motion (the `animate` choice, Never) plays
    GIFs, banners and stickers only under the pointer and holds emoji still;
    without it, moving pictures play while SelixyYap has the focus, avatars
    and server icons of lists under the pointer. With Discord linked, Play GIFs when SelixyYap
    is focused, Play animated emoji and Play sticker animations (always, on
    interaction, never) are the account's `gif_auto_play`, `animate_emoji`
    and `animate_stickers`, read and written on it, each shown at once and
    put back if Discord refuses (see [Discord's
    settings](../discord/messages.md#how-things-show)).
  Language & Time has the language, then Time format: Auto, 12-hour or
  24-hour, kept on the device and on the account (`appearance.timestamp_hour_cycle`;
  the account's value replaces the device's when it differs, see
  [Dates](../discord/messages.md#dates)); under it, the clock and its
  seconds and the date's order (message times are worked out again for each).
  Messages has, in Discord's order, link previews (hidden ones leave "A
  card, hidden while link previews are off." where a card was the whole
  message) and emoji reactions (hidden on the messages, which keep them),
  then SelixyYap's own: long messages folding, boost gems in the member
  list, sharing that this account types (off, the core's typing commands go
  nowhere), mentioning those replied to, tracking taken out of links, and
  checking spelling (a switch and a switch for each language with a
  dictionary installed, see [spelling](spelling.md)).
- Plugins (Other group): adding, importing and switching on
  [plugins](plugins.md).
- Notifications (`pages/notifications.rs`): Overview (desktop
  notifications, what they say, taskbar flashing), then Sounds
  (`pages/sounds.rs`): New Message, which also sounds for a mention, with a
  Preview Sound button; New Message in the channel being read, which is
  silent there unless on; Incoming Ring, for a DM call ringing; the volume;
  and Disable All Notification
  Sounds, which turns off SelixyYap's own sounds, calls' too but not the
  ringback of a call it places, and greys
  the rows above. Each is kept on the device in `layout.json`
  (`message_sound`, `notify_selected_channel`, `ring_sound`,
  `disable_all_sounds`). Discord's Focus Mode, which greys New Message, and
  the holiday sound pack have no function here.
  Badges, where a tray runs: Enable Unread Message Badge, the unread dot
  on the tray icon, kept as `disable_unread_badge`.
  Advanced, with a Discord account linked: Show Advanced Notification
  Settings unfolds Mobile Notification Delay, 1 to 10 minutes, which is the
  account's AFK timeout (`voice_and_video.afk_timeout` in its settings, read
  and written on the account): how long nobody uses SelixyYap before it
  tells Discord it's away, which then sends notifications to the phone (see
  Discord below). Discord's other Advanced rows, the /tts ones, have no
  function here.
- Appearance (`appearance.rs` and `colour_themes/`, with Messages after it): the Theme category
  is Discord's (see [themes](../themes.md#discords-themes)): the standard
  themes, then, with a linked Discord account, the gradients (a lock on each
  without Nitro, a click showing one without keeping it, with Preview Theme
  and Unlock with Nitro above) and Custom Theme, which opens the gradient
  editor in place of the page. Under it, the App themes category: each theme as a small window in its own
  colours, as many 150 px or wider across as fit; a click shows one and
  keeps it. New theme opens the editor on a copy of the theme shown (Start
  from takes another, and its name unless it was renamed); each custom
  theme's pencil edits it. A colour's field shows its change at once, or
  says "Not a colour"; Save keeps the theme among the person's own and
  chooses it, Cancel (or leaving Appearance or Settings) shows the theme
  from before, and a saved one's Delete asks once more. Then the system
  title bar's switch, where SelixyYap can draw its own, under Direct
  messages "Show the messenger instead of the status" (`source_logos`),
  "Open a contact on its main account" (`contact_main`: a contact's row
  opens its main account's DM, else the DM with the latest message) and
  "Show the source on servers" (`server_sources`, on by default: the logo
  of Discord or of the messenger in the corner of every server's tile on
  the rail, off for none), and the profile switches, which the core is told
  of.
- Developer (above Log Out, after the groups), Discord's Developer panel:
  Developer Mode (`pages/developer.rs`), which makes menus offer Copy ID. A
  linked Discord account keeps it (`appearance.developer_mode`, see
  [messages](../discord/messages.md)) and its value shows in menus once
  Discord has sent it; the layout's `developer_mode` stands in without one.
- Discord: linking, as the sign-in screen's panel, while none is linked;
  then Unlink, hidden channels, reads marked on
  Discord, idle while away and blocked people's messages hidden. Whether
  someone is using SelixyYap (`away.rs`): a key, a click or the
  wheel counts; once nobody has for 15 s, Discord hears since when, with
  idle while away, and goes AFK and idle on its own clock, and moving
  pictures hold still until someone is back. Input while someone is using
  it costs no message, only a time noted; one timer checks it.
- Registered Games (`pages/games.rs`): Current Game, the game being played
  while the account shares it, or "No game detected"; and Added Games, the
  games named by hand, added, edited and removed, which detection takes at
  once. Detecting a game on or off, reporting one and the games Discord has
  seen are left out.
- Activity Privacy (`pages/activity.rs`, under Games & Apps): What Activity I
  Share (Share my activity, the account's game sharing, then Share when I
  come online and Share when I start streaming); and Where I Share Activity,
  sharing in new servers (all, 200 members or fewer, none) and a switch for
  each server, with Toggle All and the first ten servers before Show more,
  which says that server settings are ignored while nothing is shared. All
  of them are the account's own settings, as
  [Messaging Permissions](../discord/people.md#privacy-settings) are.
  Sharing the custom status, Activity Joining, searching and sorting the
  servers and the question that follows a change of the default are left
  out.
- About: the build with Copy version, the update switches, the releases
  (Updates in [the window](window.md#the-window-and-the-desktop)), and
  the links.

A setting that came with an update has a NEW tag after its name, and its
page's row in the list one too, until Settings leaves that page; what was
seen is kept in `layout.json` (`seen_new`), with the version a fresh
install has met (`first_version`). Which settings are tagged and when one
is new is the core's (`selixyyap_core::new_tags`); `form::new_tag` draws
it.

## In the GPUI window

The GPUI window's Settings is `crates/gpui/screens/settings`
(`selixyyap-gpui-settings`, entity `Settings`). It is a two-pane screen: a
navigation pane and a page, with the close button. Its sections, in two
groups (User Settings, then Other), are Account, Appearance, Voice & Video,
Keybinds, Notifications, Messaging and About. Opening the Account section
opens the core's profile editor (Edit Profile's, from
`crates/gpui/screens/profile`) in the page; leaving it closes the editor.
Closing Settings closes the editor and ends a theme preview, and so does
leaving Appearance. Escape closes Settings.

`src/` holds `root/` (`Settings`, its rendering and the follow-up of the
session), `pages/` and `common/`. Pages are in three folders by what they
are: `pages/appearance/`, `pages/general/` (Account's profile editor,
Messaging, Notifications, About) and `pages/inputs/` (Voice & Video,
Keybinds). `section.rs` names the sections and their groups. What a change
does, as in the iced window, is `selixyyap-settings` (`crates/common/settings`),
shared by both windows: `Desk` (the table on which a preference changes, and
the `Effect` the window still has to carry out), `pref/` (the preferences),
`look/` (themes, their editor and the cosmetics), `voice/` (the voice
settings) and `keys/`.

- Appearance (`pages/appearance/`): the Theme category (standard themes,
  gradients with their Nitro lock, App themes: see [themes](../themes.md#nitro)),
  the system title bar's switch, and the Profiles switches for effects,
  avatar decorations, nameplates, their animation, name styles, server tags
  and profile frames (`cosmetics.rs`). The App themes' editor and the own
  gradient's editor are not in this window.
- Messaging (`pages/general/chat/`): link previews, emoji reactions,
  folding long messages, boost gems, mentioning those replied to, taking
  tracking out of links and protecting against media from unknown
  conversations.
- Notifications (`pages/general/notifications/`): desktop notifications, what
  they say, taskbar flashing and the unread badge, then the sounds (New
  Message, Incoming Ring, New Message in the channel being read, the volume
  with a preview button, Disable All Notification Sounds).
- Voice & Video (`pages/inputs/voice/`): Devices lists the real microphones
  and speakers (the choice is sent as `Command::Microphone` or
  `Command::Speaker`), each with a volume slider, a Refresh Devices button and
  the switch that turns the microphone on when joining; the slider writes the
  volume into `layout.voice` with `set_volume` (`selixyyap-settings`) and
  keeps it when released. Input Profile
  is Voice Isolation, Studio or Custom, with push-to-talk, noise suppression
  (DeepFilterNet, RNNoise or none), automatic gain control and echo
  reduction. Sounds switches the calls' sounds (mute, unmute, join, leave,
  stream) and previews them. The slider (`common/controls/slider.rs`) is the
  screen's own control.
- Keybinds (`pages/inputs/keybinds/`): one row per shortcut (the action
  among those `Action::OFFERED` offers, the recorded keys, a switch and
  removal) and a button to add one. A click on a row's keys gives the focus to
  a capture area (`capture/`) which listens to key presses, releases and
  modifiers; held keys are added to a `Recorder`, which gives the shortcut
  once everything is released, and Escape on an empty capture cancels it. A
  key goes from GPUI's to a recorded `Key` (code, shown name, name for the
  portal) with `crates/common/settings/src/keys/`: `scancode.rs` gives the
  platform's code (evdev on Linux, scan code on Windows) for a physical key's
  name, and `naming.rs` the shown name and, on Linux, the portal's trigger,
  both from the `Pressed` and `Side` the two windows give. `change.rs` applies
  a `BindingChange`, shared with the iced window, to `layout.keybinds`.
- About (`pages/general/about/`): Copy version, Check for updates, the nightly
  builds switch and the links (website, GitHub, Discord).

The frame and the controls (two panes, navigation, drop-down list, texts,
layouts, switch, choice card, boxed field, button) are not in this crate:
see [the screens' shared controls](structure.md#the-screens-shared-controls).
