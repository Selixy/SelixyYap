# `discord_link.rs`

How linking a Discord account by QR code goes.

## `Progress`

How linking goes, for `Application::linking`.

## `Progress::Code`

The code to show, as the address it carries.

## `Progress::Scanned`

Someone scanned it, by their username, and confirms on their phone.

## `Progress::Captcha`

Discord wants a captcha solved, on the page at this address.

## `Progress::Linked`

The account is linked and its login saved.

## `Progress::Expired`

The code expired before anyone confirmed it.

## `Progress::Mfa`

The password was right and the account asks for a second factor: the
ticket to send the code with, and the methods the account has. `Mfa`'s
`Debug` leaves the ticket out.

## `Progress::SmsSent`

Discord sent a code by text message, to the masked number it names.

## `Progress::Fields`

Discord refused a field, each error under its field (`login`,
`password`, `code`).

## `Progress::NewLocation`

Discord wants the login confirmed from the e-mail it just sent, in its
own words, which the page shows under the login field as Discord's does.

## `Progress::Disabled`

The account is disabled, or scheduled for deletion when `deleting`;
signing in again with `undelete` restores it.

## `SignIn`

What the sign-in page sends: a password, a second factor's code, or a
request for a code by text message. It has no `Debug`, so a password
never reaches a log.
