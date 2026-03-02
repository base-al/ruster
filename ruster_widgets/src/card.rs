use crate::style::{Padding, WidgetStyle};
use crate::widget::{next_widget_id, Widget, WidgetKind};
use peniko::Color;

/// A container with shadow and rounded corners (Material Card).
#[derive(Debug)]
pub struct Card {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
    elevation_value: f64,
}

impl Card {
    pub fn new(child: impl Into<Box<dyn Widget>>) -> Self {
        Card {
            id: next_widget_id(),
            children: vec![child.into()],
            style: WidgetStyle {
                background: Some(Color::from_rgba8(255, 255, 255, 255)),
                border_radius: 12.0,
                shadow_color: Some(Color::from_rgba8(0, 0, 0, 40)),
                shadow_offset: (0.0, 2.0),
                shadow_blur: 8.0,
                ..WidgetStyle::default()
            },
            elevation_value: 2.0,
        }
    }

    /// Set elevation (shadow depth).
    pub fn elevation(mut self, elevation: f64) -> Self {
        self.elevation_value = elevation;
        self.style.shadow_offset = (0.0, elevation);
        self.style.shadow_blur = elevation * 4.0;
        self
    }

    /// Set padding.
    pub fn padding(mut self, padding: f64) -> Self {
        self.style.padding = Padding::all(padding);
        self
    }

    /// Set background color.
    pub fn background(mut self, color: Color) -> Self {
        self.style.background = Some(color);
        self
    }

    /// Set border radius.
    pub fn border_radius(mut self, radius: f64) -> Self {
        self.style.border_radius = radius;
        self
    }

    /// Set width.
    pub fn width(mut self, w: f64) -> Self {
        self.style.width = Some(w);
        self
    }
}

impl From<Card> for Box<dyn Widget> {
    fn from(w: Card) -> Self {
        Box::new(w)
    }
}

impl Widget for Card {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Card
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn elevation(&self) -> f64 {
        self.elevation_value
    }
}
