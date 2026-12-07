# `gift.rs`

A Discord gift, such as Nitro, that a clicked gift link opens. The
gift is looked up and shown first; redeeming it waits for the click,
as joining a server by an invite does, and a gift this account
redeemed, or anyone used up, offers nothing to redeem. A gift only
Discord can redeem, one that needs a payment source or is from a
promotion, offers its link in the browser instead.

## `GiftDialog`

The gift dialog, while it's open.

## `GiftDialog::code`

The code of the gift looked up or shown.

## `GiftDialog::preview`

What the gift shows, once Discord answered.

## `GiftDialog::room`

The room its link was opened in, which redeeming names.

## `GiftDialog::redeemed`

This account redeemed the gift, from this dialog or one closed
while it was redeeming.

## `Application::open_gift_link`

Opens the dialog for a clicked gift link, by its code, and looks
the gift up.

## `Application::redeem_gift`

Redeems the gift the dialog shows, when it still can be.

## `Application::open_gift_in_browser`

Opens the gift's link in the browser, for a gift only Discord can
redeem, and closes the dialog.
