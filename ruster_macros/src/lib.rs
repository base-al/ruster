mod class_macro;

/// OOP-like class declaration macro for the Ruster framework.
///
/// Three forms are supported:
///
/// **Model** -- reactive state container with Signal-wrapped fields:
/// ```ignore
/// class!(CounterState extends Model {
///     count: i32 = 0,
///     label: String = "Counter".into(),
/// });
/// ```
///
/// **View** -- stateless widget builder:
/// ```ignore
/// class!(CounterView extends View {
///     fn build(&self, state: &AppState) -> Box<dyn Widget> {
///         // ...
///     }
/// });
/// ```
///
/// **Controller** -- event handler with an ActionMap:
/// ```ignore
/// class!(CounterController extends Controller {
///     fn handle_event(&mut self, event: &RusterEvent, state: &mut AppState, nav: &mut Navigator) {
///         // ...
///     }
/// });
/// ```
#[proc_macro]
pub fn class(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    class_macro::expand(input)
}
