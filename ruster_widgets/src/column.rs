use crate::style::{Padding, WidgetStyle};
use crate::widget::{next_widget_id, Widget, WidgetKind};

/// A vertical layout container.
#[derive(Debug)]
pub struct Column {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
    gap_value: f64,
    centered: bool,
}

impl Column {
    pub fn new(children: Vec<Box<dyn Widget>>) -> Self {
        Column {
            id: next_widget_id(),
            children,
            style: WidgetStyle::default(),
            gap_value: 0.0,
            centered: false,
        }
    }

    /// Set the gap between children.
    pub fn gap(mut self, gap: f64) -> Self {
        self.gap_value = gap;
        self
    }

    /// Center children in both axes.
    pub fn center(mut self) -> Self {
        self.centered = true;
        self
    }

    /// Set padding on all sides.
    pub fn padding(mut self, padding: f64) -> Self {
        self.style.padding = Padding::all(padding);
        self
    }

    /// Set background color.
    pub fn background(mut self, color: peniko::Color) -> Self {
        self.style.background = Some(color);
        self
    }
}

impl From<Column> for Box<dyn Widget> {
    fn from(w: Column) -> Self {
        Box::new(w)
    }
}

impl Widget for Column {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Column
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn gap(&self) -> f64 {
        self.gap_value
    }

    fn is_centered(&self) -> bool {
        self.centered
    }
}
