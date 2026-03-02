use std::sync::Arc;

use peniko::Color;
use ruster_layout::TextMeasurer;
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};
use vello::kurbo::Affine;
use vello::peniko::{Blob, Fill};
use vello::{Glyph, Scene};

/// Font data wrapper for vello rendering.
pub type FontData = vello::peniko::FontData;

/// Text renderer using skrifa for glyph metrics and vello for painting.
pub struct TextRenderer {
    font: Option<FontData>,
    font_bold: Option<FontData>,
}

impl TextRenderer {
    pub fn new() -> Self {
        let font = load_font();
        let font_bold = load_bold_font().or_else(|| font.clone());
        TextRenderer { font, font_bold }
    }

    fn get_font(&self, bold: bool) -> Option<&FontData> {
        if bold {
            self.font_bold.as_ref().or(self.font.as_ref())
        } else {
            self.font.as_ref()
        }
    }

    /// Render text into a vello scene at the given position with DPI scaling.
    pub fn render(
        &mut self,
        scene: &mut Scene,
        text: &str,
        x: f64,
        y: f64,
        font_size: f64,
        bold: bool,
        color: Color,
        _max_width: Option<f64>,
        scale: Affine,
    ) {
        let Some(font) = self.get_font(bold) else {
            return;
        };
        let glyphs = layout_glyphs(font, text, font_size);
        if glyphs.is_empty() {
            return;
        }
        // Offset y by font ascent so baseline sits below the top of the layout rect
        let ascent = font_ascent(font, font_size);
        let text_xf = scale * Affine::translate((x, y + ascent));
        scene
            .draw_glyphs(font)
            .font_size(font_size as f32)
            .transform(text_xf)
            .brush(&color)
            .draw(Fill::NonZero, glyphs.into_iter());
    }
}

/// Lay out glyphs for a text string using skrifa glyph metrics.
fn layout_glyphs(font: &FontData, text: &str, font_size: f64) -> Vec<Glyph> {
    let Ok(font_ref) = FontRef::from_index(font.data.as_ref(), font.index) else {
        return vec![];
    };
    let charmap = font_ref.charmap();
    let loc = LocationRef::default();
    let gm = font_ref.glyph_metrics(Size::new(font_size as f32), loc);
    let mut glyphs = Vec::new();
    let mut x = 0.0f32;
    for ch in text.chars() {
        if let Some(gid) = charmap.map(ch) {
            glyphs.push(Glyph {
                id: gid.to_u32(),
                x,
                y: 0.0,
            });
            x += gm.advance_width(gid).unwrap_or(font_size as f32 * 0.5);
        } else {
            x += font_size as f32 * 0.3;
        }
    }
    glyphs
}

/// Get the font ascent (distance from baseline to top) for a given font size.
fn font_ascent(font: &FontData, font_size: f64) -> f64 {
    let Ok(font_ref) = FontRef::from_index(font.data.as_ref(), font.index) else {
        return font_size * 0.8;
    };
    let loc = LocationRef::default();
    let metrics = font_ref.metrics(Size::new(font_size as f32), loc);
    metrics.ascent as f64
}

/// Measure text width and height using skrifa glyph metrics.
fn measure_text(font: &FontData, text: &str, font_size: f64) -> (f64, f64) {
    let Ok(font_ref) = FontRef::from_index(font.data.as_ref(), font.index) else {
        return fallback_measure(text, font_size);
    };
    let charmap = font_ref.charmap();
    let loc = LocationRef::default();
    let gm = font_ref.glyph_metrics(Size::new(font_size as f32), loc);
    let mut width = 0.0f32;
    for ch in text.chars() {
        if let Some(gid) = charmap.map(ch) {
            width += gm.advance_width(gid).unwrap_or(font_size as f32 * 0.5);
        } else {
            width += font_size as f32 * 0.3;
        }
    }
    let metrics = font_ref.metrics(Size::new(font_size as f32), loc);
    let height = (metrics.ascent + metrics.descent.abs()) as f64;
    (width as f64, height)
}

fn fallback_measure(text: &str, font_size: f64) -> (f64, f64) {
    let char_width = font_size * 0.6;
    let width = text.len() as f64 * char_width;
    let height = font_size * 1.2;
    (width, height)
}

fn load_font() -> Option<FontData> {
    let paths = [
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/SFNSDisplay.ttf",
        "/System/Library/Fonts/Helvetica.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    ];
    for path in paths {
        if let Ok(data) = std::fs::read(path) {
            return Some(FontData::new(Blob::new(Arc::new(data)), 0));
        }
    }
    None
}

fn load_bold_font() -> Option<FontData> {
    let paths = [
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/SFNSDisplay-Bold.otf",
        "/System/Library/Fonts/HelveticaNeue.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "C:\\Windows\\Fonts\\arialbd.ttf",
    ];
    for path in paths {
        if let Ok(data) = std::fs::read(path) {
            return Some(FontData::new(Blob::new(Arc::new(data)), 0));
        }
    }
    None
}

impl TextMeasurer for TextRenderer {
    fn measure(
        &self,
        text: &str,
        font_size: f64,
        bold: bool,
        _max_width: Option<f64>,
    ) -> (f64, f64) {
        if let Some(font) = self.get_font(bold) {
            measure_text(font, text, font_size)
        } else {
            fallback_measure(text, font_size)
        }
    }
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}
