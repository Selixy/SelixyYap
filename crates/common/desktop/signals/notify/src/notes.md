# notify

Desktop notifications. On Linux they go to the freedesktop notification service,
which GNOME, KDE and the other desktops run; on Windows they're toasts, which stay
in the notification center. Clicking one opens its conversation.

## `Style`

How a notification shows.

## `Style::text`

Say what the message says, rather than only who wrote.

## `Opened`

Where a clicked notification's conversation goes. It runs off the window's
event loop, so it only hands the conversation on.

## `Notifier`

Shows notifications from a thread of its own, so a slow notification service never
holds up the window.

## `Notifier::start`

Starts showing notifications. `opened` is handed the conversation of a
notification someone clicked. Windows keeps the pictures a notification
shows under `root`.

## `body`

The body of a notification: the message, or for privacy only that there is one.
A call's says only that it's ringing.

## `linux::run`

Shows each alert until the window closes, and opens the conversation of one
that's clicked.

## `linux::listen`

Opens the conversation of a notification that's clicked, and forgets those closed.

## `linux::image_data`

The author's picture cut in a circle, as the specification's
`(iiibiiay)` image, the way Discord's client hands its avatars over.

## `linux::escape`

Text for a service that reads the body as markup.

## `KEPT`

How many toasts a click still reaches SelixyYap from: the notification center keeps
as many of an app's.

## `icon_png`

The 256-pixel picture in SelixyYap's icon file, which is stored as a PNG.

## `file_uri`

A Windows path as a `file:` URI, which a toast takes its pictures by.

## `xml_text`

Text for a toast's XML, without the control characters XML can't hold.

## `windows::run`

Shows each alert as a toast until the window closes, and opens the conversation
of one that's clicked while SelixyYap runs.

## `windows::register`

Names SelixyYap and its icon to Windows by its app ID, which a toast needs from
an app without a package. The installer's Start menu shortcut can't do it, as
a portable copy hasn't got one.

## `windows::save`

The author's picture as a PNG at `path`, for a toast to show.
