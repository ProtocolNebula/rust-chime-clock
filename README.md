# Chime Clock

Tiny menu bar clock that plays a chime every 15 minutes, every 30 minutes or every hour.
Written in Rust (egui + tray-icon + rodio). macOS today, structured to port to Windows.

![App with tray icon preview](docs/github/images/preview.webp)

## Features

- Pick a system sound or any custom audio file (wav, mp3, aiff, flac, ogg, m4a), with a Test button.
- Chime every 15 minutes (:00 :15 :30 :45), every 30 minutes or every hour.
- Number of chimes per slot (:00, :15, :30, :45), default 1.
- Active window: start and end hour (whole hours, end hour inclusive at `:00`; a start after the end wraps over midnight).
- Weekday filter, volume slider, one-click mute.
- Menu bar icon (bell, crossed out when muted) with Show, Mute, Test, Quit. Closing the window hides it to the menu bar.
- App starts in the menu bar without a window. Untick "Show menu bar icon" and the app behaves like a normal window: closing it quits.
- Every change is saved immediately and restored on launch.

## Run

```sh
cargo run --release
```

Build a binary at `target/release/chime-clock`. Tests: `cargo test`.

## Install as a macOS app

```sh
./scripts/bundle-macos.sh
cp -R "dist/Chime Clock.app" /Applications/
```

The bundle is ad-hoc signed for this Mac. If Gatekeeper complains after copying it to another Mac, right click the app and choose Open.

## Release

A release is a GitHub release tagged `v<version>` with a `Chime-Clock-<version>-<arch>.dmg` attached.

Notes:

> - Manual runs need `release.yml` on the default branch.
> - The DMG is built for the arch of the machine running the build. The GitHub runner is Apple Silicon, so Intel Macs are not covered yet.
> - Re-running a release for an existing tag replaces the DMG asset.
> - Builds are ad-hoc signed, not notarized. Users may need right click, Open on first launch.


1. Bump the version with cargo-release (install once: `cargo install cargo-release --version 0.25.20 --locked`). It updates `Cargo.toml`, commits, tags `v<version>` and pushes. Pushing the tag starts the Actions release.

```sh
cargo release patch            # dry run, shows the plan
cargo release patch --execute  # bump 0.1.0 -> 0.1.1, commit, tag, push
```

`patch`, `minor` or `major` picks the bump. Settings live in `release.toml`. The working tree must be clean.

2. Or publish manually with one of these:

### Automatic, on tag push (GitHub Actions):

```sh
git tag v0.1.0
git push origin v0.1.0
```

### Manual, from GitHub Actions via `gh` (builds the selected branch and creates the tag if missing):

```sh
gh workflow run release.yml -f tag=v0.1.0
gh run watch
```

### Local, from your Mac without Actions:

```sh
./scripts/release-macos.sh
```

Requirements: `gh` installed and logged in (`brew install gh && gh auth login`), clean working tree, HEAD pushed to origin.


## Settings file

`~/Library/Application Support/chime-clock/settings.json` (JSON, safe to edit while the app is closed).

## Notes

- The scheduler sleeps until the next quarter hour; nothing runs in between and the audio device is opened only while a chime plays.
- A chime missed because the Mac was asleep is skipped, not replayed.
- To chime while minimized or hidden the app must keep running: keep the menu bar icon enabled.

See `AGENTS.md` for contributor/agent rules and `docs/ARCHITECTURE.md` for the design.
