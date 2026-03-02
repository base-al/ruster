use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};

/// A Row/Column with flex wrapping enabled.
#[derive(Debug)]
pub struct Wrap {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
    gap_value: f64,
}

impl Wrap {
    pub fn new(children: Vec<Box<dyn Widget>>) -> Self {
        Wrap {
            id: next_widget_id(),
            children,
            style: WidgetStyle::default(),
            gap_value: 0.0,
        }
    }

    /// Set gap between items.
    pub fn gap(mut self, gap: f64) -> Self {
        self.gap_value = gap;
        self
    }
}

impl From<Wrap> for Box<dyn Widget> {
    fn from(w: Wrap) -> Self {
        Box::new(w)
    }
}

impl Widget for Wrap {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Wrap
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
}
