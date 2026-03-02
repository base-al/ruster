use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, PositionOffsets, Widget, WidgetKind};

/// Absolute positioning inside a Stack.
#[derive(Debug)]
pub struct Positioned {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
    offsets: PositionOffsets,
}

impl Positioned {
    pub fn new(child: impl Into<Box<dyn Widget>>) -> Self {
        Positioned {
            id: next_widget_id(),
            children: vec![child.into()],
            style: WidgetStyle::default(),
            offsets: PositionOffsets::default(),
        }
    }

    pub fn top(mut self, v: f64) -> Self {
        self.offsets.top = Some(v);
        self
    }

    pub fn right(mut self, v: f64) -> Self {
        self.offsets.right = Some(v);
        self
    }

    pub fn bottom(mut self, v: f64) -> Self {
        self.offsets.bottom = Some(v);
        self
    }

    pub fn left(mut self, v: f64) -> Self {
        self.offsets.left = Some(v);
        self
    }

    /// Set all four insets at once.
    pub fn all(mut self, top: f64, right: f64, bottom: f64, left: f64) -> Self {
        self.offsets = PositionOffsets {
            top: Some(top),
            right: Some(right),
            bottom: Some(bottom),
            left: Some(left),
        };
        self
    }
}

impl From<Positioned> for Box<dyn Widget> {
    fn from(w: Positioned) -> Self {
        Box::new(w)
    }
}

impl Widget for Positioned {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Positioned
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn position_offsets(&self) -> Option<&PositionOffsets> {
        Some(&self.offsets)
    }
}
