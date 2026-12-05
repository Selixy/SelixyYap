# `gift.rs`

Gifts one Discord account gives another, such as Nitro: the codes in
the links people send, what a gift shows before it is redeemed, and
redeeming one. Discord's client resolves a gift with
`GET /entitlements/gift-codes/{code}` and redeems it with
`POST /entitlements/gift-codes/{code}/redeem`; see
https://docs.discord.food/resources/entitlement#gift-code-object.

## `code`

The gift code a link carries, as Discord's client reads it: letters,
digits and dashes, with the dashes that may group them dropped. SelixyYap
takes eight to thirty-two letters and digits, which Discord's gift codes
fall within; a shorter word after `/gifts/` stays an ordinary link.

## `PAYMENT_SOURCE_REQUIRED`

The gift code flags that keep a gift from being redeemed with a click:
it needs a payment source, or it's from a promotion, which Discord's
client redeems only on its promotion page.

## `Preview`

What a gift shows before it is redeemed, from
`GET /entitlements/gift-codes/{code}` with its subscription plan.

## `Preview::name`

What the gift grants, such as "Nitro", by the name of its SKU, or
of its plan when Discord names no SKU.

## `Preview::plan`

The subscription plan it grants, such as a month of it, by the
plan's name, when the gift is one.

## `Preview::gifter`

Who made the gift, by the name Discord shows for them, when it
says.

## `Preview::redeemed`

This account has redeemed the gift already.

## `Preview::spent`

Every use of the gift has been redeemed, by anyone.

## `Preview::in_discord`

Only Discord can redeem the gift: it needs a payment source, or
it's from a promotion.

## `Preview::of`

The preview of a gift code object; none for an answer without a
code.

## `Preview::redeemable`

Whether this account may still redeem the gift here: it hasn't, no
one has used it up, and it needs nothing only Discord can do.
