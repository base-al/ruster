use ruster_reactive::{Computed, Signal, Watch, track, next_subscriber_id};

#[test]
fn signal_get_returns_initial_value() {
    let sig = Signal::new(42);
    assert_eq!(sig.get(), 42);
}

#[test]
fn signal_set_updates_value() {
    let sig = Signal::new(0);
    sig.set(10);
    assert_eq!(sig.get(), 10);
}

#[test]
fn signal_set_no_change_does_not_notify() {
    let sig = Signal::new(5);
    // Set same value - should not panic or cause issues
    sig.set(5);
    assert_eq!(sig.get(), 5);
}

#[test]
fn signal_update_with_function() {
    let sig = Signal::new(10);
    sig.update(|v| v + 5);
    assert_eq!(sig.get(), 15);
}

#[test]
fn signal_clone_shares_value() {
    let sig1 = Signal::new(1);
    let sig2 = sig1.clone();
    sig1.set(42);
    assert_eq!(sig2.get(), 42);
}

#[test]
fn signal_tracks_subscribers() {
    let sig = Signal::new(0);
    let sub_id = next_subscriber_id();
    track(sub_id, || {
        sig.get(); // should register subscriber
    });
    assert!(sig.subscriber_ids().contains(&sub_id));
}

#[test]
fn signal_unsubscribe_removes_subscriber() {
    let sig = Signal::new(0);
    let sub_id = next_subscriber_id();
    track(sub_id, || {
        sig.get();
    });
    assert!(sig.subscriber_ids().contains(&sub_id));
    sig.unsubscribe(sub_id);
    assert!(!sig.subscriber_ids().contains(&sub_id));
}

#[test]
fn computed_derives_value() {
    let count = Signal::new(5);
    let count_clone = count.clone();
    let doubled = Computed::new(move || count_clone.get() * 2);
    assert_eq!(doubled.get(), 10);
}

#[test]
fn computed_recomputes_on_dependency_change() {
    let count = Signal::new(3);
    let count_clone = count.clone();
    let doubled = Computed::new(move || count_clone.get() * 2);
    assert_eq!(doubled.get(), 6);
    count.set(10);
    doubled.recompute();
    assert_eq!(doubled.get(), 20);
}

#[test]
fn watch_runs_immediately() {
    use std::cell::RefCell;
    use std::rc::Rc;

    let ran = Rc::new(RefCell::new(false));
    let ran_clone = ran.clone();
    let _watch = Watch::new(move || {
        *ran_clone.borrow_mut() = true;
    });
    assert!(*ran.borrow());
}

#[test]
fn watch_tracks_dependencies() {
    let sig = Signal::new(0);
    let sig_clone = sig.clone();
    let watch = Watch::new(move || {
        sig_clone.get();
    });
    // The watch should have a subscriber id
    assert!(watch.subscriber_id() > 0);
}

#[test]
fn signal_string_type() {
    let sig = Signal::new(String::from("hello"));
    assert_eq!(sig.get(), "hello");
    sig.set("world".to_string());
    assert_eq!(sig.get(), "world");
}

#[test]
fn signal_with_vec() {
    let sig = Signal::new(vec![1, 2, 3]);
    assert_eq!(sig.get(), vec![1, 2, 3]);
    sig.set(vec![4, 5]);
    assert_eq!(sig.get(), vec![4, 5]);
}
