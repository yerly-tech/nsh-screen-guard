//! The guard counter: a pure count of live guards, tested on every
//! target. The platform work happens only on the 0 -> 1 and 1 -> 0
//! transitions, so nested guards keep the window guarded until the last
//! one is released.

use std::sync::atomic::{AtomicUsize, Ordering};

/// A count of live guards.
#[derive(Debug, Default)]
pub(crate) struct Counter {
    guards: AtomicUsize,
}

impl Counter {
    /// A counter with no guards.
    pub(crate) const fn new() -> Self {
        Self {
            guards: AtomicUsize::new(0),
        }
    }

    /// Takes a guard; true when it is the first, so the platform must
    /// apply the guard now.
    pub(crate) fn acquire(&self) -> bool {
        self.guards.fetch_add(1, Ordering::AcqRel) == 0
    }

    /// Releases a guard; true when it was the last, so the platform must
    /// clear the guard now. A release at zero (a lease that outlived a
    /// reset) leaves zero at zero and returns false.
    pub(crate) fn release(&self) -> bool {
        let mut guards = self.guards.load(Ordering::Acquire);
        loop {
            if guards == 0 {
                return false;
            }
            match self.guards.compare_exchange_weak(
                guards,
                guards - 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return guards == 1,
                Err(current) => guards = current,
            }
        }
    }

    /// The guards alive now.
    pub(crate) fn count(&self) -> usize {
        self.guards.load(Ordering::Acquire)
    }

    /// Forgets every guard (a new app starts with none).
    pub(crate) fn reset(&self) {
        self.guards.store(0, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::Counter;

    #[test]
    fn one_guard_guards() {
        let counter = Counter::new();
        assert_eq!(counter.count(), 0);
        assert!(counter.acquire());
        assert_eq!(counter.count(), 1);
    }

    #[test]
    fn nested_guards_keep_guarding() {
        let counter = Counter::new();
        assert!(counter.acquire());
        assert!(!counter.acquire());
        assert!(!counter.acquire());
        assert_eq!(counter.count(), 3);
    }

    #[test]
    fn the_last_release_unguards() {
        let counter = Counter::new();
        counter.acquire();
        counter.acquire();
        assert!(!counter.release());
        assert_eq!(counter.count(), 1);
        assert!(counter.release());
        assert_eq!(counter.count(), 0);
    }

    #[test]
    fn a_release_at_zero_never_wraps() {
        let counter = Counter::new();
        assert!(!counter.release());
        assert_eq!(counter.count(), 0);
        assert!(counter.acquire());
        assert_eq!(counter.count(), 1);
    }

    #[test]
    fn a_reset_forgets_every_guard() {
        let counter = Counter::new();
        counter.acquire();
        counter.acquire();
        counter.reset();
        assert_eq!(counter.count(), 0);
        assert!(counter.acquire());
    }
}
