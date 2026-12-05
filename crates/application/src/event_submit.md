# `event_submit.rs`

Checking and sending a new scheduled event. Times are typed as
`YYYY-MM-DD HH:MM` in this machine's time zone and sent as milliseconds. A
missing name, location or time, or an end that isn't after the start, is
refused with its reason, and nothing is sent. Discord's answer closes the form,
or shows why it failed and leaves the form open.
