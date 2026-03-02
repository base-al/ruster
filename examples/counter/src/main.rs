use ruster::prelude::*;

// Material Design colors
const PRIMARY: peniko::Color = peniko::Color::from_rgba8(98, 0, 238, 255); // Deep Purple
const ON_PRIMARY: peniko::Color = peniko::Color::from_rgba8(255, 255, 255, 255);
const SURFACE: peniko::Color = peniko::Color::from_rgba8(255, 255, 255, 255);
const ON_SURFACE: peniko::Color = peniko::Color::from_rgba8(33, 33, 33, 255);
const ON_SURFACE_VARIANT: peniko::Color = peniko::Color::from_rgba8(100, 100, 100, 255);

// --- Model ---

pub struct CounterState {
    pub count: Signal<i32>,
}

impl CounterState {
    pub fn new() -> Self {
        CounterState {
            count: Signal::new(0),
        }
    }
}

impl Default for CounterState {
    fn default() -> Self {
        Self::new()
    }
}

impl Model for CounterState {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn type_name(&self) -> &'static str {
        "CounterState"
    }
}

// --- View ---

pub struct CounterView;

impl Default for CounterView {
    fn default() -> Self {
        CounterView
    }
}

impl CounterView {
    pub fn boxed() -> Box<dyn View> {
        Box::new(CounterView)
    }
}

impl View for CounterView {
    fn build(&self, state: &AppState) -> Box<dyn Widget> {
        let counter = state.get::<CounterState>().unwrap();
        let count_val = counter.count.get();

        scaffold()
            .app_bar(
                container(text("Ruster Counter").size(22.0).bold().color(ON_PRIMARY))
                    .padding(20.0)
                    .background(PRIMARY),
            )
            .body(
                column(widgets![
                    spacer(),
                    text("You have pushed the button this many times:")
                        .size(16.0)
                        .color(ON_SURFACE_VARIANT),
                    text(format!("{}", count_val))
                        .size(64.0)
                        .bold()
                        .color(ON_SURFACE),
                    spacer(),
                    row(widgets![
                        button("  -  ", "decrement").size(24.0).background(PRIMARY),
                        button("  +  ", "increment").size(24.0).background(PRIMARY),
                    ])
                    .gap(24.0)
                    .center(),
                    sized_box(0.0, 40.0),
                ])
                .center()
                .gap(8.0)
                .background(SURFACE),
            )
            .into()
    }
}

// --- Controller ---

pub struct CounterController {
    action_map: ActionMap,
}

impl Default for CounterController {
    fn default() -> Self {
        CounterController {
            action_map: ActionMap::new(),
        }
    }
}

impl CounterController {
    pub fn boxed() -> Box<dyn Controller> {
        Box::new(Self::default())
    }

    pub fn action_for(&self, widget_id: u64) -> Option<&str> {
        self.action_map.action_for(widget_id)
    }
}

impl Controller for CounterController {
    fn handle_event(&mut self, event: &RusterEvent, state: &mut AppState, _nav: &mut Navigator) {
        match event {
            RusterEvent::Tap { action, .. } => {
                let counter = state.get::<CounterState>().unwrap();
                match action.as_deref() {
                    Some("increment") => counter.count.set(counter.count.get() + 1),
                    Some("decrement") => counter.count.set(counter.count.get() - 1),
                    _ => {}
                }
            }
            RusterEvent::KeyPress { key } => {
                let counter = state.get::<CounterState>().unwrap();
                match key.as_str() {
                    "ArrowUp" => counter.count.set(counter.count.get() + 1),
                    "ArrowDown" => counter.count.set(counter.count.get() - 1),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

// --- Main ---

fn main() {
    let mut state = AppState::new();
    state.register(CounterState::new());

    let mut router = Router::new();
    router
        .route(
            "counter",
            "/",
            || CounterView::boxed(),
            || CounterController::boxed(),
        )
        .initial("counter");

    Ruster::run(router, state).unwrap();
}
