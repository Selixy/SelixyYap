# Plugins

A plugin is a separate program that talks to SelixyYap through the
[plugin contract](../plugins/writing.md). Three rules hold:

- Without a plugin added and switched on, SelixyYap is the Discord client and
  nothing else: no element, setting, key, process or file of a plugin feature.
- A plugin only talks to the contract, and is given only what the
  capabilities it declares ask for.
- SelixyYap's code knows no plugin by name
  (`crates/common/plugins/tests/vanilla.rs` checks it).

## The page

User settings, Other, Plugins. It has a search (name, id, description) over
the plugins described under `<data folder>/plugins/`, listed under Installed
or Available, one row each: name, id, description, the program's path once
added, the state (Not added, Off, On, File missing), then Add or the Enable
switch. With no description there, both lists are empty.

- **Add** on a row keeps the program beside the description file, off. When it
  isn't there, the row says where to put it. Nothing is downloaded or built.
- **Add** at the top opens a menu with Import a ZIP: the ZIP must hold a
  program and its description file. The folder holding them is copied whole
  (libraries, files, `lang/`) to `<data folder>/plugins/<id>/`, off. A file
  may be 512 MiB at most, the whole 2 GiB.

## What is kept

`layout.json`, key `plugins`, by id: `binary` (the path kept) and `active`.
The translations of the plugins that are on are read from
`<data folder>/plugins/<id>/lang/<code>/LC_MESSAGES/*.po`.

Only one plugin of a capability is on: switching one on switches the others
off. Messengers are the exception: any number may be on together.

## Messengers

A plugin of capability `messenger` carries the conversations of another
network ([bridges](../bridges.md)). Once it is on, its account is under its
row: the state (Not linked, Linking, Connecting, Connected, Disconnected) and
Link. Link first warns of the risk for the account, then shows what the network
asks: a code to scan, or a field (code, name and password, cookies, PIN).
Once linked, Reload conversations and Unlink take its place. Switching the
plugin off stops its program and keeps the account linked.

## Completion while typing

With a plugin of capability `words` on, while you write in the composer, a
message's edit, a thread's composer or the message of a new thread or forum
post, a small bubble just over the word shows what it proposes. The bubble
takes at most three words.

- Tab takes the lit word and puts it in place of the whole typed word, with
  a space after it. A click takes one too.
- Alt+Down and Alt+Up light the next or the previous one, going round.
- Escape closes the bubble until the word changes.
- With more than one spelling language, Alt+Right and Alt+Left change the
  language of the words (all of them mixed, then each one, going round),
  named over the words (`FR`, `EN`, or `FR · EN` when mixed). The choice
  lasts while the field lives.
- Every other key keeps its work in the field: Enter sends, the arrows move.
- The lists of `@` and `#` mentions, `:emoji` and `/` commands come first:
  the words show only when none of them is open, and Tab then belongs to the
  list. Nothing is asked while a command is written.

## Learning

With a plugin of capability `learn` on, each message sent from the composer or
a thread is given to it. Commands and edits are not.

## Processes

The calls run on a background thread, never on the window's. A program starts
at the first request. An answer later than 250 ms (3 s for the first) is
cancelled, and a plugin that fails isn't started again for ten seconds. It
stops when switched off, or with SelixyYap: its input closes, and it is killed
if it is still there 200 ms later.

## Where the code is

- `crates/common/plugins`: the contract, the catalogue, the state, finding and
  importing.
- `crates/common/words`: the plugins' processes and the bubble's state.
- `crates/gpui/zones/words`: the bubble and its keys.
- `crates/protocol/bridges`: the messengers' processes.
- `crates/gpui/zones/session`: the processes the fields share, and learning.
- `crates/gpui/screens/settings/src/pages/general/apps/plugins`: the page.

## Checking a real word predictor

[SelixyFastWrite](https://github.com/Selixy/SelixyFastWrite) is a separate
project. The test below runs its binary through the host:

```sh
SELIXY_FAST_WRITE_BIN=/path/to/selixy-fast-write \
  nix develop path:./nix --command cargo test -p selixyyap-words -- --include-ignored
```
