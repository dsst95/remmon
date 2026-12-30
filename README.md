[![Build and test CI](https://github.com/dsst95/remmon/actions/workflows/rust_ci.yml/badge.svg)](https://github.com/dsst95/remmon/actions/workflows/rust_ci.yml)
[![Release](https://github.com/dsst95/remmon/actions/workflows/release.yml/badge.svg)](https://github.com/dsst95/remmon/actions/workflows/release.yml)
[![Latest release](https://img.shields.io/github/v/release/dsst95/remmon?display_name=tag)](https://github.com/dsst95/remmon/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/dsst95/remmon/total)](https://github.com/dsst95/remmon/releases)
[![License](https://img.shields.io/github/license/dsst95/remmon)](LICENSE)

# Remmon

Remmon is a Rust desktop application for embedded monitoring, time-series
display, and analysis. It uses [Slint](https://slint.dev/) for its graphical
interface and is currently in active development.

The application currently provides a localized desktop menu with file,
monitoring, save, and exit actions. The underlying monitoring and analysis
workflow is still being developed. The application window uses the bundled
Remmon icon.

## Features

- Native desktop UI built with Slint
- Bundled translations for English, German, and Russian
- Automatic locale selection with an English fallback
- File, monitoring, save, and exit menu items
- Native Wayland/femtovg renderer configuration
- Bundled application icon

The menu callbacks are an initial UI scaffold; the monitoring and analysis
workflow is not yet implemented.

## Requirements

- Rust stable with Cargo
- A graphical desktop session
- Native libraries required by Slint's Wayland/femtovg backend

The Rust edition and minimum supported toolchain are declared in
`Cargo.toml`. Package names for native development libraries vary by
distribution; install the packages that provide Wayland, XKB, graphics, and
pkg-config development files.

## Build and run

Clone the repository and enter it:

```sh
git clone https://github.com/dsst95/remmon.git
cd remmon
```

Build and run Remmon:

```sh
cargo build
cargo run
```

The first build downloads Rust dependencies. Build output is written to
`target/`.

## Translations

Remmon bundles translation catalogs from `lang/` at build time. The application
selects the translation matching the system locale and falls back to English
when no matching bundled translation is available.

When changing translatable strings, use the workflow described in
[CONTRIBUTING.md](CONTRIBUTING.md).

## Documentation

- Source: <https://github.com/dsst95/remmon>
- CI workflow: <https://github.com/dsst95/remmon/actions/workflows/rust_ci.yml>
- Release workflow:
  <https://github.com/dsst95/remmon/actions/workflows/release.yml>

# Minimum Supported Rust Version (MSRV)

Remmon is guaranteed to compile on the Rust toolchain declared by
`rust-version` in `Cargo.toml`. Newer patch releases may raise the supported
toolchain requirement.

## License

This project is licensed under the
[GNU General Public License v3.0 or later](LICENSE).

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md)
before opening an issue or pull request.
