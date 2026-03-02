use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};
use peniko::Color;

/// A text display widget.
#[derive(Debug)]
pub struct Text {
    id: u64,
    content: String,
    style: WidgetStyle,
    font_size_value: f64,
    bold: bool,
    color: Color,
}

impl Text {
    pub fn new(content: impl Into<String>) -> Self {
        Text {
            id: next_widget_id(),
            content: content.into(),
            style: WidgetStyle::default(),
            font_size_value: 16.0,
            bold: false,
            color: Color::from_rgba8(0, 0, 0, 255),
        }
    }

    /// Set the font size.
    pub fn size(mut self, size: f64) -> Self {
        self.font_size_value = size;
        self
    }

    /// Make the text bold.
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// Set the text color.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

impl From<Text> for Box<dyn Widget> {
    fn from(w: Text) -> Self {
        Box::new(w)
    }
}

impl Widget for Text {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Text
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &[]
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn text_content(&self) -> Option<&str> {
        Some(&self.content)
    }

    fn font_size(&self) -> f64 {
        self.font_size_value
    }

    fn is_bold(&self) -> bool {
        self.bold
    }

    fn text_color(&self) -> Option<Color> {
        Some(self.color)
    }
}
