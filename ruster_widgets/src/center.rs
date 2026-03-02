use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Alignment, Widget, WidgetKind};

/// Centers a child widget within the available space.
#[derive(Debug)]
pub struct Center {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
}

impl Center {
    pub fn new(child: impl Into<Box<dyn Widget>>) -> Self {
        Center {
            id: next_widget_id(),
            children: vec![child.into()],
            style: WidgetStyle::default(),
        }
    }
}

impl From<Center> for Box<dyn Widget> {
    fn from(w: Center) -> Self {
        Box::new(w)
    }
}

impl Widget for Center {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Center
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn alignment(&self) -> Option<Alignment> {
        Some(Alignment::Center)
    }
}
