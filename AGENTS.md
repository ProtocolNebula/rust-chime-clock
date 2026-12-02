# AGENTS.md

Guidance for AI agents and contributors working on Chime Clock.

## What this is

Small Rust desktop app (egui + tray-icon + rodio) that chimes on quarter hours. MVC, minimal, performant.

## Commands

- Build: `cargo build` / `cargo build --release`
- Test: `cargo test` (must pass before finishing any change)
- Run: `cargo run --release`
- Lint: `cargo clippy` and `cargo fmt` if available
- Release: see the Release section in `README.md`. Scripts: `scripts/bundle-macos.sh` (app), `scripts/make-dmg.sh` (DMG), `scripts/release-macos.sh` (local publish via `gh`).

## Layout (MVC)

| Path | Role |
| --- | --- |
| `src/model/` | Pure data and logic: `settings.rs` (Settings), `schedule.rs` (when/how many chimes). No I/O, no UI. Unit tested. |
| `src/view/` | egui drawing only: `main_window.rs`, `tray.rs`, `app.rs` (eframe glue). Views never save or play audio directly. |
| `src/controller/` | `Controller`: sole writer of settings. `update()` saves to disk and wakes the scheduler. |
| `src/services/` | `storage.rs` (JSON), `audio.rs` (rodio), `scheduler.rs` (sleeping thread). |
| `src/platform/` | OS specifics (system sound list, default sound). One file per OS, same function signatures. |

## Rules

1. All settings changes go through `Controller::update`. It persists on change; never add manual save buttons.
2. Keep logic in `model/` pure and tested; views stay thin.
3. No polling loops. The scheduler waits on a `Condvar` with a timeout (max 60s to survive system sleep).
4. Do not keep the audio device open while idle.
5. Do not request repaints continuously. egui repaints only on input; hidden window must cost ~0 CPU.
6. OS-specific code only in `src/platform/` (or `cfg(target_os)` blocks there). Adding Windows means adding `platform/windows.rs` (sounds in `C:\Windows\Media`) and wiring it in `platform/mod.rs`.
7. Dependencies are pinned with `=` in `Cargo.toml`. Add few; justify new ones.
8. New settings fields need `#[serde(default)]` behavior (the struct already has it) so old files still load, plus `sanitize()` clamping if bounded.

## Behavior gotchas

- eframe always shows the window after the first frame. To start hidden in the tray, `main.rs` parks the window off screen and `App::update` hides it on frame 2 (`hide_countdown`). Do not remove this.
- Tray events call `ctx.request_repaint()` to wake the UI loop while the window is hidden. Quit calls `process::exit(0)` directly in the handler.
- Close button: with tray enabled it hides the window (`CancelClose` + `Visible(false)`); with tray disabled it quits.
- Window end hour is inclusive only at minute `:00`. Start > end wraps over midnight.
- Test sound ignores mute.
- Tray icon is a generated template image (black + alpha) in `view/tray.rs`; muted draws a diagonal stroke.
- AIFF decoding (macOS system sounds) needs the direct `symphonia` dependency with the `aiff` feature. A unit test decodes all system sounds.

## Release

- Version is `version` in `Cargo.toml`. Release tag is `v<version>`; `release.yml` fails if they differ.
- Bump with `cargo release <level>` (config in `release.toml`: `publish = false`, tag `v{{version}}`, push on). Dry run by default; `--execute` releases. Never publish to crates.io.
- Release paths: GitHub Actions `.github/workflows/release.yml` (tag push or `workflow_dispatch`) and local `scripts/release-macos.sh`. Both use `scripts/bundle-macos.sh` and `scripts/make-dmg.sh`. Keep them in sync.
- Builds are ad-hoc signed. Do not add signing or notarization secrets without updating the README Release section.
- Action versions are major-pinned (`actions/checkout@v4`, `Swatinem/rust-cache@v2`). Keep this in mind when bumping.
- Any change to release flow must update the README Release section in the same change.

## Style

Simple, readable Rust. Short doc comments on public items. No unnecessary abstractions.
