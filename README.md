<p align="center"><img src="assets/logo.svg" width="160" alt="Nomsi, a hungry snake about to eat a ball"></p>
<h1 align="center">Nomsi, the hungry snake</h1>
<p align="center"><b>Eat. Oops. Rewind.</b></p>
<p align="center"><img src="docs/screenshot.png" width="720" alt="Nomsi opening wide to bite a nervous ball"></p>

Nomsi is always hungry, and the balls know it. Chase them, gulp them down, and when you crash, turn back time. Just watch out for the echo of the path you left behind. Written in Rust.

## Install
Download from the [latest release](https://github.com/101t/snake/releases/latest):

- **Windows:** run `nomsi-…-windows-setup.exe`. Windows may warn about an unknown publisher, because the installer is not signed: choose *More info*, then *Run anyway*.
- **Mac (macOS 11+, Apple or Intel chip):** open `nomsi-…-macos-universal.dmg` and drag Nomsi to Applications. The app is not notarized by Apple, so the first time macOS blocks it: open *System Settings → Privacy & Security* and choose *Open Anyway*.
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

If you have `make`:

| Command | What it does |
|---|---|
| `make run` | Play the game |
| `make test` | Run the tests |
| `make lint` | Run clippy, failing on warnings |
| `make build` | Build the optimized game |
| `make release` | Tag and publish a release (see below) |

## Release
Pushing a version tag starts the release workflow by itself.

1. Set the new `version` in `Cargo.toml`, run `cargo build`, and commit your changes, including `Cargo.toml` and `Cargo.lock`.
2. Push your commits, then run `make release` (on Windows, from Git Bash). It runs the tests, then creates and pushes the tag `v<version>`.

Without `make`: `git tag v1.1.0 && git push origin v1.1.0`, using your version. The tag must match `Cargo.toml`.

GitHub then tests, builds and publishes the installers. To try the build without publishing, use *Actions → Release → Run workflow*.

## Credits
All sounds are public domain (CC0): see [the list of authors](assets/sounds/CREDITS.md).

## License
Nomsi is open source under the [MIT License](LICENSE). The sounds are CC0.
