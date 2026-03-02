use std::fmt::Debug;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::style::WidgetStyle;

static NEXT_WIDGET_ID: AtomicU64 = AtomicU64::new(1);

/// Generate a unique widget id.
pub fn next_widget_id() -> u64 {
    NEXT_WIDGET_ID.fetch_add(1, Ordering::Relaxed)
}

/// Reset widget id counter (called at start of each build).
pub fn reset_widget_ids() {
    NEXT_WIDGET_ID.store(1, Ordering::Relaxed);
}

/// The kinds of widgets in the tree.
#[derive(Debug, Clone, PartialEq)]
pub enum WidgetKind {
    Column,
    Row,
    Text,
    Button,
    Container,
    Spacer,
    SizedBox,
    Center,
    Padding,
    Expanded,
    Divider,
    Align,
    Scaffold,
    Card,
    Icon,
    Stack,
    Positioned,
    Wrap,
    ListView,
    TextField,
}

/// Absolute positioning offsets for Positioned widget.
#[derive(Debug, Clone, Default)]
pub struct PositionOffsets {
    pub top: Option<f64>,
    pub right: Option<f64>,
    pub bottom: Option<f64>,
    pub left: Option<f64>,
}

/// Alignment options for Align/Center widgets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Alignment {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

/// Core trait for all widgets in the Ruster framework.
pub trait Widget: Debug {
    /// Unique id for this widget instance.
    fn id(&self) -> u64;

    /// The kind of this widget.
    fn kind(&self) -> WidgetKind;

    /// Children of this widget (for layout containers).
    fn children(&self) -> &[Box<dyn Widget>];

    /// Style properties.
    fn style(&self) -> &WidgetStyle;

    /// Action string for this widget (used by buttons).
    fn action(&self) -> Option<&str> {
        None
    }

    /// Text content (for Text and Button widgets).
    fn text_content(&self) -> Option<&str> {
        None
    }

    /// Font size (for Text widgets).
    fn font_size(&self) -> f64 {
        16.0
    }

    /// Whether text is bold.
    fn is_bold(&self) -> bool {
        false
    }

    /// Gap between children (for Column/Row).
    fn gap(&self) -> f64 {
        0.0
    }

    /// Whether this container centers its children.
    fn is_centered(&self) -> bool {
        false
    }

    /// Text color (for Text and Button widgets).
    fn text_color(&self) -> Option<peniko::Color> {
        None
    }

    /// Flex grow factor (for Expanded).
    fn flex_grow(&self) -> f64 {
        0.0
    }

    /// Position offsets (for Positioned inside Stack).
    fn position_offsets(&self) -> Option<&PositionOffsets> {
        None
    }

    /// Alignment (for Align/Center).
    fn alignment(&self) -> Option<Alignment> {
        None
    }

    /// Scroll offset in pixels (for ListView).
    fn scroll_offset(&self) -> f64 {
        0.0
    }

    /// Whether this widget clips children (for ListView).
    fn clips_children(&self) -> bool {
        false
    }

    /// Whether a Divider is horizontal (true) or vertical (false).
    fn is_horizontal(&self) -> bool {
        true
    }

    /// Icon unicode content (for Icon).
    fn icon_content(&self) -> Option<&str> {
        None
    }

    /// Elevation / shadow depth (for Card).
    fn elevation(&self) -> f64 {
        0.0
    }

    /// Current input value (for TextField).
    fn input_value(&self) -> Option<&str> {
        None
    }

    /// Placeholder text (for TextField).
    fn placeholder(&self) -> Option<&str> {
        None
    }

    /// Whether this widget has focus (for TextField).
    fn is_focused(&self) -> bool {
        false
    }
}
