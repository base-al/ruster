use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};

/// A widget with a fixed size that optionally wraps a child.
#[derive(Debug)]
pub struct SizedBox {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
}

impl SizedBox {
    pub fn new(width: f64, height: f64) -> Self {
        SizedBox {
            id: next_widget_id(),
            children: vec![],
            style: WidgetStyle {
                width: Some(width),
                height: Some(height),
                ..WidgetStyle::default()
            },
        }
    }

    /// Wrap a child widget.
    pub fn child(mut self, child: impl Into<Box<dyn Widget>>) -> Self {
        self.children.push(child.into());
        self
    }
}

impl From<SizedBox> for Box<dyn Widget> {
    fn from(w: SizedBox) -> Self {
        Box::new(w)
    }
}

impl Widget for SizedBox {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::SizedBox
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }
}
