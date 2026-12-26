# nsh-screen-guard

nsh-screen-guard keeps sensitive Native Shell app screens out of screenshots and screen recordings where the platform allows it, and blocks covered-window touches on Android. It provides nested Rust guards and a TSX hook and wrapper, with recording and mirroring state on iOS.

## Install

With [Native Shell (`nsh`)](https://github.com/longbridge/nsh) 0.11.1:

```sh
nsh add nsh-screen-guard
```

Or add the Rust crate with Cargo:

```sh
cargo add nsh-screen-guard
```

The crate requires Rust 1.97 or newer.

## API

```tsx
import { useScreenGuard } from "nsh-screen-guard";

function PaymentScreen() {
  const { captured } = useScreenGuard({
    onCapture: () => lockTheScreen(),
  });

  return <PaymentPin hidden={captured()} />;
}
```

- `useScreenGuard(options?)` holds a guard while the component is mounted and returns `captured`, an accessor for recording or mirroring state where the platform reports it. `options.onCapture` runs once when capture begins.
- `<ScreenGuard onCapture={...}>...</ScreenGuard>` provides the same guard as a wrapper.
- `supported()` reports whether the current platform has a guard implementation.
- In Rust, `nsh_screen_guard::guard()` returns a `Guard`; dropping it or calling `release()` releases it. `nsh_screen_guard::supported()` is the Rust support check.

Guards nest: protection remains active until the last guard is released. A component unmount releases its guard. `captured()` is false on Android, macOS, Windows, Linux, and the web; iOS reports recording and mirroring. Capture state is polled every 200 ms.

## Platform behavior and measurements

| Platform | What it does | Measured on |
|---|---|---|
| Android | Sets `FLAG_SECURE` on the activity window in front when the first guard starts, blanking screenshots, recordings, and the recent-apps thumbnail. The root view also rejects touches while another window obscures it. | Android 16 (API 36) emulator, nsh 0.8.0, 2026-12-03, through the Rust `guard()`: the screenshot and the recent-apps thumbnail were all black while guarded, and the content was visible again after release ([note](docs/notes/android-measured.md)). `useScreenGuard` failed at startup there with `no reactive runtime` and has no later device result. Screen recording and the touch filter were not measured. CI checks the `aarch64-linux-android` build on Ubuntu 24.04 with nsh 0.11.1; that CI coverage was added 2026-12-02. |
| iOS | Recording and mirroring cannot be blocked. While either is active, a system-blur cover with the centered app icon covers the key window; the same cover protects the app-switcher snapshot while the app is inactive. | iOS 26.5 simulator, nsh 0.8.0, 2026-12-03, through the Rust `guard()`: the app ran guarded, but the simulator's controls cannot trigger the capture state, so neither cover is confirmed; that needs a physical device ([note](docs/notes/ios-simulator-measured.md)). `useScreenGuard` failed there with `no reactive runtime` and has no later simulator or device result. CI lints the `aarch64-apple-ios` backend on `macos-latest`; that CI coverage was added 2026-12-03. |
| macOS | Sets every app window to `NSWindowSharingNone`, including a window opened later when it becomes key. | macOS 27.2.1, 2026-12-02: real AppKit windows, nested guards, and late key windows were exercised. Screen capture itself was not measured because Screen Recording permission was unavailable. |
| Windows | Excludes every process top-level window using `WDA_EXCLUDEFROMCAPTURE`; before Windows 10 version 2004 it falls back to `WDA_MONITOR`, which shows a black capture. | Built, linted, and Rust-tested in `windows-latest` CI; that coverage was added 2026-12-02. No Windows version-specific capture measurement is recorded. |
| Linux | No guard; `supported()` is false and the TSX hook does not throw. | Rust tests, Clippy, formatting, and the headless nsh app tests run in Ubuntu 24.04 CI; that coverage was added 2026-12-02. |
| Web | No guard; `supported()` and `captured()` are false, and the hook does not throw. | No web runtime or browser measurement is recorded. |

**Known macOS restore limit:** on macOS 27.2.1, a window set to `NSWindowSharingNone` does not return to `NSWindowSharingReadOnly` when the last guard is released. This was measured on 2026-12-02 by a standalone Objective-C probe, independent of this crate. A released window therefore stays uncapturable until it is recreated.

## Limits

- Android: nsh 0.11.1 has no public activity-created or other lifecycle callback an nshm can register. The secure flag and touch filter apply to the activity window in front when the first guard starts. An activity recreated while a guard is held, for example after rotation, gets an unguarded window until all guards are released and a new guard starts. Release restores the window changed by the first guard, not whichever activity is then in front.
- macOS: the guard covers every app window, visible or not, and asks AppKit to restore their previous sharing types on the last release. The macOS 27.2.1 restore limit above means restoration cannot currently be relied upon. Leaving a window out of capture also keeps it out of system services that read its content, as Apple documents.
- iOS: a future API may let the app supply its own cover view; this version always uses the system blur and app icon.
- Windows: `WDA_EXCLUDEFROMCAPTURE` requires Windows 10 version 2004 (build 19041) or later. The guard enumerates process top-level windows when it starts, so a window opened while a guard is held is not covered until all guards are released and a new guard starts.
- There is no screenshot detection after the fact, watermarking, root or jailbreak detection, network access, or telemetry.

## Platform API references

Android:

- <https://developer.android.com/reference/android/view/WindowManager.LayoutParams#FLAG_SECURE>
- <https://developer.android.com/reference/android/view/Window#addFlags(int)>
- <https://developer.android.com/reference/android/view/View#setFilterTouchesWhenObscured(boolean)>

macOS:

- <https://developer.apple.com/documentation/appkit/nswindow/sharingtype>
- <https://developer.apple.com/documentation/appkit/nswindowsharingtype/none>

Windows:

- <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumwindows>
- <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid>
- <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowdisplayaffinity>
- <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity>
- <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-iswindow>

## Build and test

```sh
cargo test
nsh test tests/app
```

`cargo test` runs guard-counter, iOS cover-decision, Windows affinity-bookkeeping, and declaration tests. `nsh test` exercises the TSX hook and wrapper against the fake module, including nested guards, release on unmount, capture toggling, and release edge cases. The fake reports `supported()` as true on every host so these headless tests do not depend on the host platform.

CI runs Rust tests and Clippy on Linux, macOS, and Windows, with formatting checks on Linux and macOS. Linux also checks the Android target and runs the nsh app tests; macOS also lints the iOS backend for `aarch64-apple-ios`.

The macOS native-module test limitation and its smallest reproduction are documented in [`docs/notes/macos-tsx-native-load.md`](docs/notes/macos-tsx-native-load.md).

## Contributing and security

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) for the development workflow. Report security problems privately using the process in [`SECURITY.md`](SECURITY.md), not in a public issue. Notable changes are recorded in [`CHANGELOG.md`](CHANGELOG.md).

## License

Copyright 2026 Yerly Tech.

Licensed under the [Apache License, Version 2.0](LICENSE).
