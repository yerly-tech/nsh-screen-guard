//! The guard on macOS: every window of the app gets
//! `NSWindow.sharingType = .none`, which asks the system to leave its
//! content out of screen capture. The setting is restored when the last
//! guard goes, and a window that was already at `.none` keeps it. Windows
//! opened while a guard is held are guarded when they become key, and every
//! window of the app is guarded, visible or not.
//!
//! Apple: https://developer.apple.com/documentation/appkit/nswindow
//! https://developer.apple.com/documentation/appkit/nswindow/sharingtype
//! https://developer.apple.com/documentation/appkit/nswindowsharingtype/none
//! https://developer.apple.com/documentation/appkit/nswindow/didbecomekeynotification
//! (the AppKit reference, read before this code).

use std::{cell::RefCell, ptr::NonNull};

use block2::RcBlock;
use nsh_platform_macos::objc2::{MainThreadMarker, Message, rc::Retained, runtime::ProtocolObject};
use nsh_platform_macos::objc2_app_kit::{
    NSApplication, NSWindow, NSWindowDidBecomeKeyNotification, NSWindowSharingType,
};
use nsh_platform_macos::objc2_foundation::{
    NSNotification, NSNotificationCenter, NSObjectProtocol,
};

use crate::saved::Saved;

/// Whether this platform supports the guard.
pub(super) const SUPPORTED: bool = true;

/// One window and the sharing type it had before the first guard.
type WindowSaved = (Retained<NSWindow>, NSWindowSharingType);

thread_local! {
    /// The windows the guard changed, by their AppKit object address.
    static SAVED: RefCell<Saved<usize, WindowSaved>> = const { RefCell::new(Saved::new()) };
    /// The observer that guards a window opened while a guard is held.
    static OBSERVER: RefCell<Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>> =
        const { RefCell::new(None) };
}

/// Applies the guard to the app windows on the main thread, and follows the
/// windows that become key while it is held.
pub(super) fn apply() {
    drop(nsh_core::element::run_on_main_thread(|| {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let app = NSApplication::sharedApplication(mtm);
        guard_windows(&app);
        observe_new_windows();
    }));
}

/// Restores the windows on the main thread and stops following new ones.
pub(super) fn clear() {
    drop(nsh_core::element::run_on_main_thread(|| {
        SAVED.with(|saved| {
            let mut saved = saved.borrow_mut();
            for (_, (window, previous)) in saved.drain() {
                if window.sharingType() == NSWindowSharingType::None {
                    window.setSharingType(previous);
                }
            }
        });
        OBSERVER.with(|observer| {
            if let Some(observer) = observer.borrow_mut().take() {
                // SAFETY: the observer token came from the default center,
                // and nothing uses it after this call.
                unsafe {
                    NSNotificationCenter::defaultCenter().removeObserver(observer.as_ref());
                }
            }
        });
    }));
}

/// macOS reports no recording state here; the guard itself keeps the
/// window out of captures.
pub(super) fn captured() -> bool {
    false
}

/// Guards every window the app has, visible or not, and keeps the state each
/// window had before the first guard.
fn guard_windows(app: &NSApplication) {
    SAVED.with(|saved| {
        let mut saved = saved.borrow_mut();
        for window in app.windows().iter() {
            let key = Retained::as_ptr(&window) as usize;
            if saved.contains(&key) {
                if window.sharingType() != NSWindowSharingType::None {
                    window.setSharingType(NSWindowSharingType::None);
                }
                continue;
            }
            let previous = window.sharingType();
            saved.remember(key, (window.retain(), previous));
            if previous != NSWindowSharingType::None {
                window.setSharingType(NSWindowSharingType::None);
            }
        }
    });
}

/// Watches for a window becoming key, so a sheet or a window opened while a
/// guard is held is guarded too. The observer is removed by `clear`.
fn observe_new_windows() {
    OBSERVER.with(|slot| {
        if slot.borrow().is_some() {
            return;
        }
        let block = RcBlock::new(|_: NonNull<NSNotification>| {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            guard_windows(&NSApplication::sharedApplication(mtm));
        });
        // SAFETY: AppKit posts this notification on the main thread, where
        // the block reads AppKit; no queue runs it on another one.
        let observer = unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(NSWindowDidBecomeKeyNotification),
                None,
                None,
                &block,
            )
        };
        *slot.borrow_mut() = Some(observer);
    });
}
