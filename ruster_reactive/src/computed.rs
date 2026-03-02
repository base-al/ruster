use crate::scope::{next_subscriber_id, track};
use crate::signal::Signal;

/// A derived reactive value that auto-updates when its dependencies change.
pub struct Computed<T: Clone + PartialEq + 'static> {
    cached: Signal<T>,
    compute: Box<dyn Fn() -> T>,
    subscriber_id: u64,
}

impl<T: Clone + PartialEq + 'static> Computed<T> {
    /// Create a computed value from a function.
    /// The function is immediately evaluated and its signal dependencies tracked.
    pub fn new(compute: impl Fn() -> T + 'static) -> Self {
        let subscriber_id = next_subscriber_id();
        let initial = track(subscriber_id, &compute);
        let cached = Signal::new(initial);
        Computed {
            cached,
            compute: Box::new(compute),
            subscriber_id,
        }
    }

    /// Read the current computed value.
    pub fn get(&self) -> T {
        self.cached.get()
    }

    /// Re-evaluate the compute function and update if changed.
    pub fn recompute(&self) {
        let new_value = track(self.subscriber_id, &*self.compute);
        self.cached.set(new_value);
    }

    /// Get the subscriber id for this computed value.
    pub fn subscriber_id(&self) -> u64 {
        self.subscriber_id
    }
}
