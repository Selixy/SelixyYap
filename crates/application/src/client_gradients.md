# `client_gradients.rs`

What the account may choose among Discord's gradients. See docs/themes.md.

## `Application::vice_city`

Where Vice City, the campaign's gradient, stands for the account now:
offered, offered but locked, or not there.

## `Application::gradient_locked`

Whether the account can't keep this gradient: it lacks Nitro, or it is
Vice City and the campaign has locked it for the account.

## `Application::client_gradient`

The gradient of the client theme the window shows, as Discord's client
paints it for the dark or the light theme: its overlays, base and text
colours and amounts differ between the two.

## `Application::previewing_client_theme`

Whether the window shows a client theme the account can't keep: a
preview, which ends when the person leaves the theme choice.
