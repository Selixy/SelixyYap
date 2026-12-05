# `spotify.rs` (2)

## `tests::reaches_spotifys_real_dealer`

The fakes here speak `ws://`, which never needs a certificate; this
reaches the real dealer over TLS with no token, which it refuses with
401 only once the TLS handshake and the request got through. Needs
the network: `cargo test -p selixyyap-discord -- --ignored
reaches_spotifys_real_dealer`.
