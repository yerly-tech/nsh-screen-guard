//! The guard on Windows: every top-level window of this process gets
//! `WDA_EXCLUDEFROMCAPTURE`, which leaves it out of screen capture. The
//! affinity each window had before the first guard is restored when the
//! last guard goes; a window destroyed meanwhile is skipped. Windows 10
//! before version 2004 refuses `WDA_EXCLUDEFROMCAPTURE`, so the guard falls
//! back to `WDA_MONITOR` and the window shows black in a capture instead.
//!
//! Win32 reference (read from the `windows` 0.62.2 bindings):
//! https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumwindows
//! https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid
//! https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowdisplayaffinity
//! https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity
//! https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-iswindow

use std::{cell::RefCell, process};

use ::windows::{
    Win32::{
        Foundation::{HWND, LPARAM, TRUE},
        UI::WindowsAndMessaging::{
            EnumWindows, GetWindowDisplayAffinity, GetWindowThreadProcessId, IsWindow,
            SetWindowDisplayAffinity, WINDOW_DISPLAY_AFFINITY,
        },
    },
    core::BOOL,
};

use crate::{affinity, saved::Saved};

/// Whether this platform supports the guard.
pub(super) const SUPPORTED: bool = true;

thread_local! {
    /// The affinity every guarded window had before the first guard.
    static SAVED: RefCell<Saved<HWND, u32>> = const { RefCell::new(Saved::new()) };
}

/// Applies the guard to every top-level window of the process on the main
/// thread, and saves the affinity each had.
pub(super) fn apply() {
    drop(nsh_core::element::run_on_main_thread(|| {
        let mut fallback = false;
        SAVED.with(|saved| {
            let mut saved = saved.borrow_mut();
            for hwnd in process_windows() {
                let mut previous = affinity::WDA_NONE;
                // Win32 `GetWindowDisplayAffinity`:
                // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowdisplayaffinity (unverified).
                // SAFETY: `hwnd` is a top-level window of this process, and
                // the out value is a live `u32`.
                if let Err(error) = unsafe { GetWindowDisplayAffinity(hwnd, &mut previous) } {
                    log::warn!("could not read the window display affinity: {error}");
                    continue;
                }
                saved.remember(hwnd, previous);
                let target = affinity::target_affinity(fallback);
                if previous == affinity::WDA_EXCLUDEFROMCAPTURE || previous == target {
                    continue;
                }
                // Win32 `SetWindowDisplayAffinity` with
                // `WDA_EXCLUDEFROMCAPTURE` (17) or `WDA_MONITOR` (1):
                // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity (unverified).
                // SAFETY: `hwnd` stays alive for the call, and the affinity
                // is one of the values that API accepts.
                if let Err(error) = unsafe {
                    SetWindowDisplayAffinity(hwnd, WINDOW_DISPLAY_AFFINITY(target))
                } {
                    if affinity::use_fallback(fallback, true) {
                        fallback = true;
                        log::warn!(
                            "WDA_EXCLUDEFROMCAPTURE is unavailable, falling back to WDA_MONITOR: {error}"
                        );
                        // Win32 `SetWindowDisplayAffinity` with `WDA_MONITOR`:
                        // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity (unverified).
                        // SAFETY: as for the call above; `WDA_MONITOR` works
                        // on the Windows versions that lack the exclude value.
                        if let Err(error) = unsafe {
                            SetWindowDisplayAffinity(
                                hwnd,
                                WINDOW_DISPLAY_AFFINITY(affinity::WDA_MONITOR),
                            )
                        } {
                            log::warn!("WDA_MONITOR also failed: {error}");
                        }
                    } else {
                        log::warn!("WDA_MONITOR failed: {error}");
                    }
                }
            }
        });
    }));
}

/// Restores every saved window on the main thread; a window destroyed
/// meanwhile is skipped, and so is an affinity another owner set after the
/// guard.
pub(super) fn clear() {
    drop(nsh_core::element::run_on_main_thread(|| {
        SAVED.with(|saved| {
            let mut saved = saved.borrow_mut();
            for (hwnd, previous) in saved.drain() {
                // Win32 `IsWindow`:
                // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-iswindow (unverified).
                // SAFETY: a plain query; a destroyed handle is the case it
                // answers false for.
                if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
                    continue;
                }
                let mut current = affinity::WDA_NONE;
                // Win32 `GetWindowDisplayAffinity`:
                // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowdisplayaffinity (unverified).
                // SAFETY: `hwnd` is alive, and the out value is a live `u32`.
                if let Err(error) = unsafe { GetWindowDisplayAffinity(hwnd, &mut current) } {
                    log::debug!(
                        "could not read the window display affinity to restore it: {error}"
                    );
                    continue;
                }
                let Some(previous) = affinity::restore_affinity(previous, current) else {
                    continue;
                };
                // Win32 `SetWindowDisplayAffinity`:
                // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity (unverified).
                // SAFETY: `hwnd` is alive, and `previous` was read from the
                // same window before the guard changed it.
                if let Err(error) =
                    unsafe { SetWindowDisplayAffinity(hwnd, WINDOW_DISPLAY_AFFINITY(previous)) }
                {
                    log::warn!("could not restore the window display affinity: {error}");
                }
            }
        });
    }));
}

/// Windows reports no recording state here; the guard itself keeps the
/// window out of captures.
pub(super) fn captured() -> bool {
    false
}

/// The top-level windows of this process, visible or not.
struct Search {
    process: u32,
    windows: Vec<HWND>,
}

/// The `EnumWindows` callback: keeps a window whose process id is ours.
unsafe extern "system" fn collect(window: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the `Search` that `process_windows` keeps alive
    // for the whole enumeration.
    let search = unsafe { &mut *(lparam.0 as *mut Search) };
    let mut process = 0;
    // Win32 `GetWindowThreadProcessId`:
    // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid (unverified).
    // SAFETY: `window` is supplied by `EnumWindows`, and the out value is a
    // live `u32`.
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    if thread != 0 && process == search.process {
        search.windows.push(window);
    }
    TRUE
}

/// Finds the windows with `EnumWindows`, because nsh exposes
/// `AppView::hwnd()` but no public way for an nshm to reach the live
/// `AppView`s.
fn process_windows() -> Vec<HWND> {
    let mut search = Search {
        process: process::id(),
        windows: Vec::new(),
    };
    // Win32 `EnumWindows`:
    // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumwindows (unverified).
    // SAFETY: `collect` only reads the `Search` that outlives the call.
    if let Err(error) =
        unsafe { EnumWindows(Some(collect), LPARAM(&mut search as *mut Search as isize)) }
    {
        log::warn!("could not enumerate the process windows: {error}");
    }
    search.windows
}
