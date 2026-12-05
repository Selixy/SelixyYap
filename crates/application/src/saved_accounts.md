# `saved_accounts.rs`

The Discord accounts saved on this device, five at most as in Discord:
the switcher on the account card, the window that manages them, adding
one without signing out of the active one.

## `Application::linked`

A login was saved, by QR code, token or password. Added beside the active
account, the session moves to it; otherwise it starts.

## `Application::add_account`

Shows the sign-in page over the window to add an account, or closes it.
Nothing opens past five accounts.

## `Application::switch_account`

Moves the session to another saved account: the backend ends the one
running without signing out, moves to its data folder and connects it.

## `Application::forget_account`

Signs an account out: the active one as `Action::UnlinkDiscord` does,
another from its own login.

## `Application::name_account`

Keeps the active account's username and avatar with it once they are known,
for the switcher.

## State

`AppState::discord_accounts` and `AppState::discord_active` come from the
backend (`Event::DiscordAccounts`); `adding_account` shows the sign-in
page over the window, `manage_accounts` the window that manages them.
