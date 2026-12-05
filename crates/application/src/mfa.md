# `mfa.rs`

The prompt Discord's client shows when Discord holds a request back for
two-factor authentication: Discord offers its methods, the person
confirms with one, and the request goes again. Several requests held at
once each get a prompt, one after another. See "Two-factor
authentication" in docs/discord/server-settings.md.

## `MfaPrompt`

A prompt for a request Discord holds back.

## `MfaPrompt::id`

The prompt's id, as the Discord service knows it.

## `MfaPrompt::methods`

The methods Discord offers, in its order.

## `MfaPrompt::method`

The method being used; none while choosing another, as Discord's
"Verify with something else" lists them.

## `MfaPrompt::code`

The code, password or backup code as written.

## `MfaPrompt::phone`

Where Discord texted a code, once it did.

## `MfaPrompt::busy`

Waiting for Discord to take the confirmation.

## `MfaPrompt::warned`

A backup code was chosen past Discord's warning, "Slow down! Are you
sure?", which shows first each time it's chosen.

## `MfaPrompt::warning`

Whether Discord's warning before a backup code shows.

## `MfaPrompt::usable`

The methods SelixyYap can confirm with: all but a passkey, which needs
Discord's app.

## `MfaPrompt::answer`

The code as Discord takes it: a backup code without its dashes, the
rest as written without spaces at its ends.

## `MfaPrompt::ready`

Whether the code is one Discord could take, as Discord's client
checks before sending: six digits from an app or a text, eight to
eleven characters of a backup code, any password.

## `Application::mfa_prompt`

The prompt showing: the first of those waiting.

## `Application::mfa_required`

Discord held a request back: a prompt opens, at the first method
SelixyYap can use. A text goes out as Discord's client sends one when
it starts there.

## `Application::choose_mfa`

Uses another method, or with none lists them.

## `Application::resend_mfa`

Has Discord text the code again.

## `Application::confirm_mfa`

Confirms with the code, or past the warning before a backup code.

## `Application::cancel_mfa`

Closes the prompt; the request waiting on it fails, and the next
prompt shows.

## `Application::next_mfa`

The prompt that shows once another closed: a text goes out for it
if it starts there.
