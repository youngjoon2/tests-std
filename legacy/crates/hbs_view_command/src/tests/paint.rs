//! Record text reaching the glyph paint boundary, without a native window or raster image.
//! Delegate shaping to GPUI's NoopTextSystem; only replace glyph IDs with line IDs.
use gpui::*;
use std::{borrow::Cow, sync::Mutex};

#[derive(Default)]
struct Lines {
    shaped: Vec<SharedString>,
    painted: Vec<SharedString>,
}

#[derive(Default)]
pub(super) struct TextPaint(Mutex<Lines>);

impl TextPaint {
    pub fn painted(&self) -> Vec<SharedString> {
        self.0.lock().unwrap().painted.clone()
    }
}

impl PlatformTextSystem for TextPaint {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        NoopTextSystem.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        NoopTextSystem.all_font_names()
    }
    fn font_id(&self, font: &Font) -> Result<FontId> {
        NoopTextSystem.font_id(font)
    }
    fn font_metrics(&self, id: FontId) -> FontMetrics {
        NoopTextSystem.font_metrics(id)
    }
    fn typographic_bounds(&self, id: FontId, glyph: GlyphId) -> Result<Bounds<f32>> {
        NoopTextSystem.typographic_bounds(id, glyph)
    }
    fn advance(&self, id: FontId, glyph: GlyphId) -> Result<Size<f32>> {
        NoopTextSystem.advance(id, glyph)
    }
    fn glyph_for_char(&self, id: FontId, ch: char) -> Option<GlyphId> {
        NoopTextSystem.glyph_for_char(id, ch)
    }
    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        let mut lines = self.0.lock().unwrap();
        let text = lines.shaped[params.glyph_id.0 as usize].clone();
        lines.painted.push(text);
        NoopTextSystem.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        NoopTextSystem.rasterize_glyph(params, bounds)
    }
    fn layout_line(&self, text: &str, size: Pixels, runs: &[FontRun]) -> LineLayout {
        let mut layout = NoopTextSystem.layout_line(text, size, runs);
        let mut lines = self.0.lock().unwrap();
        let id = GlyphId(u32::try_from(lines.shaped.len()).unwrap());
        lines.shaped.push(text.to_owned().into());
        for run in &mut layout.runs {
            for glyph in &mut run.glyphs {
                glyph.id = id;
            }
        }
        layout
    }
    fn recommended_rendering_mode(&self, id: FontId, size: Pixels) -> TextRenderingMode {
        NoopTextSystem.recommended_rendering_mode(id, size)
    }
}
