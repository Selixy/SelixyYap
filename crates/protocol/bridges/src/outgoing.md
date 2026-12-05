# `outgoing.rs`

What goes to a messenger: the text a person wrote, its mentions written as
`<@id|name>` where the composer put them, which the sidecar turns into the
messenger's own.

## `readable`

The text as it reads: each `<@id|name>` as `@name`.
