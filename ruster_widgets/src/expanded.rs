use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};

/// Fills remaining space in a Column or Row (flex_grow: 1.0, flex_basis: 0%).
#[derive(Debug)]
pub struct Expanded {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
    flex: f64,
}

impl Expanded {
    pub fn new(child: impl Into<Box<dyn Widget>>) -> Self {
        Expanded {
            id: next_widget_id(),
            children: vec![child.into()],
            style: WidgetStyle::default(),
            flex: 1.0,
        }
    }

    /// Set a custom flex factor (default 1.0).
    pub fn flex(mut self, flex: f64) -> Self {
        self.flex = flex;
        self
    }
}

impl From<Expanded> for Box<dyn Widget> {
    fn from(w: Expanded) -> Self {
        Box::new(w)
    }
}

impl Widget for Expanded {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Expanded
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn flex_grow(&self) -> f64 {
        self.flex
    }
}
