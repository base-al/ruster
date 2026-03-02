use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Alignment, Widget, WidgetKind};

/// Positions a child with a given alignment within the available space.
#[derive(Debug)]
pub struct Align {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
    alignment_value: Alignment,
}

impl Align {
    pub fn new(alignment: Alignment, child: impl Into<Box<dyn Widget>>) -> Self {
        Align {
            id: next_widget_id(),
            children: vec![child.into()],
            style: WidgetStyle::default(),
            alignment_value: alignment,
        }
    }
}

impl From<Align> for Box<dyn Widget> {
    fn from(w: Align) -> Self {
        Box::new(w)
    }
}

impl Widget for Align {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Align
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn alignment(&self) -> Option<Alignment> {
        Some(self.alignment_value)
    }
}
