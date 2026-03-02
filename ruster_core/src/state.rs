use std::any::TypeId;
use std::collections::HashMap;

use crate::model::Model;

/// Central state container. Holds all registered Model instances.
pub struct AppState {
    models: HashMap<TypeId, Box<dyn Model>>,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            models: HashMap::new(),
        }
    }

    /// Register a model instance. Only one instance per concrete type.
    pub fn register<M: Model + 'static>(&mut self, model: M) {
        self.models.insert(TypeId::of::<M>(), Box::new(model));
    }

    /// Get a reference to a registered model by type.
    pub fn get<M: Model + 'static>(&self) -> Option<&M> {
        self.models
            .get(&TypeId::of::<M>())
            .and_then(|m| m.as_any().downcast_ref::<M>())
    }

    /// Get a mutable reference to a registered model by type.
    pub fn get_mut<M: Model + 'static>(&mut self) -> Option<&mut M> {
        self.models
            .get_mut(&TypeId::of::<M>())
            .and_then(|m| m.as_any_mut().downcast_mut::<M>())
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
