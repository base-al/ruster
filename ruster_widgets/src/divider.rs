use crate::style::WidgetStyle;
use crate::widget::{next_widget_id, Widget, WidgetKind};
use peniko::Color;

/// A thin line separator. Horizontal by default (100% width, 1px height).
#[derive(Debug)]
pub struct Divider {
    id: u64,
    style: WidgetStyle,
    horizontal: bool,
}

impl Divider {
    pub fn new() -> Self {
        Divider {
            id: next_widget_id(),
            style: WidgetStyle {
                height: Some(1.0),
                background: Some(Color::from_rgba8(200, 200, 200, 255)),
                ..WidgetStyle::default()
            },
            horizontal: true,
        }
    }

    /// Create a vertical divider (1px width, 100% height).
    pub fn vertical() -> Self {
        Divider {
            id: next_widget_id(),
            style: WidgetStyle {
                width: Some(1.0),
                background: Some(Color::from_rgba8(200, 200, 200, 255)),
                ..WidgetStyle::default()
            },
            horizontal: false,
        }
    }

    /// Set the divider color.
    pub fn color(mut self, color: Color) -> Self {
        self.style.background = Some(color);
        self
    }

    /// Set the thickness.
    pub fn thickness(mut self, thickness: f64) -> Self {
        if self.horizontal {
            self.style.height = Some(thickness);
        } else {
            self.style.width = Some(thickness);
        }
        self
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Divider> for Box<dyn Widget> {
    fn from(w: Divider) -> Self {
        Box::new(w)
    }
}

impl Widget for Divider {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Divider
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &[]
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn is_horizontal(&self) -> bool {
        self.horizontal
    }
}
