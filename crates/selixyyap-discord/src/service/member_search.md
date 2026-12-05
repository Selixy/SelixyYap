# `member_search.rs`

Member searches for mentions, and requests for members' server
profiles: each waits for the chunk of members Discord sends back with
its nonce.

## `FOUND`

The most members one search asks for.

## `MemberSearches`

Member searches waiting for their answer, by nonce.

## `MemberSearches::start`

Asks Discord for the members of `guild` whose names start with `query`.

## `MemberSearches::members`

Asks Discord for these members of `guild`, up to 100; `reply` hears
which it found once their profiles are learned.

## `MemberSearches::wait`

A new nonce, whose chunk `reply` waits for.

## `MemberSearches::answer`

Answers the search a chunk of members is for, if any. Its members are
learned first, so their names are known; then this returns whether
that changed the tracker, and the chunk needn't be applied again.
