# `cookies.rs`

Cookies Discord's servers set, sent back on later requests as any HTTP
client that keeps cookies would. Discord sets device cookies on its first
answer, and Cloudflare, in front of it, sets its own for rate limiting and
bot management. Dropping them makes every request look like a new device.

One jar serves every Discord request in the process, as a browser's does.
Persistent cookies are saved in SelixyYap's data directory and load on the next
start; session cookies end with the process. With a test server the jar
stays in memory.

## `Jar`

The cookies, and the file they're saved in.

## `jar`

The process's jar, for an HTTP client.

## `keep_in`

Loads cookies saved in `file`, and saves them there from now on.

## `write`

Writes the jar beside `file`, readable only by this user, then swaps it in.
