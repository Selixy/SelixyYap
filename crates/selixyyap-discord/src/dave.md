# `dave.rs`

DAVE, Discord's end-to-end encryption, for calls and Go Live streams. Its
MLS handshake follows songbird's `driver/tasks/ws.rs` (ISC), which ran
calls before, but answers with the messages to send instead of sending
them.

## `Out`

A message for the voice gateway.

## `Dave::channel_id`

The MLS group's id: a guess until the voice server's messages name it.

## `Dave::users`

Who the voice server says is connected, which proposals must match.

## `Dave::unreadable`

Why the last encrypted frame couldn't be read, for the stream's log.

## `Dave::recognise`

Someone the voice server says is in the stream: a stream server
announces its streamer through video attributes rather than op 11.

## `Dave::start`

Starts with the protocol version from the session description.

## `Dave::encrypt`

Encrypts a video frame once the group is ready. Until then frames go
out as they are, as Discord's clients send audio, and receivers pass them
through during the transition. None when a ready group couldn't
encrypt it: the frame is dropped rather than sent in the clear.

## `Dave::encrypt_opus`

End-to-end encrypts an Opus frame once the group is ready, as
[`Self::encrypt`] does video.

## `Dave::decrypt`

Decrypts a received frame from `sender`. Before the group is ready,
frames without DAVE's marker pass through, as Discord's clients allow;
once it is, only during a transition, which the session times, so the
voice server can't slip unencrypted frames into an encrypted call.
Frames that can't be decrypted are dropped.

## `Dave::decrypt_opus`

Decrypts a received Opus frame from `sender`, as [`Self::decrypt`]
does video.

## `Dave::encrypting`

Whether frames leave end-to-end encrypted.

## `Dave::privacy_code`

The group's voice privacy code, 30 digits, which Discord's clients
show so the people in a call can compare it, while frames leave
end-to-end encrypted.

## `Dave::status`

Where the MLS handshake is, for the log: with the group's epoch and
voice privacy code, which Discord's clients show in a call's
encryption details, so the two ends can be compared.

## `Dave::follow`

Moves to the group the voice server's messages name, when it isn't
the guessed one. A stream's group isn't its voice channel's.

## `Dave::joined`

After a commit or welcome: ready for the transition, or start over.

## `proposals_group`

The group the first of some appended proposals belongs to, as DAVE's
u64 id. Proposals are a length-prefixed run of MLS messages.

## `message_group`

The group of an MLS message: a version, a wire format of 1 (a public
message, the only kind DAVE sends in the clear) and then the group id
(RFC 9420, 6 and 6.2).

## `vector`

An MLS variable-length vector (RFC 9420, 2.1.2): its contents and what
follows.

## `tests::Server`

The voice server's side of DAVE: the external sender that proposes
people into groups.

## `tests::Server::external_sender`

What op 25 carries.

## `tests::Server::propose_add`

What op 27 carries to add the owner of a key package to `group`.

## `tests::joins_a_stream_group_it_guessed_wrong`

A viewer guesses the wrong group, sends its key package, then learns
the group from the server's proposals while the streamer, already in
it, commits them. The welcome must still open.

## `tests::waits_for_its_welcome_past_a_commit`

Someone already in a call commits SelixyYap's addition, and the voice
server announces that commit before the welcome reaches SelixyYap. SelixyYap
must wait for the welcome rather than refuse the commit and start
over, then hear and be heard.
