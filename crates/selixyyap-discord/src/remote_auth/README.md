# `remote_auth`

Linking an account by QR code, through Discord's remote login gateway, as
the login page of Discord's web client does. SelixyYap makes an RSA key and
hands Discord its public half. Discord proves it can reach SelixyYap by sending
a nonce encrypted to the key, then gives a fingerprint, which the code
carries as `https://discord.com/ra/{fingerprint}`. Scanning it with the
phone app sends who scanned, and confirming there sends a ticket, which
`POST /users/@me/remote-auth/login` trades for the login, encrypted to the
key again. The gateway closes the connection after a couple of minutes
without a scan, and a new code needs a new connection.

## `KEY_BITS`

The key size Discord's web client uses.

## `Step`

How far linking got.

## `Step::Code`

The code to show, as the address the phone app scans.

## `Step::Scanned`

Someone scanned it, and their app asks them to confirm.

## `Step::Captcha`

They confirmed, and Discord wants a captcha solved first: the page
with it, to open in the browser.

## `Stopped`

Why linking stopped without a login.

## `Stopped::Expired`

The gateway closed the connection, as it does a while after the code
shows. A new link shows a new code.

## `Stopped::Cancelled`

The person said no on their phone.

## `link`

Links an account: tells `step` what to show as it goes, and returns the
login once the person confirms on their phone. Errors are [`Stopped`]
when the code expired or the person said no.

## `trade`

Trades a confirmed login's ticket for the login, showing Discord's
captcha when it asks for one. The login service hears heartbeats while
someone solves it, as it would while the code shows.

## `reply.rs`

`reply` reads one message of the login service and says what to do
with it, without the network: answer it, show a step, trade a ticket or
take the login. `tests.rs` plays the whole exchange with a real key.

## `decrypt`

Something Discord encrypted to the key, from base64.

## `scanned`

Who scanned, from `id:discriminator:avatar:username`.
