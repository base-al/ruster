use std::collections::HashMap;

use crate::event::RusterEvent;
use crate::navigator::Navigator;
use crate::state::AppState;

/// Trait for Controller types. Controllers handle events and mutate state.
/// Implemented by `class!` macro for `extends Controller`.
pub trait Controller: 'static {
    /// Handle an event. Controllers read events, look up action strings,
    /// and mutate model state via Signals.
    fn handle_event(&mut self, event: &RusterEvent, state: &mut AppState, nav: &mut Navigator);

    /// Create a boxed instance of this controller.
    fn boxed() -> Box<dyn Controller>
    where
        Self: Sized + Default,
    {
        Box::new(Self::default())
    }
}

/// Mixin for controllers: maps widget IDs to action strings.
pub struct ActionMap {
    actions: HashMap<u64, String>,
}

impl ActionMap {
    pub fn new() -> Self {
        ActionMap {
            actions: HashMap::new(),
        }
    }

    /// Register an action string for a widget id.
    pub fn register(&mut self, widget_id: u64, action: String) {
        self.actions.insert(widget_id, action);
    }

    /// Look up the action for a widget id.
    pub fn action_for(&self, widget_id: u64) -> Option<&str> {
        self.actions.get(&widget_id).map(|s| s.as_str())
    }

    /// Clear all action mappings (called before each build).
    pub fn clear(&mut self) {
        self.actions.clear();
    }
}

impl Default for ActionMap {
    fn default() -> Self {
        Self::new()
    }
}
