# Rust Autoclicker

A small cross-platform mouse click utility written in Rust.

## Features

- Windows and Linux support
- Left, right, and middle mouse buttons
- Configurable interval in milliseconds
- Optional total click limit
- F8 starts and stops clicking
- Escape exits the application

## Requirements

- Rust 1.85 or newer
- Linux: X11 or a compatible desktop input session
- Windows: no extra runtime requirements

## Install

```bash
cargo install --git https://github.com/lagger-dev/rust-autoclicker
```

## Build

```bash
cargo build --release
```

## Usage

```bash
rust-autoclicker --interval 100 --button left
rust-autoclicker --interval 50 --button right --count 500
```

Press F8 to start or stop. Press Escape to exit.

The minimum interval is 10 ms. Use this tool only in applications and environments where automated input is permitted.

## License

MIT
