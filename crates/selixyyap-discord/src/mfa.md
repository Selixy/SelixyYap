# `mfa.rs`

Two-factor authentication for a request Discord holds back until it's
confirmed, as Discord's client does it: Discord answers 401 with code
60003 and a ticket; the person confirms with one of the ticket's
methods, which `POST /mfa/finish` turns into a token; the request goes
again with the token in `X-Discord-MFA-Authorization`. Discord asks this
of moderation in a server that requires 2FA for it, and of an owner's
own actions, such as deleting the server. The client keeps no token: each
request Discord holds back asks again.

## `MFA_REQUIRED`

Discord's code for a request that needs two-factor authentication.

## `INVALID_MFA`

Discord's code for a code, password or backup code it didn't take.

## `Method`

A way to confirm, as the ticket offers them, in the order Discord gives.

## `Method::Webauthn`

A passkey or security key, which needs a browser; SelixyYap can't.

## `Method::Totp`

A code from an authenticator app.

## `Method::Sms`

A code Discord texts, once asked to.

## `Method::name`

The method's name in `POST /mfa/finish`.

## `Required`

Discord held a request back until it's confirmed: the error a refused
request carries at its root, for [`crate::service::Discord::stepping_up`].
Its `Debug` leaves the ticket out.

## `Required::from_body`

The ticket in a 401's body, as `{"code": 60003, "mfa": {...}}`
carries it; methods SelixyYap doesn't know are dropped, as Discord's
client drops them.

## `TOKEN`

The token `POST /mfa/finish` gave, for the requests a confirmed
action sends again.

## `with_token`

Runs `work` with its requests carrying `token`.

## `token`

The token the running request carries, if it's sent again after
confirming.

## `Answer`

What the person did with a prompt.

## `Answer::Token`

Confirmed: the token to send the request again with.

## `Prompts`

The prompts waiting for the person, by id: the ticket each confirms, and
the request waiting on it.

## `Prompts::ask`

Waits on a new prompt for `ticket`, by its id.

## `Prompts::ticket`

The ticket of a prompt still waiting.

## `Prompts::answer`

Ends a prompt with the person's answer.
