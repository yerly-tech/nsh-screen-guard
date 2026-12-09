//! Where the guard is not supported yet: Linux and the web.
//! It registers nothing with the platform and never throws.

/// Whether this platform supports the guard.
pub(super) const SUPPORTED: bool = false;

/// Applies the guard: nothing here.
pub(super) fn apply() {}

/// Clears the guard: nothing here.
pub(super) fn clear() {}

/// Whether the screen is being recorded: not reported here.
pub(super) fn captured() -> bool {
    false
}
