use ruster_core::{AppState, Controller, Model, Navigator, RusterEvent, View};
use ruster_macros::class;
use ruster_widgets::Widget;

// ---------------------------------------------------------------------------
// Model form
// ---------------------------------------------------------------------------

class!(TestModel extends Model {
    count: i32 = 0,
    label: String = "hello".to_string(),
});

#[test]
fn model_struct_fields_are_signals() {
    let m = TestModel::new();
    assert_eq!(m.count.get(), 0);
    assert_eq!(m.label.get(), "hello");
}

#[test]
fn model_default_delegates_to_new() {
    let m = TestModel::default();
    assert_eq!(m.count.get(), 0);
    assert_eq!(m.label.get(), "hello");
}

#[test]
fn model_signal_set_and_get() {
    let m = TestModel::new();
    m.count.set(42);
    assert_eq!(m.count.get(), 42);
    m.label.set("world".to_string());
    assert_eq!(m.label.get(), "world");
}

#[test]
fn model_trait_type_name() {
    let m = TestModel::new();
    let model: &dyn Model = &m;
    assert_eq!(model.type_name(), "TestModel");
}

#[test]
fn model_trait_as_any_downcast() {
    let m = TestModel::new();
    m.count.set(99);
    let model: &dyn Model = &m;
    let downcasted = model.as_any().downcast_ref::<TestModel>().unwrap();
    assert_eq!(downcasted.count.get(), 99);
}

#[test]
fn model_trait_as_any_mut_downcast() {
    let mut m = TestModel::new();
    let model: &mut dyn Model = &mut m;
    let downcasted = model.as_any_mut().downcast_mut::<TestModel>().unwrap();
    downcasted.count.set(7);
    assert_eq!(downcasted.count.get(), 7);
}

// ---------------------------------------------------------------------------
// View form
// ---------------------------------------------------------------------------

class!(TestView extends View {
    fn build(&self, _state: &AppState) -> Box<dyn Widget> {
        Box::new(ruster_widgets::Text::new("test"))
    }
});

#[test]
fn view_default_creates_unit_struct() {
    let _v = TestView::default();
}

#[test]
fn view_boxed_returns_boxed_view() {
    let _b: Box<dyn View> = TestView::boxed();
}

#[test]
fn view_build_returns_widget() {
    let v = TestView;
    let state = AppState::new();
    let widget = v.build(&state);
    // Just verify it returns something without panicking
    let _ = widget;
}

// ---------------------------------------------------------------------------
// Controller form
// ---------------------------------------------------------------------------

class!(TestController extends Controller {
    fn handle_event(&mut self, _event: &RusterEvent, _state: &mut AppState, _nav: &mut Navigator) {
        // no-op for testing
    }
});

#[test]
fn controller_default_creates_with_action_map() {
    let _c = TestController::default();
}

#[test]
fn controller_boxed_returns_boxed_controller() {
    let _b: Box<dyn Controller> = TestController::boxed();
}

#[test]
fn controller_action_for_returns_none_when_empty() {
    let c = TestController::default();
    assert!(c.action_for(42).is_none());
}

#[test]
fn controller_action_map_register_and_lookup() {
    let mut c = TestController::default();
    c.action_map.register(1, "increment".to_string());
    c.action_map.register(2, "decrement".to_string());
    assert_eq!(c.action_for(1), Some("increment"));
    assert_eq!(c.action_for(2), Some("decrement"));
    assert_eq!(c.action_for(3), None);
}

#[test]
fn controller_handle_event_runs_without_panic() {
    let mut c = TestController::default();
    let mut state = AppState::new();
    let mut nav = Navigator::new("/".to_string());
    let event = RusterEvent::Tap { widget_id: 0, action: None };
    c.handle_event(&event, &mut state, &mut nav);
}
