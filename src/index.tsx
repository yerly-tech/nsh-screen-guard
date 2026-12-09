//! The TSX face of `nsh-screen-guard`: `useScreenGuard` and
//! `ScreenGuard` hold a Rust guard while they are mounted, and `captured`
//! follows what the platform reports (or what a test fake sets).

import { effect, signal, type Accessor } from "nsh";
import { ScreenGuardNative } from "nsh-screen-guard/native";

// How often the hook asks whether a recording started or stopped.
const POLL_MS = 200;

// What `useScreenGuard` takes.
export interface UseScreenGuardOptions {
  /// Called when the screen starts being recorded or mirrored.
  onCapture?: () => void;
}

// What `useScreenGuard` returns.
export interface ScreenGuardResult {
  /// Whether the screen is being recorded or mirrored, where the platform
  /// says so (false elsewhere).
  captured: Accessor<boolean>;
}

// The props of `ScreenGuard`.
export interface ScreenGuardProps {
  /// The content to keep out of captures while it is mounted.
  children?: JSX.Element;
  /// Called when the screen starts being recorded or mirrored.
  onCapture?: () => void;
}

// Whether this platform supports the guard.
export function supported(): boolean {
  return ScreenGuardNative.supported();
}

// Keeps the window guarded while the component is mounted; guards nest,
// and the window stays guarded until the last one goes.
export function useScreenGuard(
  options: UseScreenGuardOptions = {},
): ScreenGuardResult {
  const captured = signal(false);
  effect(() => {
    const guard = ScreenGuardNative.guard();
    let was = false;
    const update = () => {
      const now = guard.captured;
      if (now !== was) {
        was = now;
        captured.set(now);
        if (now) options.onCapture?.();
      }
    };
    update();
    const timer = setInterval(update, POLL_MS);
    return () => {
      clearInterval(timer);
      guard.release();
    };
  });
  return { captured };
}

// `useScreenGuard` as a wrapper: the same guard, around its children.
export function ScreenGuard(props: ScreenGuardProps): JSX.Element {
  useScreenGuard({ onCapture: props.onCapture });
  return <>{props.children}</>;
}
