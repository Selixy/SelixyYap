<p align="center">
  <img src="packaging/icon.svg" width="96" height="96" alt="">
</p>

<h1 align="center">SelixyYap</h1>

<p align="center">Client Discord en Rust</p>

> SelixyYap is not affiliated with or endorsed by Discord Inc. Discord's terms
> of service forbid third-party clients: using one puts your account at risk of
> suspension.

<p align="center">Lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor.</p>

Lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor incididunt ut. Labore et dolore magna aliqua Ut enim ad minim veniam quis nostrud exercitation ullamco.

## Build it yourself

SelixyYap builds inside a pinned [Nix](https://nixos.org) environment, which
brings the right Rust, Clang and native libraries. From the project folder:

```sh
# Try the window without an account
nix develop path:./nix --command cargo run --locked -p selixyyap-gpui -- --preview

# Run it with your account
nix develop path:./nix --command cargo run --locked -p selixyyap-gpui

# Windows installer and ZIP, cross-built from Linux, into target/dist
nix develop path:./nix#windows --command scripts/build-windows

# Format, lint and test everything
scripts/check --fast
```

The window is the GPUI program in [`crates/gpui/app`](crates/gpui/app), binary
`selixyyap-gpui`; its [README](crates/gpui/app/README.md) lists its options.

### Without Nix

On Linux, `cargo run --locked -p selixyyap-gpui` works without Nix too, with
rustup, which installs Rust 1.97.1 from `rust-toolchain.toml`, and the tools and
libraries the Arch package builds with, in `packaging/arch/PKGBUILD`.

| Read this | For |
| --- | --- |
| [Contributing](CONTRIBUTING.md) | What a pull request needs: checks, memory numbers, commit style |
| [Development](docs/development.md) | Day-to-day work: the development shell, the preview, Windows builds |
| [Architecture](docs/architecture.md) | How `selixyyap-core` and the window fit together |
| [Building](docs/building.md) | Toolchain, Cargo features, checks, releases |
| [Discord](docs/discord/README.md) | What's done and what's next |
| [Voice](docs/voice.md) | Calls, devices and audio processing |
| [Languages](docs/i18n.md) | How texts are translated, adding a language, what stays English |
| [Windows](docs/windows-beta.md) | Packaging, the installer and Windows checks |
| [Measurements](docs/measurements/README.md) | How memory and CPU are measured |

## License

Derived from Yapfast (https://github.com/yapfast/yapfast), GPL-3.0, and
modified since. What is not under the GPL (Discord's icons and texts, Twemoji
images, the libraries in `vendor/`) is listed in [NOTICE](NOTICE.md).

See [LICENSE](LICENSE).

<sub>SelixyYap isn't affiliated with or endorsed by Discord Inc. Discord is a
trademark of Discord Inc.</sub>
