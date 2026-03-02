//! Ergonomic DSL: free functions + `widgets![]` macro for building widget trees.
//!
//! # Example
//! ```ignore
//! column(widgets![
//!     container(text("Hello").size(20.0)).padding(10.0),
//!     button("+", "increment"),
//! ]).center().gap(8.0)
//! ```

use crate::align::Align;
use crate::button::Button;
use crate::card::Card;
use crate::center::Center;
use crate::column::Column;
use crate::container::Container;
use crate::divider::Divider;
use crate::expanded::Expanded;
use crate::icon::Icon;
use crate::list_view::ListView;
use crate::padding_widget::PaddingWidget;
use crate::positioned::Positioned;
use crate::row::Row;
use crate::scaffold::Scaffold;
use crate::sized_box::SizedBox;
use crate::spacer::Spacer;
use crate::stack::Stack;
use crate::text::Text;
use crate::text_field::TextField;
use crate::widget::{Alignment, Widget};
use crate::wrap::Wrap;

/// Macro that converts a list of widget expressions into `Vec<Box<dyn Widget>>`.
/// Each item is automatically `.into()`-ed, so you don't need `Box::new()`.
#[macro_export]
macro_rules! widgets {
    ($($widget:expr),* $(,)?) => {
        vec![$( Into::<Box<dyn $crate::Widget>>::into($widget) ),*]
    };
}

// --- Free functions ---

/// Create a Text widget.
pub fn text(content: impl Into<String>) -> Text {
    Text::new(content)
}

/// Create a Button widget.
pub fn button(label: impl Into<String>, action: impl Into<String>) -> Button {
    Button::new(label, action)
}

/// Create a Column (vertical layout).
pub fn column(children: Vec<Box<dyn Widget>>) -> Column {
    Column::new(children)
}

/// Create a Row (horizontal layout).
pub fn row(children: Vec<Box<dyn Widget>>) -> Row {
    Row::new(children)
}

/// Create a Container wrapping a single child.
pub fn container(child: impl Into<Box<dyn Widget>>) -> Container {
    Container::new(child)
}

/// Create a Spacer (flexible space filler).
pub fn spacer() -> Spacer {
    Spacer::new()
}

/// Create a SizedBox with fixed dimensions.
pub fn sized_box(width: f64, height: f64) -> SizedBox {
    SizedBox::new(width, height)
}

/// Create a Center widget.
pub fn center(child: impl Into<Box<dyn Widget>>) -> Center {
    Center::new(child)
}

/// Create a PaddingWidget wrapping a child.
pub fn padding(value: f64, child: impl Into<Box<dyn Widget>>) -> PaddingWidget {
    PaddingWidget::new(value, child)
}

/// Create an Expanded widget (fills remaining space in Column/Row).
pub fn expanded(child: impl Into<Box<dyn Widget>>) -> Expanded {
    Expanded::new(child)
}

/// Create a horizontal Divider.
pub fn divider() -> Divider {
    Divider::new()
}

/// Create an Align widget with specified alignment.
pub fn align(alignment: Alignment, child: impl Into<Box<dyn Widget>>) -> Align {
    Align::new(alignment, child)
}

/// Create a Scaffold (app structure).
pub fn scaffold() -> Scaffold {
    Scaffold::new()
}

/// Create a Card (container with shadow + rounded corners).
pub fn card(child: impl Into<Box<dyn Widget>>) -> Card {
    Card::new(child)
}

/// Create an Icon widget with a Unicode symbol.
pub fn icon(symbol: impl Into<String>) -> Icon {
    Icon::new(symbol)
}

/// Create a Stack (overlapping children).
pub fn stack(children: Vec<Box<dyn Widget>>) -> Stack {
    Stack::new(children)
}

/// Create a Positioned widget (absolute positioning inside Stack).
pub fn positioned(child: impl Into<Box<dyn Widget>>) -> Positioned {
    Positioned::new(child)
}

/// Create a Wrap (Row with flex wrapping).
pub fn wrap(children: Vec<Box<dyn Widget>>) -> Wrap {
    Wrap::new(children)
}

/// Create a ListView (scrollable list).
pub fn list_view(children: Vec<Box<dyn Widget>>) -> ListView {
    ListView::new(children)
}

/// Create a TextField (text input).
pub fn text_field(value: impl Into<String>) -> TextField {
    TextField::new(value)
}
