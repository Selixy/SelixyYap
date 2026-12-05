# `call_stats.rs`

How a call's connection is doing, as Discord's client shows it in its
voice panel: the voice gateway's ping, the share of this account's
packets lost on the way to Discord's server, and whether the call is
end-to-end encrypted, with its voice privacy code. The call's thread
writes it as heartbeats, RTCP and DAVE's messages come; SelixyYap reads it
only while it shows it.

## `PING_EVERY`

How often the voice gateway is sent a heartbeat, and so pinged: as
Discord's web client caps the interval the server asks for.

## `PINGS`

The pings kept: five minutes of them, about what Discord's graph shows.

## `CallStats`

What the call's thread has measured, behind a lock it holds only to
write a sample or copy them out.

## `Stats::pings`

The voice gateway's heartbeat round trips, in milliseconds, oldest
first, at most [`PINGS`].

## `Stats::loss`

The percentage of this account's packets lost between the last two
receiver reports Discord sent about them, once one has come.

## `Stats::end_to_end`

Frames leave end-to-end encrypted with DAVE.

## `Stats::privacy_code`

The DAVE group's voice privacy code, 30 digits, while end-to-end
encrypted.

## `CallStats::read`

A copy of everything measured.

## `CallStats::summary`

The latest ping and loss, and whether the call is end-to-end
encrypted, without copying the rest.

## `Reported`

What the last receiver report said about each of this account's SSRCs:
packets lost so far, and the highest sequence number received.

## `Reported::learn`

Takes the report blocks about `ours` from a decrypted compound RTCP
packet, and records the share of packets lost since the last report
on each, together, as Discord's client sums its outbound streams.

## `Reported::reset`

A new connection numbers its packets afresh.
