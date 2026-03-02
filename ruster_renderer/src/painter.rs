use peniko::Color;
use ruster_layout::LayoutRect;
use ruster_widgets::{Widget, WidgetKind};
use std::collections::HashMap;
use vello::kurbo::{Affine, Rect, RoundedRect, Stroke};
use vello::peniko::{BlendMode, Fill};
use vello::Scene;

use crate::text::TextRenderer;

/// Paints a widget tree into a vello Scene using computed layout rects.
pub struct WidgetPainter;

impl WidgetPainter {
    /// Paint the entire widget tree into the scene with DPI scaling.
    pub fn paint(
        scene: &mut Scene,
        widget: &dyn Widget,
        layouts: &HashMap<u64, LayoutRect>,
        text_renderer: &mut TextRenderer,
        scale_factor: f64,
    ) {
        let scale = Affine::scale(scale_factor);
        Self::paint_widget(scene, widget, layouts, text_renderer, scale);
    }

    fn paint_widget(
        scene: &mut Scene,
        widget: &dyn Widget,
        layouts: &HashMap<u64, LayoutRect>,
        text_renderer: &mut TextRenderer,
        scale: Affine,
    ) {
        let layout = match layouts.get(&widget.id()) {
            Some(l) => *l,
            None => return,
        };

        let ws = widget.style();

        // Paint shadow (for Card and widgets with shadow)
        if let Some(shadow_color) = ws.shadow_color {
            let (ox, oy) = ws.shadow_offset;
            let blur = ws.shadow_blur;
            let radius = ws.border_radius;
            // Approximate shadow by painting a slightly larger, offset rounded rect
            let shadow_rect = RoundedRect::new(
                layout.x + ox - blur * 0.5,
                layout.y + oy - blur * 0.5,
                layout.x + layout.width + ox + blur * 0.5,
                layout.y + layout.height + oy + blur * 0.5,
                radius + blur * 0.25,
            );
            scene.fill(Fill::NonZero, scale, shadow_color, None, &shadow_rect);
        }

        // Paint background
        if let Some(bg) = ws.background {
            let radius = ws.border_radius;
            let rect = RoundedRect::new(
                layout.x,
                layout.y,
                layout.x + layout.width,
                layout.y + layout.height,
                radius,
            );
            scene.fill(Fill::NonZero, scale, bg, None, &rect);
        }

        // Paint border
        if let Some(border_color) = ws.border_color {
            let bw = ws.border_width;
            if bw > 0.0 {
                let radius = ws.border_radius;
                let rect = RoundedRect::new(
                    layout.x,
                    layout.y,
                    layout.x + layout.width,
                    layout.y + layout.height,
                    radius,
                );
                let stroke = Stroke::new(bw);
                scene.stroke(&stroke, scale, border_color, None, &rect);
            }
        }

        match widget.kind() {
            WidgetKind::Text => {
                if let Some(text) = widget.text_content() {
                    let padding = &ws.padding;
                    let color = widget
                        .text_color()
                        .unwrap_or(Color::from_rgba8(0, 0, 0, 255));
                    text_renderer.render(
                        scene,
                        text,
                        layout.x + padding.left,
                        layout.y + padding.top,
                        widget.font_size(),
                        widget.is_bold(),
                        color,
                        Some(layout.width - padding.left - padding.right),
                        scale,
                    );
                }
            }
            WidgetKind::Button => {
                if let Some(text) = widget.text_content() {
                    let color = widget
                        .text_color()
                        .unwrap_or(Color::from_rgba8(255, 255, 255, 255));
                    let padding = &ws.padding;
                    text_renderer.render(
                        scene,
                        text,
                        layout.x + padding.left,
                        layout.y + padding.top,
                        widget.font_size(),
                        widget.is_bold(),
                        color,
                        Some(layout.width - padding.left - padding.right),
                        scale,
                    );
                }
            }
            WidgetKind::Icon => {
                if let Some(icon_str) = widget.icon_content() {
                    let color = widget
                        .text_color()
                        .unwrap_or(Color::from_rgba8(0, 0, 0, 255));
                    let padding = &ws.padding;
                    text_renderer.render(
                        scene,
                        icon_str,
                        layout.x + padding.left,
                        layout.y + padding.top,
                        widget.font_size(),
                        false,
                        color,
                        Some(layout.width - padding.left - padding.right),
                        scale,
                    );
                }
            }
            WidgetKind::TextField => {
                let padding = &ws.padding;
                let display_text = widget
                    .input_value()
                    .filter(|v| !v.is_empty());

                if let Some(text) = display_text {
                    let color = widget
                        .text_color()
                        .unwrap_or(Color::from_rgba8(0, 0, 0, 255));
                    text_renderer.render(
                        scene,
                        text,
                        layout.x + padding.left,
                        layout.y + padding.top,
                        widget.font_size(),
                        false,
                        color,
                        Some(layout.width - padding.left - padding.right),
                        scale,
                    );

                    // Draw cursor if focused
                    if widget.is_focused() {
                        let cursor_x = layout.x + padding.left + (text.len() as f64 * widget.font_size() * 0.6);
                        let cursor_y = layout.y + padding.top;
                        let cursor_h = widget.font_size() * 1.2;
                        let cursor_rect = Rect::new(cursor_x, cursor_y, cursor_x + 1.5, cursor_y + cursor_h);
                        scene.fill(
                            Fill::NonZero,
                            scale,
                            Color::from_rgba8(0, 0, 0, 255),
                            None,
                            &cursor_rect,
                        );
                    }
                } else if let Some(placeholder) = widget.placeholder() {
                    // Render placeholder in gray
                    let color = Color::from_rgba8(160, 160, 160, 255);
                    text_renderer.render(
                        scene,
                        placeholder,
                        layout.x + padding.left,
                        layout.y + padding.top,
                        widget.font_size(),
                        false,
                        color,
                        Some(layout.width - padding.left - padding.right),
                        scale,
                    );

                    // Draw cursor if focused (at start)
                    if widget.is_focused() {
                        let cursor_x = layout.x + padding.left;
                        let cursor_y = layout.y + padding.top;
                        let cursor_h = widget.font_size() * 1.2;
                        let cursor_rect = Rect::new(cursor_x, cursor_y, cursor_x + 1.5, cursor_y + cursor_h);
                        scene.fill(
                            Fill::NonZero,
                            scale,
                            Color::from_rgba8(0, 0, 0, 255),
                            None,
                            &cursor_rect,
                        );
                    }
                }
            }
            WidgetKind::ListView => {
                // Push clip layer for scrollable content
                let clip_rect = Rect::new(
                    layout.x,
                    layout.y,
                    layout.x + layout.width,
                    layout.y + layout.height,
                );
                scene.push_layer(BlendMode::default(), 1.0, scale, &clip_rect);

                // Paint children with scroll offset applied
                let scroll_offset = widget.scroll_offset();
                for child in widget.children() {
                    if let Some(child_layout) = layouts.get(&child.id()) {
                        let mut offset_layout = *child_layout;
                        offset_layout.y -= scroll_offset;
                        // Only paint if visible
                        if offset_layout.y + offset_layout.height > layout.y
                            && offset_layout.y < layout.y + layout.height
                        {
                            Self::paint_widget(scene, child.as_ref(), layouts, text_renderer, scale);
                        }
                    }
                }

                scene.pop_layer();
                return; // Already painted children
            }
            _ => {}
        }

        // Paint children (for non-ListView widgets)
        for child in widget.children() {
            Self::paint_widget(scene, child.as_ref(), layouts, text_renderer, scale);
        }
    }
}
