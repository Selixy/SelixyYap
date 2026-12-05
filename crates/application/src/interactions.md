# `interactions.rs`

Bots' buttons, select menus and the forms they open, used as this
account; see docs/discord/messages.md, "Bots' buttons, menus and forms".
While a control waits for its bot, its message's other controls wait
too, as Discord's client queues one interaction a message; other
messages' controls can still be used.

## `NO_ANSWER`

What a message says under its controls when its bot didn't answer in
time, as Discord's client.

## `Interactions`

The interactions sent and not yet answered, oldest first, by nonce.

## `Pending`

What an interaction was sent from.

## `Pending::control`

The message whose control was used; none for a form submitted or a
command sent.

## `Pending::guild`

The server it was in, which a form it opens may leave out.

## `Interactions::busy`

Whether a control of the message `item` waits for its bot, which
holds back the message's other controls, as in Discord's client.

## `Interactions::newest_busy`

The message whose control was used last and still waits, for the
window; the core holds back any.

## `Interactions::nonce`

A nonce for a new interaction: a snowflake for now, as Discord's
client sends, one past any still in use from the same millisecond.

## `Interactions::pretend_sent`

Takes `nonce` as a form submitted in `guild` that waits for Discord,
as a test's start.

## `Interactions::command_sent`

Takes `nonce` as an app's command sent in `guild`, whose answer may
be a form.

## `Interactions::finish`

Ends the interaction `nonce`, if this account sent it and it was
pending.

## `SelectChoice::emoji`

Shown before its label: the emoji itself, or a custom one by
`:name:`; empty for none.

## `SelectMenu::initial`

The values picked when it opened: a menu of several options sends
when it closes only if they changed.

## `ModalField`

A field of a bot's form: a text input ([`TEXT_INPUT`]), a select menu
(3, 5-8), text to read ([`TEXT_DISPLAY`], Markdown in `value`), files
([`FILE_UPLOAD`]), options to pick one of ([`RADIO_GROUP`]) or some of
([`CHECKBOX_GROUP`]), a [`CHECKBOX`], or a part SelixyYap can't fill
([`UNSUPPORTED`]), which shows as such and keeps the form from being sent.

## `ModalField::description`

Its label's description, said under the label.

## `ModalField::checked`

A checkbox's state.

## `ModalField::files`

A file upload's files, in the order chosen.

## `select_kind`

Whether a field of this kind is a select menu.

## `picked_kind`

Whether a field of this kind is filled by picking some of its `values`.

## `fillable`

Whether a form field of this kind is one SelixyYap fills.

## `InteractionModal::supported`

Every field is one SelixyYap can fill.

## `InteractionModal::nonce`

The nonce it was sent with, until Discord answers.

## `InteractionModal::saving`

Whether it was sent and waits for Discord.

## `InteractionModal::parse`

The form INTERACTION_MODAL_CREATE gave, or none without what
submitting it takes. A part SelixyYap doesn't know shows as one and
keeps it from being sent, rather than hiding the whole form.

## `InteractionModal::submitted`

What was entered, as Discord takes it, and the files its file
uploads carry, which their `values` name by place.

## `LABEL`

The component that labels a form's field.

## `MOST_FILES`

The most files a form carries, as an interaction's attachments.

## `emoji`

A partial emoji object as an option shows it: the emoji itself, or a
custom one by `:name:`.

## `Application::toggle_select`

Picks or unpicks the choice at `index` of the open menu. A menu of
one option takes it at once, as Discord's does: under a message it
is sent, in a form it is the field's.

## `Application::close_select`

Closes the open menu. One of several options takes what changed, as
Discord's dropdown does when it closes; otherwise nothing is sent.

## `Application::component`

Uses the control `custom_id` of kind `kind` under the message `item`.

## `Application::open_interaction_modal`

Opens a bot's form. Discord sends it only to the session whose
interaction it answers, so it opens even after its control stopped
waiting. One SelixyYap can't read says so rather than leaving the
click unanswered.

## `Application::interaction_answered`

Discord's word on the interaction `nonce`: answered, or failed with
`failure`, or neither in time when `settled`. A form that failed
stays open with what was entered and why; a control's message says
why under its components.

## `Application::modal_field`

The form's field at `index`, while it can be changed. What's entered
next answers the form's error.

## `Application::set_modal_field`

[`Action::SetModalField`].

## `Application::add_modal_files`

[`Action::AddModalFiles`]: up to as many as the upload takes, and
the form's attachments may carry.

## `Application::remove_modal_file`

[`Action::RemoveModalFile`].

## `tests::only_pending`

The one interaction waiting for Discord.

## `tests::with_buttons`

A bot's message in #7 of server 10 with buttons `ids`.

## `tests::bot_message`

An app's message in #7 of server 10 with a button, by the bot
user 3, naming its app when `application` is given.
