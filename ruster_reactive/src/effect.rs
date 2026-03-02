use crate::scope::{next_subscriber_id, track};

/// A side effect that runs when its signal dependencies change.
/// Similar to Vue's `watch` or SolidJS's `createEffect`.
pub struct Watch {
    watch_fn: Box<dyn Fn()>,
    subscriber_id: u64,
}

impl Watch {
    /// Create a watcher. The function runs immediately to capture dependencies,
    /// and will re-run whenever those dependencies change.
    pub fn new(watch_fn: impl Fn() + 'static) -> Self {
        let subscriber_id = next_subscriber_id();
        // Run once immediately to track dependencies
        track(subscriber_id, &watch_fn);
        Watch {
            watch_fn: Box::new(watch_fn),
            subscriber_id,
        }
    }

    /// Re-run the watcher.
    pub fn run(&self) {
        track(self.subscriber_id, &*self.watch_fn);
    }

    /// Get the subscriber id for this watcher.
    pub fn subscriber_id(&self) -> u64 {
        self.subscriber_id
    }
}
