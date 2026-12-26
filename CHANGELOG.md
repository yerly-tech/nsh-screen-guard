# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- A Rust guard with nested acquire/release counting and automatic release on drop.
- TSX `useScreenGuard` and `ScreenGuard` APIs, platform support checks, recording-state polling, capture callbacks, and a test fake.
- Android screenshot, recording, recent-apps, and obscured-touch protection for the activity window in front when guarding starts.
- iOS recording and mirroring detection, a system-blur and app-icon cover, and inactive-app cover protection.
- macOS AppKit window capture exclusion, including windows that become key after guarding starts.
- Windows top-level window capture exclusion with a pre-Windows-10-version-2004 black-capture fallback and saved-affinity restoration.
- Explicit no-op behavior for Linux and the web.
- Rust unit and declaration tests, TSX hook and wrapper tests, and Linux, macOS, Windows, Android, and iOS CI build or lint coverage.
- Apache-2.0 licensing, contribution and security policies, and platform behavior and measurement documentation.
- Contributor Covenant 2.1 Code of Conduct.

### Changed

- Upgraded to nsh 0.10.1 and made the headless fake's support check independent of the host platform.
- The README's Android and iOS rows state the 2026-12-03 emulator and simulator results, and what they left unmeasured.

### Known Issues

- On macOS 27.2.1, a window set to `NSWindowSharingNone` does not return to `NSWindowSharingReadOnly` when the last guard is released; the window stays uncapturable until recreated. Measured 2026-12-02 with a standalone Objective-C probe independent of this crate.
- Android activities recreated while guarded and Windows windows opened while guarded are not covered until all guards are released and a new guard starts.
