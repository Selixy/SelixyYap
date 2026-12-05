# `wishlist.rs`

Someone's wishlist, from `GET /wishlists/{id}`, which Discord's client asks
for both its own account's and others'. `wishlist_settings` in a profile
holds the ids, by which `{updated_at, visibility}`; `POST
/users/@me/wishlist/items` only adds, so SelixyYap never sends it.

## `PREMIUM`

Discord's numbers for what an item is, `sku_product_line`.

## `DECORATION`

Discord's numbers for the kinds of collectible, `type` on one's `item`.

## `Place`

Where a wishlist is, as a profile says.

## `Place::private`

Only its owner may see it.

## `place`

The wishlist in a profile, the first as in Discord's client.

## `Item`

An item on a wishlist.

## `Item::picture`

The address of its picture. Nitro has none: Discord's client draws its
own.

## `parse`

The items in an answer from `GET /wishlists/{id}`, or none if it holds no
`wishlist_items`.

## `collectible_picture`

A collectible's picture, from its SKU: a bundle's own, else the picture of
the first thing in it that has one.

## `collectible_item_picture`

The picture for a collectible's item, by its kind, as Discord's client finds
it.

## `decoration_still`

A decoration's still, by its asset, as Discord's client shows one on a
wishlist: `passthrough=false` flattens an animated one to a frame.

## `shop_asset`

A still of something from Discord's shop.

## `store_picture`

A game's item's card: its picture from its application's store assets.

## `text`

A text field that may be missing, null or empty.

## `tests::each_kind_of_item_has_its_name_and_picture`

What the client's `WishlistItem` classes read for each kind.
