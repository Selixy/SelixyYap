# `client.rs`

How SelixyYap presents itself to Discord. The gateway and HTTP API both carry the
same description, matching a current desktop browser on the web client.

## `test_server`

The server `SELIXYYAP_DISCORD_TEST_SERVER` names, such as `http://127.0.0.1:18400`,
when it is set. SelixyYap talks only to it, with [`TEST_TOKEN`] instead of the
saved login.

## `TEST_TOKEN`

The token SelixyYap uses with the test server.

## `firefox_version`

The Firefox release SelixyYap claims to be: one behind the newest, as most
people's browsers are. Firefox 155 came on 1 September 2026, and one has
come every two weeks since; revisit this if Mozilla changes the cadence
again.

## `user_agent`

The `User-Agent` of a current Firefox on Linux.

## `LOCALE`

The web client's language, sent in `X-Discord-Locale`: SelixyYap is in
English, as [`properties`]' `system_locale` says.

## `ACCEPT_LANGUAGE`

The `Accept-Language` the web client sends from an English Firefox's
`navigator.languages`, `["en-US", "en"]`.

## `timezone`

This machine's time zone, such as `Europe/Prague`, as the web client
sends it in `X-Discord-Timezone`; none when the system doesn't say.

## `CLIENT_BUILD_NUMBER`

The web client's build number when SelixyYap last checked, for when its page
can't be read.

## `BUILD_NUMBER`

The build number read from the web client's page, this run or the last
time it was read, or 0.

## `LEARNED`

[`BUILD_NUMBER`] was read from the page this run.

## `build_number`

The build number SelixyYap sends: the web client's current one once it's
known.

## `knows_build_number`

Whether the current build number was read this run.

## `has_build_number`

Whether a build number read from the page is known: this run, or kept
from the last time it was read.

## `recall_build_number`

Takes the build number kept from the last time the page was read,
unless one was read this run.

## `learn_build_number`

Takes the build number from the start of the web client's page, which
sets it in `GLOBAL_ENV`. Returns whether the page had one.

## `known_build_number`

The build number known now: the one read from the page, or 0.

## `uuid`

A random UUID, as the web client makes them, with `cleared` bits unset.

## `launch_id`

Identifies this run of SelixyYap, as a launch of the client.

## `launch_signature`

The launch signature: a random UUID with the bits that report client
modifications unset.

## `heartbeat_session_id`

The analytics heartbeat session, which the web client starts again every
30 minutes.

## `properties`

The `properties` object sent when identifying on the gateway.

## `super_properties`

The same properties for HTTP requests' `X-Super-Properties` header.
