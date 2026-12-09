//! Keep sensitive Native Shell screens out of screenshots, recordings and
//! tapjacking. An nshm: apps add it with `nsh add nsh-screen-guard`, import
//! the TSX hook and wrapper from `nsh-screen-guard`, and Rust code calls
//! [`guard`].
//!
//! Guards nest: the window stays guarded until the last [`Guard`] is
//! released. On Android the window gets `FLAG_SECURE` and its root view
//! drops touches while another window covers it; on macOS the app windows
//! are left out of screen capture with `NSWindow.sharingType = .none`. On
//! iOS a blurred cover hides guarded content during capture and inactive
//! snapshots. On Windows every top-level window of the app gets
//! `WDA_EXCLUDEFROMCAPTURE` (or `WDA_MONITOR` before Windows 10 version
//! 2004), and its previous affinity is restored when the last guard goes.
//! Linux and the web are later tasks: [`supported`] is false and the guard
//! does nothing, without throwing.

mod counter;
mod cover;
mod fake;

#[cfg(any(target_os = "windows", test))]
mod affinity;

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod saved;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(any(
    target_os = "android",
    target_os = "ios",
    target_os = "macos",
    target_os = "windows"
)))]
mod none;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
use self::windows as platform;
#[cfg(target_os = "android")]
use android as platform;
#[cfg(target_os = "ios")]
use ios as platform;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(not(any(
    target_os = "android",
    target_os = "ios",
    target_os = "macos",
    target_os = "windows"
)))]
use none as platform;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use nsh_core::prelude::*;

use self::counter::Counter;
use self::fake::FakeScreenGuard;

/// Every live guard, process-wide.
pub(crate) static COUNTER: Counter = Counter::new();

/// What the platform last said about a recording or a mirroring.
pub(crate) static CAPTURED: AtomicBool = AtomicBool::new(false);

/// Whether this platform supports the guard: Android, iOS, macOS and
/// Windows now, the others in later tasks.
pub fn supported() -> bool {
    platform::SUPPORTED
}

/// Whether the screen is being recorded or mirrored, where the platform
/// says so. Android, macOS and Windows report false (their guard blanks or
/// leaves out the capture already); the fake of a headless run can set it.
pub fn captured() -> bool {
    CAPTURED.load(Ordering::Acquire) || platform::captured()
}

pub(crate) fn set_captured(value: bool) {
    CAPTURED.store(value, Ordering::Release);
}

/// Takes a guard; the window is guarded until it is dropped or
/// [`Guard::release`]d. Nested guards share the same window guard.
pub fn guard() -> Guard {
    if COUNTER.acquire() && !fake::active() {
        platform::apply();
    }
    Guard { lease: Some(Lease) }
}

/// One guard. Its window guard goes on drop, or at once with
/// [`Guard::release`], but only after the last guard is gone.
#[class]
#[derive(Debug)]
pub struct Guard {
    lease: Option<Lease>,
}

impl Guard {
    fn new() -> Self {
        guard()
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        drop(self.lease.take());
    }
}

#[class]
impl Guard {
    /// Releases this guard now; the window stays guarded while another
    /// guard lives.
    pub fn release(&mut self) {
        drop(self.lease.take());
    }

    /// Whether the screen is being recorded or mirrored (see
    /// [`captured`]).
    #[getter]
    pub fn captured(&self) -> bool {
        captured()
    }
}

/// One held guard; releasing it is the last release when the count falls
/// to zero.
#[derive(Debug)]
struct Lease;

impl Drop for Lease {
    fn drop(&mut self) {
        if COUNTER.release() && !fake::active() {
            platform::clear();
        }
    }
}

/// What TSX imports from `nsh-screen-guard/native`: the hook works
/// through it.
#[module]
pub(crate) struct ScreenGuardNative;

#[module]
impl ScreenGuardNative {
    /// Takes a guard for the caller to hold, and to release when its
    /// owner goes away.
    pub(crate) fn guard() -> Instance<Guard> {
        Instance::new(Guard::new())
    }

    /// Whether this platform supports the guard; the headless fake does.
    pub(crate) fn supported() -> bool {
        fake::active() || supported()
    }

    /// Whether the screen is being recorded or mirrored.
    pub(crate) fn captured() -> bool {
        captured()
    }
}

/// The set apps import from `nsh-screen-guard/native`, and the fake a
/// headless run installs in place of the platforms.
#[native_module("nsh-screen-guard/native")]
fn native(registry: &mut Registry) {
    registry
        .class::<Guard>()
        .module::<ScreenGuardNative>()
        .fake(fake::NAME, Arc::new(FakeScreenGuard));
}
