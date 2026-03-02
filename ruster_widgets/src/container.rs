use crate::style::{Padding, WidgetStyle};
use crate::widget::{next_widget_id, Widget, WidgetKind};
use peniko::Color;

/// A generic container widget that wraps a single child with styling.
#[derive(Debug)]
pub struct Container {
    id: u64,
    children: Vec<Box<dyn Widget>>,
    style: WidgetStyle,
}

impl Container {
    pub fn new(child: impl Into<Box<dyn Widget>>) -> Self {
        Container {
            id: next_widget_id(),
            children: vec![child.into()],
            style: WidgetStyle::default(),
        }
    }

    pub fn padding(mut self, padding: f64) -> Self {
        self.style.padding = Padding::all(padding);
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.style.background = Some(color);
        self
    }

    pub fn border_radius(mut self, radius: f64) -> Self {
        self.style.border_radius = radius;
        self
    }

    pub fn border(mut self, color: Color, width: f64) -> Self {
        self.style.border_color = Some(color);
        self.style.border_width = width;
        self
    }

    pub fn width(mut self, w: f64) -> Self {
        self.style.width = Some(w);
        self
    }

    pub fn height(mut self, h: f64) -> Self {
        self.style.height = Some(h);
        self
    }
}

impl From<Container> for Box<dyn Widget> {
    fn from(w: Container) -> Self {
        Box::new(w)
    }
}

impl Widget for Container {
    fn id(&self) -> u64 {
        self.id
    }

    fn kind(&self) -> WidgetKind {
        WidgetKind::Container
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }
}
