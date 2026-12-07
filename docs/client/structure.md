# How the client is built

The window is in GPUI, `crates/gpui`, on the core (`Action`s, `AppState` and the
backend's events).
Each area is a view that receives the `Entity<Session>`
(`crates/gpui/zones/session`), observes it and sends it its actions. Its crates:

| Folder | Crate | What it is |
| --- | --- | --- |
| `app/` | `selixyyap-gpui` | The window's library, which `selixyyap` runs (and `selixyyap-gpui`, a thin binary on it): arguments, data folder, the window, sign-in and the zones |
| `kit/` | `selixyyap-gpui-kit` | The theme, the grounds, the layout and generic elements (`Button`, `Modal`, `Menu`…) |
| `chat/` | `selixyyap-chat` and its `core`, `text`, `people` | Rendering messages, pictures, texts, avatars, names, badges and plates |
| `zones/` | `selixyyap-gpui-session`, `-signin`, `-nav`, `-conversation`, `-side`, `-words` | The session, sign-in, the rail, sidebar and account panel, the conversation, the member list, search, pins, profile cards, threads and the viewer, the word bubble |
| `screens/` | `selixyyap-gpui-call`, `-dialogs`, `-profile`, `-settings`, `-server-settings`, `-screens-common` | The screens that take the window's place or open over it |

What the window reads from the core without drawing it is in
`crates/common/`: among others `settings` (`selixyyap-settings`: what changing
a setting does), `server_settings` (`selixyyap-server-settings`: what a server's
and a channel's settings show), `profile` (`selixyyap-profile`: the effect, frame
and nameplate, the profile shown, the profile editor's drafts, name style and
status) and `theme` (colours, gradients and their `backdrop`, see
[themes](../themes.md#discord-client-themes)). The window draws that data
with its own elements.

### The screens' shared controls

`crates/gpui/screens/common` (`selixyyap-gpui-screens-common`) is the frame and
the controls that Settings and Server settings share; each re-exports it in its
own `src/common/`, and its pages import `crate::common::…`. It holds:

- `ui/`: `Ui<S>`, what a page reads to draw itself (the screen, the core, the
  chat context, the render context) and `Handle<S>`, which makes a click an
  action of the core (`send`) or a change of the screen (`act`), and changes
  the stored layout (`modify`, `store`); both are generic over the screen `S`,
  which gives an alias (`Ui<'a>`, `Handle`).
- `parts/`: the titles, notes, errors, labels and the layouts (stack, page,
  row, separator, titled group).
- `controls/`: a compact button, the boxed field, `Toggle` (a label, its note
  and its switch), the checkbox, the single-choice card and `tri_state`
  (deny, neutral, allow).
- `frame/`: `Sheet`, the two panes (navigation and a scrolling page, with the
  close button and, optionally, a bottom bar; `view_filled` fills the height
  without a global scroll, the page scrolling its own lists), the navigation,
  and `menu/`, the drop-down list, which the screen opens and closes by
  implementing the `MenuHost` trait.

Settings adds its slider; Server settings adds its text fields, the
confirmation box, the unsaved-changes bar and its images.

