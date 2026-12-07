# The client

SelixyYap's window is `crates/gpui`, written in GPUI. It drives `selixyyap-core`
through `Action`s, `AppState`, effects and the backend's events
([architecture](../architecture.md)), so drafts, sending, the member list and
voice are the core's and the window draws them. The `selixyyap` executable is
the program: the commands that need no window, then the window.

The pages below were written for the previous window, an iced one that is gone.
They still tell what each part does as Discord's client does it, and each has
an "In the GPUI window" section where the window differs; where a page names a
module that doesn't exist, the code under `crates/gpui` and its READMEs are
right.

How it works, one doc per part:

| Doc | What it covers |
| --- | --- |
| [The window and the desktop](window.md) | Building and running, the commands, the desktop |
| [Rail and sidebar](navigation.md) | Servers and folders, channels and DMs, the account's card |
| [Header and timeline](timeline.md) | The conversation's header, messages, grouping, Markdown, pictures, reactions, selection |
| [Writing](writing.md) | The composer, uploads, the expression picker, apps' forms and commands |
| [Spelling](spelling.md) | Underlining misspelled words in the message fields, the dictionaries, the menu, the settings |
| [Plugins](plugins.md) | The Plugins settings page, the word prediction bubble and its keys, and [writing a plugin](../plugins/writing.md) |
| [Forums and threads](threads.md) | Forum channels, threads beside a channel |
| [People and sign-in](people.md) | The member list, profiles, friends, menus, linking an account |
| [Calls](calls.md) | Voice channels, DM calls, cameras and streams |
| [Settings](settings.md) | The account's settings |
| [Server and channel settings](server-settings.md) | A server's and a channel's settings |
| [Dialogs](dialogs.md) | Questions, forms and their frames |

How it's made:

| Doc | What it covers |
| --- | --- |
| [How the client is built](structure.md) | The GPUI crates and the screens' shared controls |
