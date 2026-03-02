use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};

/// A flexible spacer widget that expands to fill available space.
#[derive(Debug)]
pub struct Spacer {
    id: u64,
    style: WidgetStyle,
}

impl Spacer {
    pub fn new() -> Self {
        Spacer {
            id: next_widget_id(),
            style: WidgetStyle::default(),
        }
    }
}

impl Default for Spacer {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Spacer> for Box<dyn Widget> {
    fn from(w: Spacer) -> Self {
        Box::new(w)
    }
}

impl Widget for Spacer {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Spacer
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &[]
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }
}
