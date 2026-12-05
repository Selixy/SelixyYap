# `safety.rs`

Safety Setup: what members must have done before they may talk, whose
images Discord filters, and whether moderators need two-factor
authentication. As in Discord's client, each choice is saved as it's
made, without the bar: the first two with `PATCH /guilds/{id}`, the
last with `POST /guilds/{id}/mfa`.

## `HIGHEST_VERIFICATION`

The highest verification level, a verified phone.

## `FILTER_ALL`

The explicit content filter's widest, everyone's images.

## `SafetyChoice`

A choice on Safety Setup.

## `SafetyChoice::Verification`

0 none to 4 a verified phone.

## `SafetyChoice::ContentFilter`

0 no one's images, 1 those without roles, 2 everyone's.

## `SafetyChoice::RequireMfa`

Moderators need two-factor authentication.

## `MfaRule`

Who may change whether moderators need two-factor authentication, as
Discord's client decides.

## `MfaRule::May`

The owner, with two-factor authentication on.

## `MfaRule::OwnerWithoutMfa`

The owner, without it.

## `MfaRule::NotOwner`

Anyone else.

## `SafetyPage`

Safety Setup, and a choice Discord is taking.

## `SafetyPage::settings`

What Discord has.

## `SafetyPage::community`

A Community server, where Discord takes away the lowest choices.

## `SafetyPage::verification`

The verification level shown: the one Discord is taking, or its own.

## `SafetyPage::offers_verification`

Whether Discord offers a verification level: a Community server
can't have none.

## `SafetyPage::offers_filter`

Whether Discord offers a filter: a Community server filters
everyone's.

## `SafetyPage::mfa_lock`

Why the two-factor switch can't move, as Discord's client says it,
if it can't: a Discoverable server keeps it on.

## `SafetyPage::choose`

What a choice sends, if Discord offers it and it changes anything.
