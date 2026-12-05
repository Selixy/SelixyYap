# `connections.rs`

One connection to each of Discord's file hosts, made before a burst of
downloads asks for them, so the burst shares it rather than each request
making its own.

## `HOSTS`

The hosts pictures and files come from.

## `WAIT`

The longest a first connection is waited for before the downloads go on
without it.

## `Hosts::ready`

Waits for the connection to `url`'s host, making it if this is the
first to ask. A URL from another host doesn't wait.

## `Hosts::open`

Makes the connections now, as SelixyYap starts.
