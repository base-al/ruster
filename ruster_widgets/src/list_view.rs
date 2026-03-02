use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};

/// A scrollable list of children.
#[derive(Debug)]
pub struct ListView {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
    scroll_offset_value: f64,
    gap_value: f64,
}

impl ListView {
    pub fn new(children: Vec<Box<dyn Widget>>) -> Self {
        ListView {
            id: next_widget_id(),
            children,
            style: WidgetStyle::default(),
            scroll_offset_value: 0.0,
            gap_value: 0.0,
        }
    }

    /// Set the scroll offset in pixels.
    pub fn scroll_offset(mut self, offset: f64) -> Self {
        self.scroll_offset_value = offset;
        self
    }

    /// Set gap between children.
    pub fn gap(mut self, gap: f64) -> Self {
        self.gap_value = gap;
        self
    }

    /// Set height.
    pub fn height(mut self, h: f64) -> Self {
        self.style.height = Some(h);
        self
    }

    /// Set width.
    pub fn width(mut self, w: f64) -> Self {
        self.style.width = Some(w);
        self
    }
}

impl From<ListView> for Box<dyn Widget> {
    fn from(w: ListView) -> Self {
        Box::new(w)
    }
}

impl Widget for ListView {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::ListView
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn scroll_offset(&self) -> f64 {
        self.scroll_offset_value
    }

    fn clips_children(&self) -> bool {
        true
    }

    fn gap(&self) -> f64 {
        self.gap_value
    }
}
