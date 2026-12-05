# `captcha.rs`

Discord's captchas, which it asks for before a risky request such as
trading a QR login's ticket: hCaptcha, with a site key and request data
that change each time. SelixyYap has no web view, so it serves a page with
the challenge on this machine's loopback address and opens it in the
browser. The page tells hCaptcha it's on discord.com, as hCaptcha's
mobile SDKs name their host, and posts the solution back. The request is
then sent again with it in `X-Captcha-Key`; see
https://docs.discord.food/topics/captcha-handling.

The listener lives only while the page waits, so nothing stays running
once the captcha is solved or linking stops.

## `WAIT`

How long the page waits for someone to solve it.

## `REQUEST_WAIT`

Browsers can preconnect without sending a request yet.

## `MOST`

The most a request to the page may send: the solution is a few KiB.

## `Captcha`

A captcha Discord asked for, from its answer's body.

## `Captcha::rqdata`

Data the challenge must carry, when Discord sends it.

## `Captcha::rqtoken`

What the retried request must carry back, when Discord sends them.

## `Captcha::from_body`

The hCaptcha a refusal's body asks for. Other services, which
Discord doesn't use now, aren't solved.

## `Captcha::headers`

The headers a retried request carries with `solution`.

## `TRIES`

How many captchas a request shows before giving up: Discord asks again
when it doesn't take a solution.

## `solving`

Sends a request until Discord takes it, showing each captcha it asks for
first. `send` sends the request, with the last captcha's solution after
the first try, and `shown` hears the address of each captcha's page,
which waits until it's solved.

## `Page`

The page with a captcha, served until it's solved.

## `Page::url`

Where to open it.

## `Page::serve`

Serves `captcha` on the loopback address, at a path no other page
can guess.

## `Page::solution`

Waits for the solution: the page is sent to whoever asks for it,
and the solution comes back as a POST to the same path.

## `Page::answer`

Answers one request, giving the solution if it brought one.

## `read`

A whole request: its head, and as much body as it says it has.

## `page`

The page: hCaptcha's widget for `captcha`, which posts its solution
back to the address it came from.
