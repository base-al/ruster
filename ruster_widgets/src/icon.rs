use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};
use peniko::Color;

/// Displays a Unicode symbol/emoji as an icon.
#[derive(Debug)]
pub struct Icon {
    id: u64,
    content: String,
    style: WidgetStyle,
    size: f64,
    color: Color,
}

impl Icon {
    pub fn new(icon: impl Into<String>) -> Self {
        Icon {
            id: next_widget_id(),
            content: icon.into(),
            style: WidgetStyle::default(),
            size: 24.0,
            color: Color::from_rgba8(0, 0, 0, 255),
        }
    }

    /// Set icon size.
    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    /// Set icon color.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

impl From<Icon> for Box<dyn Widget> {
    fn from(w: Icon) -> Self {
        Box::new(w)
    }
}

impl Widget for Icon {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Icon
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &[]
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn icon_content(&self) -> Option<&str> {
        Some(&self.content)
    }

    fn font_size(&self) -> f64 {
        self.size
    }

    fn text_color(&self) -> Option<Color> {
        Some(self.color)
    }
}
