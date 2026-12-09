# Android modal guard: not measured

Date: 2026-12-03 (Europe/Istanbul).

Status: **the measurement was not made.** No emulator was running and the existing
AVD `bench-normal` could not be started in this session. No case was run and no
screenshot was captured, so no observed result is claimed here.

- nsh: `nsh 0.8.0 (9a8afff)` (CLI only; `nsh run` was not reached).
- Emulator: 36.6.11.0, existing AVD `bench-normal` (no AVD or system image created,
  copied, wiped or deleted).
- Configured image: Android 16, API 36, build `BE2A.250530.026.F3`,
  `android-36/google_apis/arm64-v8a`, ABI `arm64-v8a` (read from the AVD and
  system-image files; the device never booted to confirm them).
- App: `examples/android-modal`, calling the Rust `nsh_screen_guard::guard()` API.

## Why it was not measured

`adb devices -l` was empty. Starting the existing AVD failed before boot with:

    FATAL | A snapshot operation for 'bench-normal' is pending and timeout has expired. Exiting...

The emulator also warned that it could not delete
`~/.android/avd/bench-normal.avd/bootcompleted.ini` and could not acquire a lock for
`~/.android/emu-last-feature-flags.protobuf`. A probe that tried to create a file
under `~/.android` from a script failed with `Operation not permitted`; writes to
that directory are blocked in this session. The failure was the same with
`-no-snapshot-save`, `-no-snapshot`, `-no-snapstorage`, `-read-only`, `-no-window`,
`-no-audio`, `-gpu swiftshader_indirect`, and with `TMPDIR` and
`ANDROID_EMULATOR_HOME` moved to the approved scratch directory.

## Commands attempted

    adb devices -l
    emulator -avd bench-normal -no-snapshot-save
    emulator -avd bench-normal -no-snapshot
    emulator -avd bench-normal -no-snapstorage
    emulator -avd bench-normal -read-only -no-snapstorage
    emulator -avd bench-normal -no-snapshot-load -no-snapshot-save -no-snapstorage -feature -FastSnapshotV1 -feature -QuickbootFileBacked -feature -DownloadableSnapshot -no-window -no-audio

`nsh run examples/android-modal --target android --device <serial>` was not run
because no device was available.

## Cases

The table records what the code predicts, not what was observed. No row has an
observation.

| Case | Run | Expected from code | Observed |
| --- | --- | --- | --- |
| (a) no guard, modal open | 1, 2, 3 | modal visible | not observed |
| (b) guard on screen, then modal | 1, 2, 3 | likely modal visible | not observed |
| (c) modal first, then guard inside it | 1, 2, 3 | likely modal visible | not observed |
| (d) as (b), then modal closed | 1, 2, 3 | screen behind still blank | not observed |
| (e) guard held, rotate and back | 1, 2, 3 | depends on activity recreation | not observed |

The prediction for (b) and (c) comes from reading `src/android.rs`: `set()` applies
`FLAG_SECURE` to the activity window returned by `Permissions.front()`.
`nsh-platform-android` 0.8.0 `ModalHost.present()` creates a separate
`android.app.Dialog` and does not set `FLAG_SECURE` on that dialog window. This
remains unverified by measurement.

## What was built

`examples/android-modal/` is a Rust nsh app with one screen (guard toggle and
open-modal button) and a full-screen light modal showing "modal secret", a guard
toggle, and a close button. It compiles:

    cargo check --manifest-path examples/android-modal/Cargo.toml

`examples/android-modal/ui.sh` dumps the UI and taps a widget by its text. It was
not exercised because no device booted.

## Not covered

- System menus and alerts, which are also separate windows.
- Obscured-window touch filtering.
- Any capture-based result for cases (a) to (e).
- No PNGs are included because none were captured.
