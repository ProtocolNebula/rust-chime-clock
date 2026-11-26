# Architecture

## Overview

```
 UI thread (main)                          Scheduler thread
 ┌───────────────────────────┐             ┌──────────────────────────┐
 │ View (egui window, tray)  │             │ wait until next :00/:15/ │
 │        │ edits copy       │             │ :30/:45 (Condvar timeout)│
 │        ▼                  │  Shared     │        │                 │
 │ Controller.update() ──────┼─ Mutex<Settings> ◄───┤ model::chimes_at │
 │   save (storage) + notify │  + Condvar  │        ▼                 │
 └───────────────────────────┘             │ services::audio::play    │
                                           └──────────────────────────┘
```

## Model

- `Settings`: sound (system name or custom path), frequency, muted, volume, start/end hour, weekdays, chimes per slot, show_tray. Serialized as JSON, all fields optional on load.
- `schedule::next_boundary(now)`: next quarter hour strictly after `now`.
- `schedule::chimes_at(settings, time)`: `Some(count)` or `None` (muted, wrong minute for frequency, wrong weekday, outside window).

## Controller

`Controller` owns the `Arc<Shared>`. `update(f)` clones settings, applies `f`, sanitizes, and if anything changed saves to disk and notifies the scheduler. `test_sound()` plays once regardless of mute.

## Services

- `scheduler`: computes the next boundary, waits on the condvar (timeout = min(time left, 60s)), re-reads the wall clock on each wake. If it wakes more than 30s late (system sleep) the chime is skipped.
- `audio`: spawns a short-lived thread per chime; opens the output device, appends the decoded file N times, waits for the end, closes the device.
- `storage`: `~/Library/Application Support/chime-clock/settings.json`, atomic write (temp file + rename).

## View

- `app.rs` implements `eframe::App`: tray events, tray sync with the setting, close handling, startup hiding.
- `main_window.rs`: sections Sound, Schedule, Chimes per slot, tray checkbox. Edits a copy of the settings and passes it to the controller.
- `tray.rs`: menu (Show, Mute/Unmute, Test, Quit) and generated bell icon.

## Platform

`platform/mod.rs` re-exports `system_sounds()` and `default_sound_name()` from the OS module. macOS lists `/System/Library/Sounds`. A fallback returns nothing (custom files still work).

## Performance

Idle cost is a thread blocked on a condvar (wakes at most once per minute), no repaint loop and no open audio device.
