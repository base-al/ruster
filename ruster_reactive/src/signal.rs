use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::scope::{current_subscriber, SubscriberCallback, SubscriberId};

/// A reactive value that notifies subscribers when it changes.
pub struct Signal<T> {
    inner: Rc<SignalInner<T>>,
}

struct SignalInner<T> {
    value: RefCell<T>,
    subscribers: RefCell<HashMap<SubscriberId, SubscriberCallback>>,
}

impl<T: Clone + PartialEq + 'static> Signal<T> {
    /// Create a new signal with the given initial value.
    pub fn new(value: T) -> Self {
        Signal {
            inner: Rc::new(SignalInner {
                value: RefCell::new(value),
                subscribers: RefCell::new(HashMap::new()),
            }),
        }
    }

    /// Read the current value. If called inside a reactive scope,
    /// the current subscriber is automatically registered.
    pub fn get(&self) -> T {
        if let Some(sub_id) = current_subscriber() {
            // Register this subscriber if not already registered.
            // We can't store a meaningful callback here at get-time,
            // so we store a no-op. The real notification happens via
            // the changed_signals list in the app loop.
            self.inner
                .subscribers
                .borrow_mut()
                .entry(sub_id)
                .or_insert_with(|| Box::new(|| {}));
        }
        self.inner.value.borrow().clone()
    }

    /// Set a new value. If it differs from the current value,
    /// all subscribers are notified.
    pub fn set(&self, new_value: T) {
        let changed = {
            let current = self.inner.value.borrow();
            *current != new_value
        };
        if changed {
            *self.inner.value.borrow_mut() = new_value;
            self.notify();
        }
    }

    /// Update the value using a function. Notifies if changed.
    pub fn update(&self, f: impl FnOnce(&T) -> T) {
        let new_value = {
            let current = self.inner.value.borrow();
            f(&*current)
        };
        self.set(new_value);
    }

    /// Subscribe a callback to this signal. Returns the subscriber id.
    pub fn subscribe(&self, id: SubscriberId, callback: SubscriberCallback) {
        self.inner.subscribers.borrow_mut().insert(id, callback);
    }

    /// Remove a subscriber.
    pub fn unsubscribe(&self, id: SubscriberId) {
        self.inner.subscribers.borrow_mut().remove(&id);
    }

    /// Get the list of currently subscribed subscriber IDs.
    pub fn subscriber_ids(&self) -> Vec<SubscriberId> {
        self.inner.subscribers.borrow().keys().copied().collect()
    }

    fn notify(&self) {
        let subscribers: Vec<SubscriberCallback> = {
            // We need to collect callbacks to avoid borrow issues
            // Actually we can't move out of the map, so we just call them in place
            let subs = self.inner.subscribers.borrow();
            // We can't easily clone Box<dyn Fn()>, so just call them while borrowed
            // But this could cause re-entrancy issues. For now, collect IDs.
            drop(subs);
            vec![]
        };
        // Call all subscriber callbacks
        let subs = self.inner.subscribers.borrow();
        for callback in subs.values() {
            callback();
        }
        drop(subscribers);
    }
}

impl<T: Clone + PartialEq + 'static> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Signal {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl<T: Clone + PartialEq + fmt::Debug + 'static> fmt::Debug for Signal<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Signal")
            .field("value", &*self.inner.value.borrow())
            .finish()
    }
}
