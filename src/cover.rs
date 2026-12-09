/// Whether guarded content needs a cover for capture or a system snapshot.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub(crate) fn should_cover(guard_count: usize, captured: bool, active: bool) -> bool {
    guard_count > 0 && (captured || !active)
}

#[cfg(test)]
mod tests {
    use super::should_cover;

    #[test]
    fn no_guard_never_covers() {
        assert!(!should_cover(0, false, true));
        assert!(!should_cover(0, true, true));
        assert!(!should_cover(0, false, false));
    }

    #[test]
    fn an_active_guard_covers_only_during_capture() {
        assert!(!should_cover(1, false, true));
        assert!(should_cover(1, true, true));
        assert!(should_cover(2, true, true));
    }

    #[test]
    fn an_inactive_app_always_covers_live_guards() {
        assert!(should_cover(1, false, false));
        assert!(should_cover(1, true, false));
        assert!(should_cover(3, false, false));
    }
}
