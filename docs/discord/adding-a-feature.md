# Adding a Discord feature

A Discord feature runs through every layer, from the HTTP call to the
window. Take them in this order, and build and test each layer that
has tests before the next. "List the people you blocked"
(5ebf7bc) and "Leave a group DM" (a5d1904) are small commits that show the
whole path.

1. **Find what Discord does.** The endpoint, payload and gateway event are
   on https://docs.discord.food. What its client shows and sends around
   them (which menu lists it, defaults, dialogs, query flags such as
   `silent`) is only in Discord's web bundle; see the area doc for what
   SelixyYap already matches.
2. **The call and the state, in `crates/selixyyap-discord`.** The request
   goes in `src/api.rs`, wrapped by a method on `Discord` in
   `src/service.rs`. Anything the UI shows from the gateway is a field of
   `Snapshot` (`src/service.rs`), filled by the tracker
   (`src/service/tracker.rs`), with a test in the tracker's `mod tests`.
3. **The command and its answer, in `crates/selixyyap-core/src/chat.rs`.**
   Add a `DiscordCommand` variant, and an `Event` that says whether it
   worked. `discord_text/commands.rs` passes a command through each module's
   `command` in turn; handle it in the module of its area
   (`discord_text/account.rs`, `people.rs`, `server_settings.rs`...), which
   spawns the call and sends the event.
4. **The app, in `crates/selixyyap-core/src/application`.** An `Action` (in
   `application.rs`) for what the person does, state in `AppState` for a
   dialog or list, and the handling of the event, in the module of its area.
   A snapshot field reaches `AppState` in `discord_account.rs`. Test it in
   its area's file in `application/tests/`, which drive `Application` with
   snapshots and actions; `application/tests.rs` has what they share.
5. **A menu item, if it's one.** The variant and which menus offer it are
   in the core's `application/rooms.rs`, tested by
   `menus_offer_what_fits_their_conversation_or_server` in
   `application/tests/menus.rs`. The window's menus are in `crates/gpui/zones/nav`
   and `crates/gpui/kit`, which draw what the core offers.
6. **The window, in `crates/gpui`.** A view observes the `Session` entity and
   reads the core's state (`AppState`) each time it draws, so a field of
   `AppState` needs no copy on the way. What the person does is an action of
   the area, which the view sends to the `Session`; the `Session` dispatches
   the `Action` through the `Client`. A dialog or panel that opens over the
   window is a screen in `crates/gpui/screens`. `docs/architecture.md` has the
   path in full, [how the client is built](../client/structure.md) lists the
   crates, and `scripts/ui-session` shows it running.
7. **The docs, in the same commit.** The section of the area doc
   (`docs/discord/*.md`), the status table in [README.md](README.md), and
   the root README's feature list, taking it out of "Not there yet" if it
   was there.
