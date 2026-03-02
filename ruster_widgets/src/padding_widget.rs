use crate::style::{Padding, WidgetStyle};
use crate::widget::{next_widget_id, Widget, WidgetKind};

/// Wraps a child with padding. Simpler alternative to Container when you only need padding.
#[derive(Debug)]
pub struct PaddingWidget {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
}

impl PaddingWidget {
    pub fn new(padding: f64, child: impl Into<Box<dyn Widget>>) -> Self {
        PaddingWidget {
            id: next_widget_id(),
            children: vec![child.into()],
            style: WidgetStyle {
                padding: Padding::all(padding),
                ..WidgetStyle::default()
            },
        }
    }

    pub fn symmetric(horizontal: f64, vertical: f64, child: impl Into<Box<dyn Widget>>) -> Self {
        PaddingWidget {
            id: next_widget_id(),
            children: vec![child.into()],
            style: WidgetStyle {
                padding: Padding::symmetric(horizontal, vertical),
                ..WidgetStyle::default()
            },
        }
    }
}

impl From<PaddingWidget> for Box<dyn Widget> {
    fn from(w: PaddingWidget) -> Self {
        Box::new(w)
    }
}

impl Widget for PaddingWidget {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Padding
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }
}
