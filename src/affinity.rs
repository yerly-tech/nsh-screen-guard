//! The display-affinity bookkeeping of the Windows guard, kept free of
//! Win32 types so it runs and is tested on every target. `windows.rs`
//! turns these numbers into `WINDOW_DISPLAY_AFFINITY` values.
//!
//! The values are the Win32 `WDA_NONE`, `WDA_MONITOR` and
//! `WDA_EXCLUDEFROMCAPTURE` constants (`windows` 0.62.2,
//! `Win32::UI::WindowsAndMessaging`).

#![cfg_attr(not(target_os = "windows"), allow(dead_code))]

/// Win32 `WDA_NONE`: the window is captured as usual.
pub(crate) const WDA_NONE: u32 = 0;

/// Win32 `WDA_MONITOR`: the window appears black in a capture.
pub(crate) const WDA_MONITOR: u32 = 1;

/// Win32 `WDA_EXCLUDEFROMCAPTURE`: the window is left out of a capture.
pub(crate) const WDA_EXCLUDEFROMCAPTURE: u32 = 17;

/// The affinity to set on a window: exclude it from capture, or show it
/// black once `WDA_EXCLUDEFROMCAPTURE` has failed on this Windows.
pub(crate) fn target_affinity(fallback: bool) -> u32 {
    if fallback {
        WDA_MONITOR
    } else {
        WDA_EXCLUDEFROMCAPTURE
    }
}

/// Whether a failed `SetWindowDisplayAffinity` switches the guard to the
/// `WDA_MONITOR` fallback: only the first failure does, so the fallback is
/// logged and chosen once.
pub(crate) fn use_fallback(fallback: bool, failed: bool) -> bool {
    failed && !fallback
}

/// The affinity to put back on a window whose saved affinity is `saved`,
/// when its affinity now is `current`: only an affinity the guard set
/// (`WDA_EXCLUDEFROMCAPTURE` or `WDA_MONITOR`) is restored over, so a value
/// another owner set meanwhile is left alone.
pub(crate) fn restore_affinity(saved: u32, current: u32) -> Option<u32> {
    (current == WDA_EXCLUDEFROMCAPTURE || current == WDA_MONITOR).then_some(saved)
}

#[cfg(test)]
mod tests {
    use super::{
        WDA_EXCLUDEFROMCAPTURE, WDA_MONITOR, WDA_NONE, restore_affinity, target_affinity,
        use_fallback,
    };

    #[test]
    fn the_guard_sets_exclude_first() {
        assert_eq!(target_affinity(false), WDA_EXCLUDEFROMCAPTURE);
    }

    #[test]
    fn a_refused_exclude_falls_back_to_monitor_once() {
        assert_eq!(target_affinity(true), WDA_MONITOR);
        assert!(use_fallback(false, true));
        assert!(!use_fallback(true, true));
        assert!(!use_fallback(false, false));
    }

    #[test]
    fn a_guarded_window_restores_the_affinity_from_before_the_guard() {
        assert_eq!(
            restore_affinity(WDA_NONE, WDA_EXCLUDEFROMCAPTURE),
            Some(WDA_NONE)
        );
        assert_eq!(
            restore_affinity(WDA_MONITOR, WDA_EXCLUDEFROMCAPTURE),
            Some(WDA_MONITOR)
        );
        assert_eq!(restore_affinity(WDA_NONE, WDA_MONITOR), Some(WDA_NONE));
    }

    #[test]
    fn an_affinity_the_guard_did_not_set_is_left_alone() {
        assert_eq!(restore_affinity(WDA_NONE, WDA_NONE), None);
        assert_eq!(restore_affinity(WDA_NONE, 3), None);
    }
}
