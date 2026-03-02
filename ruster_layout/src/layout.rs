use std::collections::HashMap;

use ruster_widgets::style::Padding;
use ruster_widgets::{Alignment, Widget, WidgetKind};
use taffy::prelude::*;
use taffy::{Overflow, Point};

/// Result of layout: position and size for each widget.
#[derive(Debug, Clone, Copy)]
pub struct LayoutRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Trait for measuring text dimensions (injected by renderer).
pub trait TextMeasurer {
    fn measure(&self, text: &str, font_size: f64, bold: bool, max_width: Option<f64>) -> (f64, f64);
}

/// A simple text measurer that estimates size (for testing without GPU).
pub struct SimpleTextMeasurer;

impl TextMeasurer for SimpleTextMeasurer {
    fn measure(&self, text: &str, font_size: f64, _bold: bool, _max_width: Option<f64>) -> (f64, f64) {
        let char_width = font_size * 0.6;
        let width = text.len() as f64 * char_width;
        let height = font_size * 1.2;
        (width, height)
    }
}

/// Computes flexbox layout for a widget tree using taffy.
pub struct LayoutEngine {
    taffy: TaffyTree,
    /// Maps widget id -> taffy NodeId
    node_map: HashMap<u64, NodeId>,
    /// Maps widget id -> computed LayoutRect
    layout_map: HashMap<u64, LayoutRect>,
}

impl LayoutEngine {
    pub fn new() -> Self {
        LayoutEngine {
            taffy: TaffyTree::new(),
            node_map: HashMap::new(),
            layout_map: HashMap::new(),
        }
    }

    /// Compute layout for the entire widget tree.
    pub fn compute(
        &mut self,
        root: &dyn Widget,
        viewport_width: f64,
        viewport_height: f64,
        measurer: &dyn TextMeasurer,
    ) {
        self.taffy = TaffyTree::new();
        self.node_map.clear();
        self.layout_map.clear();

        let root_node = self.build_taffy_node(root, measurer);

        let available = Size {
            width: AvailableSpace::Definite(viewport_width as f32),
            height: AvailableSpace::Definite(viewport_height as f32),
        };

        self.taffy.compute_layout(root_node, available).ok();
        self.extract_layout(root, root_node, 0.0, 0.0);
    }

    /// Get the computed layout rect for a widget by id.
    pub fn get_layout(&self, widget_id: u64) -> Option<LayoutRect> {
        self.layout_map.get(&widget_id).copied()
    }

    /// Get all layout rects.
    pub fn layouts(&self) -> &HashMap<u64, LayoutRect> {
        &self.layout_map
    }

    fn build_taffy_node(&mut self, widget: &dyn Widget, measurer: &dyn TextMeasurer) -> NodeId {
        let style = self.widget_to_taffy_style(widget, measurer);
        let children_widgets = widget.children();

        if children_widgets.is_empty() {
            let node = self.taffy.new_leaf(style).unwrap();
            self.node_map.insert(widget.id(), node);
            return node;
        }

        let child_nodes: Vec<NodeId> = children_widgets
            .iter()
            .map(|child| self.build_taffy_node(child.as_ref(), measurer))
            .collect();

        let node = self.taffy.new_with_children(style, &child_nodes).unwrap();
        self.node_map.insert(widget.id(), node);
        node
    }

    fn widget_to_taffy_style(&self, widget: &dyn Widget, measurer: &dyn TextMeasurer) -> Style {
        let ws = widget.style();
        let padding = &ws.padding;
        let margin = &ws.margin;

        let mut style = Style {
            padding: padding_to_length_percentage(padding),
            margin: padding_to_auto(margin),
            ..Style::default()
        };

        // Set size constraints
        if let Some(w) = ws.width {
            style.size.width = Dimension::length(w as f32);
        }
        if let Some(h) = ws.height {
            style.size.height = Dimension::length(h as f32);
        }
        if let Some(mw) = ws.min_width {
            style.min_size.width = Dimension::length(mw as f32);
        }
        if let Some(mh) = ws.min_height {
            style.min_size.height = Dimension::length(mh as f32);
        }
        if let Some(mw) = ws.max_width {
            style.max_size.width = Dimension::length(mw as f32);
        }
        if let Some(mh) = ws.max_height {
            style.max_size.height = Dimension::length(mh as f32);
        }

        match widget.kind() {
            WidgetKind::Column => {
                style.display = Display::Flex;
                style.flex_direction = FlexDirection::Column;
                style.gap = Size {
                    width: LengthPercentage::length(0.0),
                    height: LengthPercentage::length(widget.gap() as f32),
                };
                if widget.is_centered() {
                    style.justify_content = Some(JustifyContent::Center);
                    style.align_items = Some(AlignItems::Center);
                }
                // Column should fill available space by default
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
                if ws.height.is_none() {
                    style.size.height = Dimension::percent(1.0);
                }
            }
            WidgetKind::Row => {
                style.display = Display::Flex;
                style.flex_direction = FlexDirection::Row;
                style.gap = Size {
                    width: LengthPercentage::length(widget.gap() as f32),
                    height: LengthPercentage::length(0.0),
                };
                if widget.is_centered() {
                    style.justify_content = Some(JustifyContent::Center);
                    style.align_items = Some(AlignItems::Center);
                }
            }
            WidgetKind::Text | WidgetKind::Button => {
                // Leaf nodes: measure text to get intrinsic size
                if let Some(text) = widget.text_content() {
                    let (w, h) = measurer.measure(text, widget.font_size(), widget.is_bold(), None);
                    if ws.width.is_none() {
                        style.size.width = Dimension::length(
                            w as f32 + padding.left as f32 + padding.right as f32,
                        );
                    }
                    if ws.height.is_none() {
                        style.size.height = Dimension::length(
                            h as f32 + padding.top as f32 + padding.bottom as f32,
                        );
                    }
                }
                // Buttons: center text
                if matches!(widget.kind(), WidgetKind::Button) {
                    style.display = Display::Flex;
                    style.justify_content = Some(JustifyContent::Center);
                    style.align_items = Some(AlignItems::Center);
                }
            }
            WidgetKind::Spacer => {
                style.flex_grow = 1.0;
            }
            WidgetKind::Container | WidgetKind::Padding => {
                style.display = Display::Flex;
                // Container fills parent width by default
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
            }
            WidgetKind::SizedBox => {
                // Size already set above from style
            }
            WidgetKind::Center => {
                style.display = Display::Flex;
                style.justify_content = Some(JustifyContent::Center);
                style.align_items = Some(AlignItems::Center);
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
                if ws.height.is_none() {
                    style.size.height = Dimension::percent(1.0);
                }
            }
            WidgetKind::Expanded => {
                style.display = Display::Flex;
                style.flex_grow = widget.flex_grow().max(1.0) as f32;
                style.flex_basis = Dimension::length(0.0);
                // Fill cross axis
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
            }
            WidgetKind::Divider => {
                if widget.is_horizontal() {
                    // Horizontal: full width, fixed height
                    if ws.width.is_none() {
                        style.size.width = Dimension::percent(1.0);
                    }
                } else {
                    // Vertical: fixed width, full height
                    if ws.height.is_none() {
                        style.size.height = Dimension::percent(1.0);
                    }
                }
            }
            WidgetKind::Align => {
                style.display = Display::Flex;
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
                if ws.height.is_none() {
                    style.size.height = Dimension::percent(1.0);
                }
                if let Some(alignment) = widget.alignment() {
                    let (justify, align) = alignment_to_flex(alignment);
                    style.justify_content = Some(justify);
                    style.align_items = Some(align);
                }
            }
            WidgetKind::Scaffold => {
                style.display = Display::Flex;
                style.flex_direction = FlexDirection::Column;
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
                if ws.height.is_none() {
                    style.size.height = Dimension::percent(1.0);
                }
            }
            WidgetKind::Card => {
                style.display = Display::Flex;
            }
            WidgetKind::Icon => {
                // Measure icon character for intrinsic size
                if let Some(icon_str) = widget.icon_content() {
                    let font_size = widget.font_size();
                    let (w, h) = measurer.measure(icon_str, font_size, false, None);
                    if ws.width.is_none() {
                        style.size.width = Dimension::length(
                            w as f32 + padding.left as f32 + padding.right as f32,
                        );
                    }
                    if ws.height.is_none() {
                        style.size.height = Dimension::length(
                            h as f32 + padding.top as f32 + padding.bottom as f32,
                        );
                    }
                }
                style.display = Display::Flex;
                style.justify_content = Some(JustifyContent::Center);
                style.align_items = Some(AlignItems::Center);
            }
            WidgetKind::Stack => {
                style.display = Display::Flex;
                // Stack is position: relative, children can be absolute
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
                if ws.height.is_none() {
                    style.size.height = Dimension::percent(1.0);
                }
            }
            WidgetKind::Positioned => {
                style.position = Position::Absolute;
                if let Some(offsets) = widget.position_offsets() {
                    if let Some(t) = offsets.top {
                        style.inset.top = LengthPercentageAuto::length(t as f32);
                    }
                    if let Some(r) = offsets.right {
                        style.inset.right = LengthPercentageAuto::length(r as f32);
                    }
                    if let Some(b) = offsets.bottom {
                        style.inset.bottom = LengthPercentageAuto::length(b as f32);
                    }
                    if let Some(l) = offsets.left {
                        style.inset.left = LengthPercentageAuto::length(l as f32);
                    }
                }
            }
            WidgetKind::Wrap => {
                style.display = Display::Flex;
                style.flex_direction = FlexDirection::Row;
                style.flex_wrap = FlexWrap::Wrap;
                let g = widget.gap() as f32;
                style.gap = Size {
                    width: LengthPercentage::length(g),
                    height: LengthPercentage::length(g),
                };
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
            }
            WidgetKind::ListView => {
                style.display = Display::Flex;
                style.flex_direction = FlexDirection::Column;
                style.overflow = Point {
                    x: Overflow::Hidden,
                    y: Overflow::Scroll,
                };
                style.gap = Size {
                    width: LengthPercentage::length(0.0),
                    height: LengthPercentage::length(widget.gap() as f32),
                };
                if ws.width.is_none() {
                    style.size.width = Dimension::percent(1.0);
                }
                if ws.height.is_none() {
                    style.size.height = Dimension::percent(1.0);
                }
            }
            WidgetKind::TextField => {
                style.display = Display::Flex;
                style.align_items = Some(AlignItems::Center);
                // Measure text or placeholder for intrinsic size
                let text_to_measure = widget
                    .input_value()
                    .filter(|v| !v.is_empty())
                    .or(widget.placeholder())
                    .unwrap_or("placeholder");
                let (w, h) = measurer.measure(text_to_measure, widget.font_size(), false, None);
                if ws.width.is_none() {
                    style.size.width = Dimension::length(
                        (w as f32 + padding.left as f32 + padding.right as f32).max(200.0),
                    );
                }
                if ws.height.is_none() {
                    style.size.height = Dimension::length(
                        h as f32 + padding.top as f32 + padding.bottom as f32,
                    );
                }
            }
        }

        style
    }

    fn extract_layout(&mut self, widget: &dyn Widget, node: NodeId, parent_x: f64, parent_y: f64) {
        let layout = self.taffy.layout(node).unwrap();
        let x = parent_x + layout.location.x as f64;
        let y = parent_y + layout.location.y as f64;
        let rect = LayoutRect {
            x,
            y,
            width: layout.size.width as f64,
            height: layout.size.height as f64,
        };
        self.layout_map.insert(widget.id(), rect);

        // Recurse into children
        let children_widgets = widget.children();
        let child_nodes: Vec<NodeId> = self.taffy.children(node).unwrap_or_default();
        for (child_widget, child_node) in children_widgets.iter().zip(child_nodes.iter()) {
            self.extract_layout(child_widget.as_ref(), *child_node, x, y);
        }
    }
}

fn alignment_to_flex(alignment: Alignment) -> (JustifyContent, AlignItems) {
    match alignment {
        Alignment::TopLeft => (JustifyContent::FlexStart, AlignItems::FlexStart),
        Alignment::TopCenter => (JustifyContent::Center, AlignItems::FlexStart),
        Alignment::TopRight => (JustifyContent::FlexEnd, AlignItems::FlexStart),
        Alignment::CenterLeft => (JustifyContent::FlexStart, AlignItems::Center),
        Alignment::Center => (JustifyContent::Center, AlignItems::Center),
        Alignment::CenterRight => (JustifyContent::FlexEnd, AlignItems::Center),
        Alignment::BottomLeft => (JustifyContent::FlexStart, AlignItems::FlexEnd),
        Alignment::BottomCenter => (JustifyContent::Center, AlignItems::FlexEnd),
        Alignment::BottomRight => (JustifyContent::FlexEnd, AlignItems::FlexEnd),
    }
}

fn padding_to_length_percentage(padding: &Padding) -> taffy::prelude::Rect<LengthPercentage> {
    taffy::prelude::Rect {
        left: LengthPercentage::length(padding.left as f32),
        right: LengthPercentage::length(padding.right as f32),
        top: LengthPercentage::length(padding.top as f32),
        bottom: LengthPercentage::length(padding.bottom as f32),
    }
}

fn padding_to_auto(padding: &Padding) -> taffy::prelude::Rect<LengthPercentageAuto> {
    taffy::prelude::Rect {
        left: LengthPercentageAuto::length(padding.left as f32),
        right: LengthPercentageAuto::length(padding.right as f32),
        top: LengthPercentageAuto::length(padding.top as f32),
        bottom: LengthPercentageAuto::length(padding.bottom as f32),
    }
}

impl Default for LayoutEngine {
    fn default() -> Self {
        Self::new()
    }
}
