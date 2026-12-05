# `discord_link.rs`

Linking a Discord account by QR code, or by a token the person pastes,
beside the chat backend, so a build without Matrix can link before
anything else runs. The login goes into the OS credential store; see
`selixyyap_discord::remote_auth`.

## `start`

Starts linking an account on `runtime`: by QR code, or with `token`
when the person pasted one. Its progress arrives on the receiver until it
ends, and dropping the task stops it.

## `with_token`

Links the account a pasted token belongs to, once Discord accepts it.

## `run`

Links an account, telling `progress` how it goes until it ends.
