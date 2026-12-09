# Android secure flag: measured

Date: 2026-12-03 (Europe/Istanbul).

- nsh: `nsh 0.8.0 (9a8afff)`.
- Emulator: 36.6.11.0; existing AVD `bench-normal` (no AVD or system image created).
- Device: `sdk_gphone64_arm64`, Android 16, API 36, build `BE2A.250530.026.F3`.
- Image: `android-36/google_apis/arm64-v8a`, ABI `arm64-v8a`.
- App: `examples/android-measure`, calling `nsh_screen_guard::guard()` directly from Rust.

## Why the measurement app is separate

`nsh run tests/app --target android --device emulator-5554` built and installed the development host, but the app failed at startup:

```text
Error: no reactive runtime: signals are used on the engine thread, while components run
    at guard (native)
    at <anonymous> (../../../src/index.tsx:44:37)
```

A minimal TSX toggle using `ScreenGuardNative.guard()` failed with the same error on the button press. The final small Rust example avoids that nsh native-class failure and exercises the crate's public Rust `guard()` and guard-drop path. It starts with no guards; “Hide secret” takes one guard, and “Show secret” releases it. The existing test app also retains an app-level guard after “Hide secret”, so it could not provide the required zero-guard state even without the startup error.

## Commands

The emulator was already available from `emulator -list-avds`; `nsh --help` and `nsh run --help` document `--target android` and `--device`. The launch and measurement commands were:

```sh
emulator -avd bench-normal -no-snapshot-save
adb wait-for-device
adb shell getprop ro.build.version.release
adb shell getprop ro.build.version.sdk
adb shell getprop ro.product.cpu.abi
nsh run examples/android-measure --target android --device emulator-5554

# Initially unguarded; take the only guard.
adb shell input tap 540 1340
sleep 2
adb exec-out screencap -p > docs/notes/android-measured/guarded.png

# Keep the guard held and capture recent apps.
adb shell input keyevent KEYCODE_APP_SWITCH
sleep 2
adb exec-out screencap -p > docs/notes/android-measured/recents-guarded.png

# Return to the same app, then release the only guard.
adb shell input tap 540 1000
sleep 1
adb shell input tap 540 1340
sleep 2
adb exec-out screencap -p > docs/notes/android-measured/unguarded.png

adb emu kill
```

The raw captures were 1080 x 2400. They were resized with `sips -Z 800`, producing the three checked-in 360 x 800 PNGs. Pixel checks use only Python's standard library (`docs/notes/android-measured/check.py`), not visual judgment:

```sh
python3 docs/notes/android-measured/check.py docs/notes/android-measured/guarded.png
python3 docs/notes/android-measured/check.py docs/notes/android-measured/recents-guarded.png
python3 docs/notes/android-measured/check.py docs/notes/android-measured/recents-guarded.png --crop 80,150,200,433
python3 docs/notes/android-measured/check.py docs/notes/android-measured/unguarded.png
```

The recents crop is wholly inside the measured app's thumbnail; it excludes the launcher, icons, and system controls.

## Observations

| State | Expected | Observed | Entire PNG all black/blank? | PNG |
|---|---|---|---|---|
| One guard held, app in front | `FLAG_SECURE` makes the capture blank | All 288,000 decoded pixels were RGB `(0,0,0)`; one unique RGB value | **Yes, all black** | [guarded.png](android-measured/guarded.png) |
| Same app after the only guard was released | The secret is capturable | “Unguarded”, “secret”, and “Hide secret” were captured; 256 unique RGB values | **No** | [unguarded.png](android-measured/unguarded.png) |
| Recent apps while the guard was held | The app's thumbnail is blank | The 86,600-pixel interior thumbnail crop was all RGB `(0,0,0)`; system UI around it remained visible (2,139 unique RGB values in the full PNG) | **Full PNG: no; app thumbnail: yes, all black** | [recents-guarded.png](android-measured/recents-guarded.png) |

The guarded raw capture likewise had exactly one RGB value across 2,592,000 pixels; the raw recents-thumbnail crop (`240,450,600,1300`) was all black across 780,000 pixels.

## Comparison with the README

The README Android row's screenshot and recent-apps claims matched this measurement for the public Rust API. Its “No emulator/device result” measurement cell now has a result here; README.md was left unchanged because another branch owns it.

The TSX API did **not** run on this Android/nsh combination: both `tests/app` and the minimal TSX probe failed with the `no reactive runtime` error above. This note records that defect; src/ was not changed. Obscured-window touch filtering was outside this screenshot-only job and was not measured.
