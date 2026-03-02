use std::any::Any;

/// Trait for Model types. Models hold reactive state (Signals).
/// Implemented by the `class!` macro for `extends Model`.
pub trait Model: Any {
    /// Returns this model as `&dyn Any` for downcasting.
    fn as_any(&self) -> &dyn Any;

    /// Returns this model as `&mut dyn Any` for downcasting.
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// Type name for debugging.
    fn type_name(&self) -> &'static str;
}
