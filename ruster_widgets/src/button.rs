use crate::style::{Padding, WidgetStyle};
use crate::widget::{next_widget_id, Widget, WidgetKind};
use peniko::Color;

/// A clickable button widget with a label and action string.
#[derive(Debug)]
pub struct Button {
    id: u64,
    label: String,
    action_name: String,
    style: WidgetStyle,
    font_size_value: f64,
    text_color_value: Color,
}

impl Button {
    pub fn new(label: impl Into<String>, action: impl Into<String>) -> Self {
        Button {
            id: next_widget_id(),
            label: label.into(),
            action_name: action.into(),
            style: WidgetStyle {
                padding: Padding::symmetric(24.0, 14.0),
                background: Some(Color::from_rgba8(98, 0, 238, 255)), // Material purple
                border_radius: 24.0,
                min_width: Some(56.0),
                min_height: Some(48.0),
                ..WidgetStyle::default()
            },
            font_size_value: 18.0,
            text_color_value: Color::from_rgba8(255, 255, 255, 255),
        }
    }

    /// Set background color.
    pub fn background(mut self, color: Color) -> Self {
        self.style.background = Some(color);
        self
    }

    /// Set padding.
    pub fn padding(mut self, padding: f64) -> Self {
        self.style.padding = Padding::all(padding);
        self
    }

    /// Set font size.
    pub fn size(mut self, size: f64) -> Self {
        self.font_size_value = size;
        self
    }

    /// Set text color.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color_value = color;
        self
    }

    /// Set border radius.
    pub fn radius(mut self, radius: f64) -> Self {
        self.style.border_radius = radius;
        self
    }
}

impl From<Button> for Box<dyn Widget> {
    fn from(w: Button) -> Self {
        Box::new(w)
    }
}

impl Widget for Button {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Button
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &[]
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn action(&self) -> Option<&str> {
        Some(&self.action_name)
    }

    fn text_content(&self) -> Option<&str> {
        Some(&self.label)
    }

    fn font_size(&self) -> f64 {
        self.font_size_value
    }

    fn text_color(&self) -> Option<Color> {
        Some(self.text_color_value)
    }
}
