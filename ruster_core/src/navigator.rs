/// Navigation controller for switching between routes/screens.
pub struct Navigator {
    current_route: String,
    history: Vec<String>,
}

impl Navigator {
    pub fn new(initial_route: String) -> Self {
        Navigator {
            current_route: initial_route.clone(),
            history: vec![initial_route],
        }
    }

    /// Navigate to a named route.
    pub fn push(&mut self, route: &str) {
        self.history.push(route.to_string());
        self.current_route = route.to_string();
    }

    /// Go back to the previous route.
    pub fn pop(&mut self) -> bool {
        if self.history.len() > 1 {
            self.history.pop();
            self.current_route = self.history.last().unwrap().clone();
            true
        } else {
            false
        }
    }

    /// Get the current route name.
    pub fn current(&self) -> &str {
        &self.current_route
    }
}
