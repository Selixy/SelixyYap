# `limits.rs`

Discord's HTTP rate limits, which its API asks every client to keep. Each
route belongs to a bucket, named in `X-RateLimit-Bucket`, that allows
`X-RateLimit-Remaining` more requests until `X-RateLimit-Reset-After`
seconds pass, and a 429 marked global pauses every route. Routes about
different channels, servers or webhooks share a bucket's name but not its
count. SelixyYap waits rather than sending a request Discord would refuse:
refusals count against the account, and too many of them get its address
blocked for a while.

## `MAX_WAIT`

The longest SelixyYap waits on a limit before giving up on the request.

## `sent_seconds`

A time in seconds that Discord sent, held between `min` and `max`: a
negative, endless or huge one would panic, and zero would spin.

## `Window`

Counts what happened within the last `span`, up to `limit` times.

## `Window::full`

How long until it may happen again, if it already happened `limit`
times within the span.

## `Refusals`

Discord blocks an address for an hour or more once 10,000 of its
requests in 10 minutes were refused as unauthorized, forbidden or too
many. SelixyYap stops asking long before: at a tenth of that, something is
going wrong, and after a refused login nothing more can work.

## `REFUSAL_LIMIT`

How many refusals in [`REFUSAL_SPAN`] stop SelixyYap's requests until fewer
are recent.

## `Stopped`

Why SelixyYap didn't send a request.

## `Stopped::Unauthorized`

Discord refused the login.

## `Stopped::Refused`

Too many requests were refused lately; another may go after this.

## `Refusals::check`

Whether a request may go.

## `Refusals::answered`

Counts the answer to a request, if Discord refused it.

## `Refusals::unauthorized`

Discord refused the login itself; nothing more goes.

## `Inner::buckets_by_route`

The bucket each route counts against, as Discord last said: its name
and the route's channel, server or webhook.

## `Inner::global_until`

Every route waits until then.

## `Limits::acquire`

Waits until a request on `route` may go, and counts it against its
bucket. Errors when that would take longer than [`MAX_WAIT`].

## `Limits::reserve`

How long a request on `route` must wait; when it needn't, the request
takes one of its bucket's remaining requests.

## `Limits::update`

Learns the limits from an answer to a request on `route` that
Discord didn't refuse with a 429; see [`Self::limited`] for those.

## `Limits::limited`

Learns the limits from a 429 on `route`, with its JSON `body`, whose
`retry_after` and `global` say the same as the headers, or say it
when the headers don't.

## `major`

The start of a route that Discord counts limits by on their own: its
channel, server, or webhook and token. Empty for other routes.

## `route`

A request's route as Discord counts its limits: the method and path, with
the ids in it replaced, except the channel, server or webhook it's about,
whose limits are its own. Reactions' emoji are replaced too.
