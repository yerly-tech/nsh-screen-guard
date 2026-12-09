//! What the guard changed, and how to put it back: one entry per window,
//! with the state from before the first guard touched it. A window guarded
//! again keeps that first state, so the last release never restores the
//! secure state the guard set itself.

/// The state saved for each window the guard changed, in the order the
/// windows were first seen.
#[derive(Debug)]
pub(crate) struct Saved<K, V> {
    entries: Vec<(K, V)>,
}

impl<K: PartialEq, V> Saved<K, V> {
    /// An empty record.
    pub(crate) const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Whether `key` is recorded.
    pub(crate) fn contains(&self, key: &K) -> bool {
        self.entries.iter().any(|(recorded, _)| recorded == key)
    }

    /// Records `key` and its state, unless it is recorded already: true when
    /// this call recorded it. A second guard of the same window keeps the
    /// state from before the first.
    pub(crate) fn remember(&mut self, key: K, state: V) -> bool {
        if self.contains(&key) {
            return false;
        }
        self.entries.push((key, state));
        true
    }

    /// Takes every recorded window and its state, and empties the record.
    pub(crate) fn drain(&mut self) -> std::vec::Drain<'_, (K, V)> {
        self.entries.drain(..)
    }
}

impl<K: PartialEq, V> Default for Saved<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Saved;

    #[test]
    fn a_window_is_remembered_once() {
        let mut saved = Saved::new();
        assert!(saved.remember(1, "window 1"));
        assert!(!saved.remember(1, "changed later"));
        assert!(saved.contains(&1));
        assert_eq!(saved.drain().collect::<Vec<_>>(), vec![(1, "window 1")]);
        assert!(saved.drain().next().is_none());
    }

    #[test]
    fn draining_restores_every_window_in_order() {
        let mut saved = Saved::new();
        saved.remember(1, "one");
        saved.remember(2, "two");
        saved.remember(1, "one again");
        assert_eq!(
            saved.drain().collect::<Vec<_>>(),
            vec![(1, "one"), (2, "two")]
        );
    }

    #[test]
    fn a_drained_record_can_be_remembered_again() {
        let mut saved = Saved::default();
        saved.remember(7, 1);
        {
            let mut drained = saved.drain();
            assert_eq!(drained.next(), Some((7, 1)));
            assert_eq!(drained.next(), None);
        }
        assert!(saved.remember(7, 2));
        assert!(saved.contains(&7));
    }
}
