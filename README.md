# nasa-wallpaper

[![GitHub Release](https://img.shields.io/github/v/release/davidpob99/nasa-wallpaper)][release]
[![Crates.io Version](https://img.shields.io/crates/v/nasa-wallpaper)][crates]
[![AUR Version](https://img.shields.io/aur/version/nasa-wallpaper)][aur]
[![CI](https://img.shields.io/github/actions/workflow/status/davidpob99/nasa-wallpaper/ci.yml?branch=main&label=CI)][ci]
[![GitHub Downloads](https://img.shields.io/github/downloads/davidpob99/nasa-wallpaper/total)][downloads]
[![License](https://img.shields.io/github/license/davidpob99/nasa-wallpaper)](LICENSE)

A lightweight tool to automatically set your desktop wallpaper with stunning NASA images.
You can choose images from:

* [APOD (Astronomical Picture of the Day)](https://science.nasa.gov/apod/)
* [NASA Image Library](https://images.nasa.gov/)

> The `unsplash` command is no longer available because Unsplash has shut down the service it used.

![Example of a NASA image that can be set as wallpaper][example]

## Supported Platforms

* **Windows**
* **macOS**
* **GNOME**, **KDE**, **Cinnamon**, **Unity**, **Budgie**, **XFCE**, **LXDE**, **MATE**, **Deepin**
* **i3** (requires [`feh`](https://feh.finalrewind.org/))
* Most **Wayland** compositors (requires [`swaybg`](https://github.com/swaywm/swaybg))

## Installation

- **Crates**: `cargo install nasa-wallpaper`
- **Manual**: download the executable that matches your operating system and architecture from the
  [Releases](https://github.com/davidpob99/nasa-wallpaper/releases) page, then run it from a terminal.
- **Arch Linux**: you can install it directly from the [AUR](https://aur.archlinux.org/packages/nasa-wallpaper/).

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

* Set the APOD for **March 27, 1999**:

  ```bash
  nasa-wallpaper apod -d 1999-03-27
  ```

* Use a lower resolution version of the APOD image:

  ```bash
  nasa-wallpaper apod -l
  ```

* Set a random image from the NASA Image Library:

  ```bash
  nasa-wallpaper nasa_image
  ```

* Set a random image with the keyword *earth*:

  ```bash
  nasa-wallpaper nasa_image -q earth
  ```

* Narrow the search with filters such as title, NASA centre or year range:

  ```bash
  nasa-wallpaper nasa_image --title moon --center JSC --year_start 1969 --year_end 1972
  ```

* Print the licence:

  ```bash
  nasa-wallpaper license
  ```

* Show help:

  ```bash
  nasa-wallpaper help
  ```

**Full documentation:** [Wiki - Command Line Help][wiki-help]

## Contributing

Contributions are welcome! Please read the [contributing guidelines](CONTRIBUTING.md)
before opening a pull request.

## License

This project is licensed under the [Apache License 2.0](LICENSE).

[release]: https://github.com/davidpob99/nasa-wallpaper/releases/latest
[crates]: https://crates.io/crates/nasa-wallpaper
[aur]: https://aur.archlinux.org/packages/nasa-wallpaper/
[ci]: https://github.com/davidpob99/nasa-wallpaper/actions/workflows/ci.yml
[downloads]: https://github.com/davidpob99/nasa-wallpaper/releases
[example]: https://images-assets.nasa.gov/image/iss040e008244/iss040e008244~small.jpg
[wiki-help]: https://github.com/davidpob99/nasa-wallpaper/wiki/Command%E2%80%90Line-Help
