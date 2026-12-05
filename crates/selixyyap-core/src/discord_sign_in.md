# `discord_sign_in.rs`

Signing in to Discord with an e-mail or phone number and a password, as
the login page of Discord's web client does, through
`selixyyap_discord::sign_in`. It reports on the same channel as linking by
QR code, so the window follows both the same way.

## `start`

Sends what the sign-in page asked for and reports Discord's answer: the
login, saved by `token::store` (the account is added and made active), a
second factor to ask for, errors under the fields, an e-mail to check, a
disabled account. A captcha opens on a page of this machine, as for the QR
code, and the request goes again with its solution.
