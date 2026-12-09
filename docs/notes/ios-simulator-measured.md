# iOS simulator: capture and cover measurement

Date: 2026-12-03 (Europe/Istanbul).

- nsh: `nsh 0.8.0 (9a8afff)`; its README and `nsh run --help` document `nsh run <app> --target ios --device <device>`.
- Xcode: 27.2, build `27B52`; macOS 27.2.1, build `26B131`.
- Simulator: existing iPhone 17 Pro, UDID `CFBB8C17-C06B-4EE3-A4F7-4C1C10D3A24C`.
- Runtime: existing iOS 26.5, build `23F77`, `com.apple.CoreSimulator.SimRuntime.iOS-26-5`; no runtime was downloaded.
- Final app: `examples/ios-measure`, using the public Rust `nsh_screen_guard::guard()` and `captured()` directly.

## Why the measurement app is separate

`tests/app` built, installed, and rendered “not captured”, “captures: 0”, and “secret”, but the iOS host also reported a native-class failure from the guard effect:

```text
error iOS Simulator: bundle failed: Error: no reactive runtime: signals are used on the engine thread, while components run
          at guard (native)
          at <anonymous> (../../../src/index.tsx:44:37)
```

That is the same failure already recorded for Android in `docs/notes/android-measured.md`. It makes the TSX app's visible text insufficient proof that its guards survived. The minimal Rust example avoids that path and holds one real guard for its single screen. It displays `captured()` at screen creation; it does not poll, so its label is only a startup sample. The TSX defect is recorded here, not fixed in `src/`.

## Commands

The environment and existing device were identified with:

```sh
nsh --version
nsh --help
nsh run --help
xcodebuild -version
xcrun simctl list devices available
xcrun simctl list runtimes
xcrun simctl boot CFBB8C17-C06B-4EE3-A4F7-4C1C10D3A24C
```

The stock attempt and final launch were:

```sh
nsh run tests/app --target ios --device CFBB8C17-C06B-4EE3-A4F7-4C1C10D3A24C
nsh run examples/ios-measure --target ios --device CFBB8C17-C06B-4EE3-A4F7-4C1C10D3A24C
```

The stock build took 8m27s and its simulator host 8m20s. The example's crates took 11m54s and its simulator runner 27m31s. Recording and screenshots used these commands; recording was stopped with SIGINT as `xcrun simctl io --help` specifies:

```sh
xcrun simctl io booted screenshot target/ios-measure/rust-idle.png
xcrun simctl io booted recordVideo target/ios-measure/rust-recording.mov
# After “Recording started” and five seconds:
xcrun simctl io booted screenshot target/ios-measure/rust-during-recording.png
# SIGINT to the recordVideo process, then:
xcrun simctl io booted screenshot target/ios-measure/rust-after-recording.png
```

A separate recording was active while terminating and relaunching the app to attempt a fresh startup sample:

```sh
xcrun simctl io booted recordVideo target/ios-measure/rust-relaunch-recording.mov
xcrun simctl terminate booted com.example.screenguardiosmeasure
xcrun simctl launch booted com.example.screenguardiosmeasure
xcrun simctl io booted screenshot target/ios-measure/rust-fresh-during-recording.png
```

The launch returned PID 90791 but left the home screen visible, so this did **not** produce another valid capture-state sample. After recording stopped, the same launch command opened the app normally.

The inactive test used the documented application-launch mechanism requested for this measurement:

```sh
xcrun simctl launch booted com.apple.Preferences
xcrun simctl io booted screenshot target/ios-measure/rust-inactive-settings.png
xcrun simctl launch booted com.example.screenguardiosmeasure
xcrun simctl io booted screenshot target/ios-measure/rust-resumed.png
```

The checked-in PNGs are the raw 1206 x 2622 captures resized with `sips -Z 800`; each is 368 x 800. `idle.png` and `recording.png` are byte-identical (SHA-256 `db4e615ea4150ff0c1a1a2e22ca94c48b02157f2229118da0cc3e187e1abd839`), independently confirming the lack of visual change. Raw videos, logs, and additional screenshots remain ignored under `target/ios-measure/`, not documentation assets.

## Observations

| Step | Expected | Observed | Evidence |
|---|---|---|---|
| Launch stock `tests/app` | Guard effects run; capture text and secret render | UI rendered, but `ScreenGuardNative.guard()` reported `no reactive runtime`; TSX guard validity was not established | `nsh` error above |
| Launch Rust example, no recording | One guard lives; `captured()` is false; no cover | “not captured” and unobscured “guarded secret”; no runtime error | [idle.png](ios-simulator-measured/idle.png) |
| Start `simctl recordVideo` | If this sets `UIScreen.isCaptured`, `captured` becomes true and the blur/icon cover hides the secret | Video recording started; secret remained fully visible and no cover appeared. The startup-only label stayed “not captured” | [recording.png](ios-simulator-measured/recording.png) |
| Stop recording | Any capture cover disappears; ordinary content returns | No visual transition: the same ordinary content had remained visible before, during, and after recording | Raw `rust-after-recording.png` |
| Relaunch during recording for a fresh `captured()` read | App opens and samples current capture state | `simctl launch` returned a PID but the home screen stayed visible; no valid new sample | Raw `rust-fresh-during-recording.png` and `rust-fresh-during-recording-2.png` |
| Launch Preferences while guard is held | App becomes inactive and installs its cover before a system snapshot | Settings opened and the app's back-link appeared, confirming the guarded app went to background. Settings does not expose the guarded app's cover | [inactive-settings.png](ios-simulator-measured/inactive-settings.png) |
| Open app switcher | Guarded app's snapshot shows blur/icon cover | **Not measured.** Installed `simctl` help has no home/app-switcher action, and this Xcode installation has no Simulator UI application at its documented location | `xcrun simctl help`, `xcrun simctl ui --help` |
| Relaunch guarded app | Active scene removes inactive cover | App reopened with “not captured” and unobscured “guarded secret”; no cover remained | Raw `rust-resumed.png` |

## Capture alternatives and acceptance

`xcrun simctl io --help`, `xcrun simctl ui --help`, and `xcrun simctl help` were inspected. They document display recording, screenshots, screen power/geometry, appearance, contrast, and content size, but no way to set `UIScreen.isCaptured`, simulate ReplayKit, or simulate AirPlay. `man -P cat simctl` returned “No manual entry for simctl”. No documented simulator alternative was available in the installed Xcode help.

**The recording/capture condition cannot be triggered with the documented simulator controls on this setup and must be measured on a physical iOS device.** A `simctl` video is only a host-side framebuffer recording; the observed behavior does not exercise the `UIScreenCapturedDidChangeNotification` branch. Spec 001 acceptance “iOS measured” therefore remains incomplete: neither capture-triggered cover nor the app-switcher cover is confirmed.

## Comparison with the README

The README iOS row's “No simulator/device result” cell now has a dated simulator result here, but its recording/mirroring cover and app-switcher claims remain unverified. The unchanged row must not be read as a successful measurement. The TSX `useScreenGuard` path also failed on this nsh/iOS combination with the error above. README.md and src/ were left unchanged because other branches own them.
