# `sign_in.rs`

Signing in to Discord with an e-mail or phone number and a password, as
the login page of Discord's web client does, beside the QR code.

## `DiscordSignIn`

The sign-in form: whether a request is out, the step it is at, the errors
Discord gave under each field (an empty message is a field left empty),
an error for the whole form, the captcha page opened, and the masked
number a text message went to.

## `SignInStep`

The password, a second factor (with the method chosen among those the
account has), or a disabled account to restore. A login from a new place
stays at the password, Discord's words under the login field.

## `DiscordSignIn::error`

The error to show under a field, by Discord's name for it (`login`,
`password`, `code`).

## `Application::sign_in`

Sends a password, a code or a request for a text message, unless one is
out or a field is empty. It needs no linked account, or an account being
added.

## `Application::confirm_sign_in_code`

Sends the code typed at the second factor step, with the method chosen.

## `Application::choose_mfa_method`

Switches the second factor's method; text messages ask Discord to send
the code the first time.

## `Application::signing`

Follows Discord's answer. A login is saved by then, as for the QR code,
and the session starts or moves to the new account.
