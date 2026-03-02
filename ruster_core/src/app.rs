use crate::controller::{ActionMap, Controller};
use crate::event::RusterEvent;
use crate::navigator::Navigator;
use crate::router::Router;
use crate::state::AppState;
use crate::view::View;
use ruster_widgets::Widget;

/// The main application orchestrator.
/// Ties together MVC, routing, and the reactive system.
pub struct RusterApp {
    pub state: AppState,
    pub router: Router,
    pub navigator: Navigator,
    current_view: Option<Box<dyn View>>,
    current_controller: Option<Box<dyn Controller>>,
    pub action_map: ActionMap,
}

impl RusterApp {
    /// Create a new RusterApp from a router and state.
    pub fn new(router: Router, state: AppState) -> Self {
        let initial = router.initial_route().unwrap_or("").to_string();
        let mut app = RusterApp {
            state,
            router,
            navigator: Navigator::new(initial.clone()),
            current_view: None,
            current_controller: None,
            action_map: ActionMap::new(),
        };
        app.navigate_to(&initial);
        app
    }

    /// Navigate to a route by name, instantiating its View and Controller.
    pub fn navigate_to(&mut self, route_name: &str) {
        if let Some(route) = self.router.find(route_name) {
            self.current_view = Some((route.view_factory)());
            self.current_controller = Some((route.controller_factory)());
            self.action_map.clear();
        }
    }

    /// Build the current view's widget tree.
    pub fn build_view(&self) -> Option<Box<dyn Widget>> {
        self.current_view.as_ref().map(|v| v.build(&self.state))
    }

    /// Dispatch an event to the current controller.
    /// After handling, checks if navigation changed and switches route automatically.
    pub fn handle_event(&mut self, event: &RusterEvent) {
        let prev_route = self.navigator.current().to_string();
        if let Some(controller) = &mut self.current_controller {
            controller.handle_event(event, &mut self.state, &mut self.navigator);
        }
        // Auto-navigate if controller changed the route
        let new_route = self.navigator.current().to_string();
        if new_route != prev_route {
            self.navigate_to(&new_route);
        }
    }

    /// Register a widget action mapping (called during widget tree construction).
    pub fn register_action(&mut self, widget_id: u64, action: String) {
        self.action_map.register(widget_id, action);
    }
}
