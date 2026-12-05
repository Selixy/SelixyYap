# `components.rs`

A message's components: the buttons and menus apps put under a message,
and the cards of text, pictures and files that make up a message sent
with the `IS_COMPONENTS_V2` flag, as Discord's own notices are. See
<https://docs.discord.food/resources/components>.

The tree flattens into [`Card`]s of [`Row`]s, nested no deeper than the
UI draws: a container is a card, and components outside one share a card
without a frame. Pictures and files go among the message's attachments,
placed by a slot their row names, as embeds' do.

## `IS_COMPONENTS_V2`

The message flag of a message made of components alone, without content
or embeds.

## `LARGE`

The separator spacing that leaves a large gap.

## `THUMBNAIL_SIZE`

The size a section's thumbnail is downloaded at: twice what it shows at,
for high-DPI displays.

## `Card`

A container, or a run of components outside one.

## `Card::framed`

A container's, which shows framed, with its accent bar when it has
a colour.

## `Card::texts`

The Markdown of its texts, in order.

## `Row::Text`

Discord Markdown with mentions still as `<@id>`, and what a section
shows beside it.

## `Row::Media`

The attachments placed [`Shown::Component`] with this slot: a
gallery's pictures, or a file.

## `Row::Separator`

A gap, and with `divider` a line across it.

## `Row::Select`

A menu, by what it shows before it's opened: the options picked by
default, or its placeholder.
A select menu, by the options it picks by default or its
placeholder; `kind` is its component type, 3 for its own options and
5 to 8 for users, roles, both or channels, of `channel_types`.

## `Row::Unknown`

Components of a kind SelixyYap can't show, one or more.

## `Beside`

What a section shows beside its text.

## `Beside::Thumbnail`

The picture placed [`Shown::Component`] with this slot.

## `Button::emoji`

In Discord's markup: the emoji itself, or `<:name:id>`.

## `Button::url`

Where a link button leads.

## `Button::custom_id`

What its app knows it by, when using it asks the app.

## `Button::sku_id`

What a premium button offers in its app's store.

## `SelectOption`

An option of a string select menu.

## `SelectOption::emoji`

Shown before its label, in Discord's markup, as a button's.

## `Parsed`

A message's components as cards, and their pictures and files as
attachments, placed by slot.

## `Parsed::slot`

The slot the next row's media takes.

## `Parsed::row`

Adds `component`'s row to `rows`, unless SelixyYap can't show it.

## `text`

A text display's Markdown, when it has any.

## `button`

A button as it shows. Premium buttons name a purchase in Discord's store.

## `emoji`

A partial emoji object in Discord's markup: the emoji itself, or
`<:name:id>`.

## `select`

A select menu, by the options it picks by default or its placeholder.

## `media`

A picture or video of a gallery or thumbnail, from its unfurled media
item, fitted into `size`. Discord's proxy must have it.

## `file`

A file component's attachment, which shows as a file card.
