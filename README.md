<p align="center"><img src="assets/logo.svg" width="160" alt="Nomsi, a hungry snake about to eat a ball"></p>
<h1 align="center">Nomsi, the hungry snake</h1>
<p align="center"><b>Eat. Oops. Rewind.</b></p>
<p align="center"><img src="docs/screenshot.png" width="720" alt="Nomsi opening wide to bite a nervous ball"></p>

Nomsi is always hungry, and the balls know it. Chase them, gulp them down, and when you crash, turn back time. Just watch out for the echo of the path you left behind. Written in Rust.

## Install
Download from the [latest release](https://github.com/101t/snake/releases/latest):

- **Windows:** run `nomsi-…-windows-setup.exe`. Windows may warn about an unknown publisher, because the installer is not signed: choose *More info*, then *Run anyway*.
- **Ubuntu 22.04+, Debian 12+, Mint:** `sudo apt install ./nomsi-…-linux-amd64.deb`
- **Other Linux:** unpack `nomsi-…-linux-x86_64.tar.gz` and run `./nomsi` (needs ALSA and OpenGL).

## Play
| Key | Action |
|---|---|
| Arrows / WASD | Steer |
| Space / P | Pause |
| Space / R | Play again |
| O | Settings: voice and effects volume, screen shake |
| M | Mute |
| Esc | Back / quit |

- Eat again within 4 seconds to raise the score multiplier, up to x8. Nomsi has manners, but not at x8.
- 8 balls fill the rewind meter. Your next crash then rewinds about 3 seconds: pick a new way, and stay off the echo until it fades.
- Nomsi speeds up while growing, and dozes off when not fed.

Your best score and settings are kept in `.nomsi` in your home folder.

## Build it yourself
```
cargo run --release
```
On Linux, first install `libasound2-dev` and `pkg-config`.

## Release
1. Set the new `version` in `Cargo.toml`, run `cargo build`, and commit both `Cargo.toml` and `Cargo.lock`.
2. `git tag v1.0.0 && git push origin v1.0.0` (the tag must match the version).

GitHub then tests, builds and publishes the installers. To try the build without publishing, use *Actions → Release → Run workflow*.

## Credits
All sounds are public domain (CC0): see [the list of authors](assets/sounds/CREDITS.md).
