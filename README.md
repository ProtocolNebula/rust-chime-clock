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

## Settings file

`~/Library/Application Support/chime-clock/settings.json` (JSON, safe to edit while the app is closed).

## Notes

- The scheduler sleeps until the next quarter hour; nothing runs in between and the audio device is opened only while a chime plays.
- A chime missed because the Mac was asleep is skipped, not replayed.
- To chime while minimized or hidden the app must keep running: keep the menu bar icon enabled.

See `AGENTS.md` for contributor/agent rules and `docs/ARCHITECTURE.md` for the design.
