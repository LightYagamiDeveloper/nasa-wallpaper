# nasa-wallpaper

[![GitHub Release][release-badge]][release]
[![Crates.io Version][crates-badge]][crates]
[![AUR Version][aur-badge]][aur]
[![CI][ci-badge]][ci]
[![GitHub Downloads][downloads-badge]][downloads]
[![License][license-badge]](LICENSE)

A lightweight tool to automatically set your desktop wallpaper with stunning
NASA images.
You can choose images from:

* [APOD (Astronomical Picture of the Day)](https://science.nasa.gov/apod/)
* [NASA Image Library](https://images.nasa.gov/)

> The `unsplash` command is no longer available because Unsplash has shut down
> the service it used.

![Example of a NASA image that can be set as wallpaper][example]

## Supported Platforms

* **Windows**
* **macOS**
* **GNOME**, **KDE**, **Cinnamon**, **Unity**, **Budgie**, **XFCE**, **LXDE**,
  **MATE**, **Deepin**
* **i3** (requires [`feh`](https://feh.finalrewind.org/))
* Most **Wayland** compositors (requires
  [`swaybg`](https://github.com/swaywm/swaybg))

## Installation

- **Crates**: `cargo install nasa-wallpaper`
- **Manual**: download the executable that matches your operating system and
  architecture from the
  [Releases](https://github.com/davidpob99/nasa-wallpaper/releases) page, then
  run it from a terminal.
- **Arch Linux**: you can install it directly from the
  [AUR](https://aur.archlinux.org/packages/nasa-wallpaper/).

## Build from Source

Requirements: [Rust](https://www.rust-lang.org/) **1.95 or newer**.

Clone the repository and run:

```bash
cargo build --release
```

The compiled binary will be available under `target/release/`.

## Quick Usage

* Set today's APOD as wallpaper:

  ```bash
  nasa-wallpaper apod
  ```

* Random NASA Image Library image about Mars:

  ```bash
  nasa-wallpaper nasa_image -q mars
  ```

* Random NASA Image Library image about the Apollo 11 mission:

  ```bash
  nasa-wallpaper nasa_image -q "apollo 11"
  ```

* Random NASA Image Library image from the James Webb Space Telescope:

  ```bash
  nasa-wallpaper nasa_image -q jwst
  ```

* Set the APOD from a specific date:

  ```bash
  nasa-wallpaper apod -d 2025-03-23
  ```

* Get the APOD in lower resolution (recommended if your internet is slow):

  ```bash
  nasa-wallpaper apod -l
  ```

* Get the image from the 10th of June of 2015 in lower resolution:

  ```bash
  nasa-wallpaper apod -d 2015-6-10 -l
  ```

* Show all options:

  ```bash
  nasa-wallpaper help
  ```

**Full documentation:** [Wiki - Command Line Help][wiki-help]

## Contributing

Contributions are welcome! Please read the
[contributing guidelines](CONTRIBUTING.md) before opening a pull request.

## License

This project is licensed under the [Apache License 2.0](LICENSE).

[release-badge]: https://img.shields.io/github/v/release/davidpob99/nasa-wallpaper
[release]: https://github.com/davidpob99/nasa-wallpaper/releases/latest
[crates-badge]: https://img.shields.io/crates/v/nasa-wallpaper
[crates]: https://crates.io/crates/nasa-wallpaper
[aur-badge]: https://img.shields.io/aur/version/nasa-wallpaper
[aur]: https://aur.archlinux.org/packages/nasa-wallpaper/
[ci-badge]: https://img.shields.io/github/actions/workflow/status/davidpob99/nasa-wallpaper/ci.yml?branch=main&label=CI
[ci]: https://github.com/davidpob99/nasa-wallpaper/actions/workflows/ci.yml
[downloads-badge]: https://img.shields.io/github/downloads/davidpob99/nasa-wallpaper/total
[downloads]: https://github.com/davidpob99/nasa-wallpaper/releases
[license-badge]: https://img.shields.io/github/license/davidpob99/nasa-wallpaper
[example]: https://images-assets.nasa.gov/image/iss040e008244/iss040e008244~small.jpg
[wiki-help]: https://github.com/davidpob99/nasa-wallpaper/wiki/Command%E2%80%90Line-Help
