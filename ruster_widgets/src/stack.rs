use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};

/// Overlapping children container (position: relative).
#[derive(Debug)]
pub struct Stack {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
}

impl Stack {
    pub fn new(children: Vec<Box<dyn Widget>>) -> Self {
        Stack {
            id: next_widget_id(),
            children,
            style: WidgetStyle::default(),
        }
    }

    /// Set width.
    pub fn width(mut self, w: f64) -> Self {
        self.style.width = Some(w);
        self
    }

    /// Set height.
    pub fn height(mut self, h: f64) -> Self {
        self.style.height = Some(h);
        self
    }
}

impl From<Stack> for Box<dyn Widget> {
    fn from(w: Stack) -> Self {
        Box::new(w)
    }
}

impl Widget for Stack {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Stack
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }
}
