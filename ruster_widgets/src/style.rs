use peniko::Color;

/// Style properties for widgets.
#[derive(Debug, Clone)]
pub struct WidgetStyle {
    pub padding: Padding,
    pub margin: Padding,
    pub background: Option<Color>,
    pub border_radius: f64,
    pub border_color: Option<Color>,
    pub border_width: f64,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub min_width: Option<f64>,
    pub min_height: Option<f64>,
    pub max_width: Option<f64>,
    pub max_height: Option<f64>,
    pub shadow_color: Option<Color>,
    pub shadow_offset: (f64, f64),
    pub shadow_blur: f64,
}

impl Default for WidgetStyle {
    fn default() -> Self {
        WidgetStyle {
            padding: Padding::default(),
            margin: Padding::default(),
            background: None,
            border_radius: 0.0,
            border_color: None,
            border_width: 0.0,
            width: None,
            height: None,
            min_width: None,
            min_height: None,
            max_width: None,
            max_height: None,
            shadow_color: None,
            shadow_offset: (0.0, 0.0),
            shadow_blur: 0.0,
        }
    }
}

/// Padding/margin values for all four sides.
#[derive(Debug, Clone, Copy)]
pub struct Padding {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Padding {
    pub fn all(value: f64) -> Self {
        Padding {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    pub fn symmetric(horizontal: f64, vertical: f64) -> Self {
        Padding {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }
}

impl Default for Padding {
    fn default() -> Self {
        Padding::all(0.0)
    }
}

/// Text styling properties.
#[derive(Debug, Clone)]
pub struct TextStyle {
    pub font_size: f64,
    pub color: Color,
    pub bold: bool,
    pub italic: bool,
    pub font_family: Option<String>,
}

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle {
            font_size: 16.0,
            color: Color::from_rgba8(0, 0, 0, 255),
            bold: false,
            italic: false,
            font_family: None,
        }
    }
}
