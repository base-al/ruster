use crate::state::AppState;
use ruster_widgets::Widget;

/// Trait for View types. Views are stateless — they build a widget tree
/// from the current AppState. Implemented by `class!` macro for `extends View`.
pub trait View: 'static {
    /// Build the widget tree for this view.
    fn build(&self, state: &AppState) -> Box<dyn Widget>;

    /// Create a boxed instance of this view.
    fn boxed() -> Box<dyn View>
    where
        Self: Sized + Default,
    {
        Box::new(Self::default())
    }
}
