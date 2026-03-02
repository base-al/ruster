use crate::style::{Padding, WidgetStyle};
use crate::widget::{next_widget_id, Widget, WidgetKind};
use peniko::Color;

/// A text input field.
#[derive(Debug)]
pub struct TextField {
    id: u64,
    style: WidgetStyle,
    value: String,
    placeholder_text: String,
    action_name: Option<String>,
    focused: bool,
    font_size_value: f64,
    text_color_value: Color,
}

impl TextField {
    pub fn new(value: impl Into<String>) -> Self {
        TextField {
            id: next_widget_id(),
            style: WidgetStyle {
                padding: Padding::symmetric(12.0, 10.0),
                border_color: Some(Color::from_rgba8(180, 180, 180, 255)),
                border_width: 1.0,
                border_radius: 4.0,
                min_width: Some(200.0),
                min_height: Some(40.0),
                background: Some(Color::from_rgba8(255, 255, 255, 255)),
                ..WidgetStyle::default()
            },
            value: value.into(),
            placeholder_text: String::new(),
            action_name: None,
            focused: false,
            font_size_value: 16.0,
            text_color_value: Color::from_rgba8(0, 0, 0, 255),
        }
    }

    /// Set placeholder text.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder_text = text.into();
        self
    }

    /// Set the action name emitted on text change.
    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action_name = Some(action.into());
        self
    }

    /// Set focused state.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        if focused {
            self.style.border_color = Some(Color::from_rgba8(98, 0, 238, 255));
            self.style.border_width = 2.0;
        }
        self
    }

    /// Set font size.
    pub fn size(mut self, size: f64) -> Self {
        self.font_size_value = size;
        self
    }

    /// Set width.
    pub fn width(mut self, w: f64) -> Self {
        self.style.width = Some(w);
        self
    }
}

impl From<TextField> for Box<dyn Widget> {
    fn from(w: TextField) -> Self {
        Box::new(w)
    }
}

impl Widget for TextField {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::TextField
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &[]
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn action(&self) -> Option<&str> {
        self.action_name.as_deref()
    }

    fn input_value(&self) -> Option<&str> {
        Some(&self.value)
    }

    fn placeholder(&self) -> Option<&str> {
        if self.placeholder_text.is_empty() {
            None
        } else {
            Some(&self.placeholder_text)
        }
    }

    fn is_focused(&self) -> bool {
        self.focused
    }

    fn font_size(&self) -> f64 {
        self.font_size_value
    }

    fn text_color(&self) -> Option<Color> {
        Some(self.text_color_value)
    }
}
