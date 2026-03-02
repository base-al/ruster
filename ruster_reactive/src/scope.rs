use std::cell::RefCell;

/// Unique identifier for a reactive subscriber (e.g., a View).
pub type SubscriberId = u64;

/// Callback invoked when a signal changes.
pub type SubscriberCallback = Box<dyn Fn()>;

// Tracks which subscriber is currently reading signals.
// When a View calls `signal.get()`, the scope tells the signal
// who is reading so it can register that subscriber.
thread_local! {
    static CURRENT_SCOPE: RefCell<Option<SubscriberId>> = const { RefCell::new(None) };
    static NEXT_ID: RefCell<u64> = const { RefCell::new(1) };
}

/// Enter a reactive scope for the given subscriber.
/// Any `signal.get()` calls during `f` will register this subscriber.
pub fn track<R>(subscriber_id: SubscriberId, f: impl FnOnce() -> R) -> R {
    let prev = CURRENT_SCOPE.with(|s| s.borrow().clone());
    CURRENT_SCOPE.with(|s| *s.borrow_mut() = Some(subscriber_id));
    let result = f();
    CURRENT_SCOPE.with(|s| *s.borrow_mut() = prev);
    result
}

/// Get the current subscriber id, if any.
pub fn current_subscriber() -> Option<SubscriberId> {
    CURRENT_SCOPE.with(|s| *s.borrow())
}

/// Generate a unique subscriber id.
pub fn next_subscriber_id() -> SubscriberId {
    NEXT_ID.with(|id| {
        let current = *id.borrow();
        *id.borrow_mut() = current + 1;
        current
    })
}
