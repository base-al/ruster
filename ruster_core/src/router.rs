use crate::controller::Controller;
use crate::view::View;

type ViewFactory = Box<dyn Fn() -> Box<dyn View>>;
type ControllerFactory = Box<dyn Fn() -> Box<dyn Controller>>;

/// A route entry: name, path, view factory, controller factory.
pub struct Route {
    pub name: String,
    pub path: String,
    pub view_factory: ViewFactory,
    pub controller_factory: ControllerFactory,
}

/// Router maps route names to View + Controller factories.
pub struct Router {
    routes: Vec<Route>,
    initial_route: Option<String>,
}

impl Router {
    pub fn new() -> Self {
        Router {
            routes: Vec::new(),
            initial_route: None,
        }
    }

    /// Add a route. Returns `&mut Self` for chaining.
    pub fn route(
        &mut self,
        name: &str,
        _path: &str,
        view_factory: impl Fn() -> Box<dyn View> + 'static,
        controller_factory: impl Fn() -> Box<dyn Controller> + 'static,
    ) -> &mut Self {
        self.routes.push(Route {
            name: name.to_string(),
            path: _path.to_string(),
            view_factory: Box::new(view_factory),
            controller_factory: Box::new(controller_factory),
        });
        self
    }

    /// Set the initial route name.
    pub fn initial(&mut self, name: &str) -> &mut Self {
        self.initial_route = Some(name.to_string());
        self
    }

    /// Get the initial route name.
    pub fn initial_route(&self) -> Option<&str> {
        self.initial_route.as_deref()
    }

    /// Find a route by name.
    pub fn find(&self, name: &str) -> Option<&Route> {
        self.routes.iter().find(|r| r.name == name)
    }

    /// Get all routes.
    pub fn routes(&self) -> &[Route] {
        &self.routes
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}
