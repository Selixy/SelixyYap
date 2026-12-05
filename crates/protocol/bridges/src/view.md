# `view.rs`

What a conversation's messages are shown with beyond the messages
themselves: whether it is trusted, who is who, and the files fetched.

## `Person`

A person's name and picture, as the sidecar's `contact.upsert` said.

## `View::trusted`

This account wrote in the conversation.

## `View::vouched`

Trusted by another rule: the sidecar's, the person's own choice, or
the protection being off.

## `View::refused`

The person chose that files here never download by themselves.

## `View::peer_avatar`

The conversation's own picture, for a one-to-one one: the other
person's.

## `View::names`

The names the messages gave their senders, for those the directory
has not named.

## `View::me`

Who this account is among `people`: the sender of its own messages.

## `View::thumbs`

The small pictures the messages carry, by attachment.

## `View::levels`

How far this account's own messages have got, by message, when the
messenger said more than that the server has them.

## `View::take`

Notes what a message brings: that this account wrote it, and its
attachments' small pictures.

## `View::trusts`

Whether the conversation's attachments download by themselves.

## `View::person`

The person behind a message: the sender, or this account for its own.
