use ruster_core::{AppState, Model, Navigator, Router};

struct TestState {
    value: i32,
}

impl TestState {
    fn new(value: i32) -> Self {
        TestState { value }
    }
}

impl Model for TestState {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn type_name(&self) -> &'static str {
        "TestState"
    }
}

#[test]
fn appstate_register_and_get() {
    let mut state = AppState::new();
    state.register(TestState::new(42));
    let ts = state.get::<TestState>().unwrap();
    assert_eq!(ts.value, 42);
}

#[test]
fn appstate_get_returns_none_for_unregistered() {
    let state = AppState::new();
    assert!(state.get::<TestState>().is_none());
}

#[test]
fn appstate_get_mut() {
    let mut state = AppState::new();
    state.register(TestState::new(0));
    {
        let ts = state.get_mut::<TestState>().unwrap();
        ts.value = 100;
    }
    let ts = state.get::<TestState>().unwrap();
    assert_eq!(ts.value, 100);
}

#[test]
fn navigator_push_and_current() {
    let mut nav = Navigator::new("/".to_string());
    assert_eq!(nav.current(), "/");
    nav.push("/settings");
    assert_eq!(nav.current(), "/settings");
}

#[test]
fn navigator_pop() {
    let mut nav = Navigator::new("/".to_string());
    nav.push("/settings");
    assert!(nav.pop());
    assert_eq!(nav.current(), "/");
}

#[test]
fn navigator_pop_at_root_returns_false() {
    let mut nav = Navigator::new("/".to_string());
    assert!(!nav.pop());
    assert_eq!(nav.current(), "/");
}

#[test]
fn router_route_and_find() {
    let mut router = Router::new();
    router
        .route(
            "home",
            "/",
            || {
                struct DummyView;
                impl Default for DummyView {
                    fn default() -> Self {
                        DummyView
                    }
                }
                impl ruster_core::View for DummyView {
                    fn build(
                        &self,
                        _state: &AppState,
                    ) -> Box<dyn ruster_widgets::Widget> {
                        Box::new(ruster_widgets::Text::new("test"))
                    }
                }
                Box::new(DummyView) as Box<dyn ruster_core::View>
            },
            || {
                struct DummyCtrl;
                impl Default for DummyCtrl {
                    fn default() -> Self {
                        DummyCtrl
                    }
                }
                impl ruster_core::Controller for DummyCtrl {
                    fn handle_event(
                        &mut self,
                        _event: &ruster_core::RusterEvent,
                        _state: &mut AppState,
                        _nav: &mut Navigator,
                    ) {
                    }
                }
                Box::new(DummyCtrl) as Box<dyn ruster_core::Controller>
            },
        )
        .initial("home");

    assert!(router.find("home").is_some());
    assert!(router.find("nonexistent").is_none());
    assert_eq!(router.initial_route(), Some("home"));
}
