# `key.rs`

The key the sidecar encrypts its sessions with: made once, kept in the OS
credential store, and handed over in `hello`, never as an argument.

## `forget`

Forgets the key once no messenger is linked.
