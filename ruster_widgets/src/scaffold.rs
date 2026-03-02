use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};
use peniko::Color;

/// App structure widget with optional app_bar, body, and bottom_bar.
/// Internally a Column with Expanded body.
#[derive(Debug)]
pub struct Scaffold {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
}

impl Scaffold {
    pub fn new() -> Self {
        Scaffold {
            id: next_widget_id(),
            children: vec![],
            style: WidgetStyle {
                background: Some(Color::from_rgba8(245, 245, 245, 255)),
                ..WidgetStyle::default()
            },
        }
    }

    /// Set the app bar widget (top).
    pub fn app_bar(mut self, bar: impl Into<Box<dyn Widget>>) -> Self {
        // app_bar is always the first child
        self.children.insert(0, bar.into());
        self
    }

    /// Set the body widget (expands to fill remaining space).
    pub fn body(mut self, body: impl Into<Box<dyn Widget>>) -> Self {
        self.children.push(body.into());
        self
    }

    /// Set the bottom bar widget.
    pub fn bottom_bar(mut self, bar: impl Into<Box<dyn Widget>>) -> Self {
        self.children.push(bar.into());
        self
    }

    /// Set background color.
    pub fn background(mut self, color: Color) -> Self {
        self.style.background = Some(color);
        self
    }
}

impl Default for Scaffold {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Scaffold> for Box<dyn Widget> {
    fn from(w: Scaffold) -> Self {
        Box::new(w)
    }
}

impl Widget for Scaffold {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Scaffold
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }
}
