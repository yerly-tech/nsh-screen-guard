# Why `nsh test --target macos` cannot load a TSX nshm native module

Reproduced on nsh 0.7.2 (`0c29b5e`) with the test app in this repo:

```sh
nsh test tests/app --target macos
```

```text
exit=1
✓ built the Rust crate nsh-screen-guard
✓ built the development host for macOS
error bundle failed: Error: could not load module 'nsh-screen-guard/native' (only registered native modules and bundle chunks can be imported at run time)
error tests/app/App.test.tsx: Error: could not load module 'nsh-screen-guard/native' (only registered native modules and bundle chunks can be imported at run time)
error 1 test: 0 passed, 1 failed
```

## Smallest repro

A test file in `tests/app` whose only import of the nshm is the native
specifier is enough. `native-load.test.tsx`:

```tsx
import { expect, test } from "nsh/test";
import { ScreenGuardNative } from "nsh-screen-guard/native";

test("native module loads", () => {
  expect(typeof ScreenGuardNative.supported()).toBe("boolean");
});
```

`nsh test tests/app/native-load.test.tsx --target macos` fails with the
same message. Replacing the import with a base native module passes, so the
test-file engine itself starts:

```tsx
import { expect, test } from "nsh/test";
import { Window } from "nsh/desktop";

test("base native module loads", () => {
  expect(typeof Window).toBe("function");
});
```

`nsh test tests/app/native-load.test.tsx --target macos` -> 1 passed.

## Cause

The throw is in the module loader, nsh-js 0.7.2
`src/modules.rs:1068-1080` (the message at line 1071). `load` looks the name
up in the module table by registered exports and then in the split-bundle
chunks; `nsh-screen-guard/native` is in neither, so QuickJS reports the load
failure. It is not a TSX resolution or package-path problem: the app bundle
opened by `open()` does find the same specifier on the macOS host (the
generated host registers the app set in `.nsh/rust/macos-host/main.rs:5`, and
opening the app gets past the loader).

The test file itself is still driven headlessly on every target:
nsh-testing 0.7.2 `src/run.rs:282-312` (`run_file` -> `drive`) builds the
test-file VM with `ui_sets: run.ui_sets.clone()` at `src/run.rs:324-338`,
not with the app host. Under `--target macos`, nsh gives that engine the
base set and `nsh/test` (the base native module above loads), but not the
app crates native sets. Plain `nsh test` works because its generated runner
passes both `nsh_base::registry()` and the app set
(`.nsh/rust/test/main.rs:5`), while the macOS app host is a different
process and has the app set.

So the gap is in the real-target test-file engine UI set list: it is built
from the base/test sets only, so any top-level import of an app nshm native
module in a `*.test.tsx` cannot load. The same import inside the app under
test does work. No nsh code was changed here; this note is for the desk to
decide on an upstream issue.
