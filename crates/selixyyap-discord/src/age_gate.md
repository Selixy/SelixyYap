# `age_gate.rs`

The two settings of `text_and_images` that let an adult reach age-restricted content:
`view_nsfw_commands` (23, app commands in direct messages) and `view_nsfw_guilds` (20, servers on
iOS). Both are `BoolValue`, off until set. The numbers come from the web client's protobuf
definitions.
