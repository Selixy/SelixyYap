# Plugins

A plugin is a separate program SelixyYap starts and talks to. None is part
of SelixyYap: nothing of one runs, or is even looked for, until it is added
and switched on. Settings, Plugins (Other group) has a search over the known
ones, one line each, under Installed or Available. Add opens a menu: Import a
ZIP takes a plugin the person picks, when the ZIP holds a known plugin's
program. The whole plugin comes: its program, the libraries and files beside it
(the ZIP's top folder is left out), and its translations. They go to
`<data dir>/plugins/<id>/`, off. Libraries are found beside the program, on
Windows as on Linux (`LD_LIBRARY_PATH`). Add on a plugin
that isn't kept looks for its program beside SelixyYap, in the plugins folder
or on the PATH. No download yet: the catalogue comes later.

## The messengers

WhatsApp, Messenger, Instagram and LinkedIn are plugins too (`selixy-whatsapp`,
`selixy-messenger`, `selixy-instagram`, `selixy-linkedin`). Each speaks the
messenger protocol (`Protocol::Messenger`) and is run by the core
(`docs/bridges.md`), not by the client; the client only switches it on or off,
and tells the core (`Action::BridgePluginChanged`). Its data lives in its own
folder, `plugins/<id>/`, so switching a plugin off keeps its conversations on
this computer and removes nothing.

## The space

`crates/selixyyap-iced/src/engine/bridge/plugins/` holds what every plugin shares:

- `Plugin`: id, name, a sentence of description, the binary's name, the
  protocol it speaks, how to use it. `plugins::known()` lists them; a new
  plugin is one more entry and, if its protocol is new, one more `Protocol`
  with its adapter beside `words.rs`.
- `Kept` (`layout.json`, key `plugins`, by id): the binary found when it was
  added, and whether it is on. `Status` (not added, added and off, on,
  binary gone) is derived from it.
- `Plugins` (a field of `App`): the programs running. Started by the first
  thing that needs one, never polled, stopped when switched off (the root's
  `Pref::Plugins`) and dropped with the app.
- `find`: where a binary is looked for, in this order: next to the
  executable, `<data folder>/plugins/`, the `PATH`. Nothing is downloaded or
  built by SelixyYap; when it isn't found, the card says where to put it.

Settings, Plugins shows a card for each: its name, what it does, its status
and the binary's path, then **Add** (looks for the binary and keeps it,
off) and, once added, the **Enable** switch with what the plugin does for
you. The setting that used to be Messages' Complete words is that switch.

## SelixyFastWrite (word prediction)

[SelixyFastWrite](https://github.com/Selixy/SelixyFastWrite) is the word
prediction, a project of its own (a Rust library and the `selixy-fast-write`
binary, GPL-3.0-or-later; its lists are CC BY-SA 4.0). To use it, build it
(`cargo build --release`) and put `target/release/selixy-fast-write` next
to the SelixyYap executable, in `<data folder>/plugins/` or on the `PATH`,
then Settings, Plugins, Add, Enable. The data folder given to it is
`<data folder>/plugins/selixy-fast-write/`, where it keeps what it learns.

### Protocol

JSON lines on the binary's stdin and stdout (`plugins/words.rs`,
`plugins/process.rs`); the full protocol is SelixyFastWrite's
`docs/protocol.md`. SelixyYap sends `hello` (the answer must carry
`protocol: 1`), `suggest` (text, caret in bytes, the spelling languages, the
language chosen with Alt+Left and Alt+Right if any) as the caret moves, and
`learn` (the text) when a message is sent. One reader thread forwards the
lines, so waiting for an answer blocks and never polls; an answer later
than 250 ms (3 s for the first, which reads the lists) is let go, and a
plugin that fails isn't started again for ten seconds. Each request has an
id; a late answer to an earlier one is dropped.

### The bubble

With the plugin on, while you write, a small bubble just over the word
proposes up to three words: the word being typed, finished or corrected,
and, right after a space, the words you usually write next. It covers the
composer, a message's edit, a thread's composer and the New Thread and New
Post forms, beside [spelling](spelling.md).

- From two letters on, the bubble lists the likeliest words for them,
  slips and missing accents forgiven.
- Tab takes the lit word and puts it in place of the whole typed word, the
  first letter's case kept. Alt+Down and Alt+Up light the next or the
  previous one, going round; a click takes one; Escape closes the bubble
  until the word changes. With more than one spelling language chosen,
  Alt+Right and Alt+Left change the language of the words (all of them
  mixed, then each one, going round), named over the words (`FR`, `EN`, or
  `FR · EN` when mixed); the choice lasts for the session. Every other key,
  the arrows among them, keeps its work in the field (Up in an empty
  composer still edits the last message; Alt+Up with no bubble still steps
  into the messages).
- None of it for a link, a mention, an emoji name, a channel, a command,
  code between backticks or a word touching a digit, nor while a command is
  written. The lists of `@` and `#` mentions, `:emoji` and `/` commands come
  first: the words show only when none of them is open (`suggest.rs`,
  `Shown::Words`), and Tab, Enter and the arrows then belong to that list.
- Switched off or absent, there is no bubble and no prediction code runs.

`Field::bubble` (`crates/selixyyap-iced-kit/src/bubble.rs`) opens the popup in
iced's overlay layer, its left edge at the word's start as the field's
text layout places it, its foot above the line (below it when there is no
room), as wide as the longest word. The content is built by `suggest.rs`
(`bubble`): a rounded raised panel with Discord's popout shadow, three
26 px rows each holding its word centred in a box of the row's height, the
lit row highlighted and showing `Tab`, the language label over them. The
words come from `words_moved` (`suggest.rs`), which asks the plugin.

### What it learns

Each message sent (the composer and the thread's) is sent to the plugin,
which keeps what it learns in its own folder, on this computer. Nothing
leaves the machine. Messages of encrypted rooms teach it too, in clear in
that folder.

### Latency

The call is a round trip on two pipes. Measured with the real binary:
`cargo test -p selixyyap-iced --profile fast plugins -- --ignored --nocapture`
with `SELIXY_FAST_WRITE_BIN` set (see the commit message for the numbers).
