//! Rem dimensions are local design choices from T009 and T054, not measured
//! dimensions from another application's implementation.

use gpui::{Pixels, px};

/// Families embedded by the application before its first window.
pub const FONT_FAMILY: &str = "IBM Plex Sans KR";
pub const CODE_FONT_FAMILY: &str = "D2Coding";

/// The line box of a kit label (`TruncatedLabel`) in ems of its font size: the confirmed mock's
/// line height (`.mock`, `line-height:1.4`; ADR 0053), the one `code_box` uses too. It holds the
/// ink of the two faces the kit bundles, from the top of É and of Hangul to the tails of g, j, p
/// and y, and the label clips to it; the one-em box it replaces cut those tails and tops
/// (package FU3-KIT K3, UIX owner check R3).
pub const LABEL_LINE_HEIGHT: f32 = 1.4;
/// The tighter line box of two labels the mock stacks in one row, a Timeline role's name and the
/// device word under it (`.tl-lane .rn`, `line-height:1.25`; `TruncatedLabel::stacked`). It
/// still holds the ink of both faces.
pub const STACKED_LABEL_LINE_HEIGHT: f32 = 1.25;

/// Integer font size accepted by the kit (T054 manager decision 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontSize(u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontSizeError {
    pub requested: i32,
}

impl std::fmt::Display for FontSizeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "font size {} is outside the integer range 12..=24 px",
            self.requested
        )
    }
}

impl std::error::Error for FontSizeError {}

impl FontSize {
    pub const MIN: Self = Self(12);
    pub const MAX: Self = Self(24);
    pub const UI_DEFAULT: Self = Self(14);
    pub const CONTENT_DEFAULT: Self = Self(15);

    pub fn new(value: i32) -> Result<Self, FontSizeError> {
        if (i32::from(Self::MIN.value())..=i32::from(Self::MAX.value())).contains(&value) {
            Ok(Self(value as u8))
        } else {
            Err(FontSizeError { requested: value })
        }
    }

    pub const fn value(self) -> u8 {
        self.0
    }

    pub fn pixels(self) -> f32 {
        f32::from(self.0)
    }

    pub fn px(self) -> Pixels {
        px(self.pixels())
    }
}

/// Immutable dimensions derived only from the two validated font sizes.
///
/// There is no corner radius among them: every box the kit draws has square corners (ADR 0046,
/// `hbs_ui.md` 「꾸러미 UI-CORNER: 각진 모서리」), and a view or the assembly that draws a box
/// of its own does not round it either. The one exception is the switch of a toggle, whose
/// track and knob have slightly rounded corners (ADR 0050): their two radii are private to
/// `toggle.rs`, so no other part can take them. The other round shape the kit paints is the
/// dirty mark of a tab strip, a dot whose shape is its meaning (`tabs.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiMetrics {
    ui: FontSize,
    content: FontSize,
}

impl Default for UiMetrics {
    fn default() -> Self {
        Self::new(FontSize::UI_DEFAULT, FontSize::CONTENT_DEFAULT)
    }
}

impl UiMetrics {
    pub const fn new(ui: FontSize, content: FontSize) -> Self {
        Self { ui, content }
    }

    pub const fn ui_font(self) -> FontSize {
        self.ui
    }

    pub const fn content_font(self) -> FontSize {
        self.content
    }

    /// Body text in the studio. The configured UI font size is the reference rem.
    pub fn ui_font_size(self) -> f32 {
        self.rem_pixels(0.875)
    }

    pub fn content_font_size(self) -> f32 {
        self.content.pixels()
    }

    pub fn rem_pixels(self, units: f32) -> f32 {
        units * self.ui.pixels()
    }

    /// Convert a layout dimension at the default 14-DIP UI to this window's size.
    pub fn scaled_px(self, at_default: f32) -> Pixels {
        px(at_default * (self.ui.pixels() / FontSize::UI_DEFAULT.pixels()))
    }

    pub fn title_size(self) -> f32 {
        self.rem_pixels(1.0)
    }
    pub fn body_size(self) -> f32 {
        self.ui_font_size()
    }
    pub fn secondary_size(self) -> f32 {
        self.rem_pixels(0.78)
    }

    pub fn button_height(self) -> f32 {
        self.rem_pixels(1.7)
    }
    pub fn segment_height(self) -> f32 {
        self.rem_pixels(1.55)
    }
    pub fn tab_height(self) -> f32 {
        self.rem_pixels(2.0)
    }
    pub fn tree_row_height(self) -> f32 {
        self.rem_pixels(1.6)
    }
    /// The rows of a Timeline lane that stack a name and the word under it, the confirmed
    /// mock's `.tl-lane` (`min-height:calc(var(--ui)*2.4)`, 33.6 DIP at UI 14; package FU3-KIT
    /// K3): two stacked labels need it.
    pub fn lane_row_height(self) -> f32 {
        self.rem_pixels(2.4)
    }
    /// The rows of a slot in the steps view, the confirmed mock's `.srow2`
    /// (`min-height:calc(var(--ui)*1.9)`, 26.6 DIP at UI 14; package FU3-KIT K4).
    pub fn slot_row_height(self) -> f32 {
        self.rem_pixels(1.9)
    }
    /// Command palette and finder row height, scaled from the approved 14 DIP UI.
    pub fn picker_row_height(self) -> f32 {
        self.rem_pixels(25. / 14.)
    }
    pub fn row_height(self) -> f32 {
        self.rem_pixels(2.0)
    }
    pub fn icon_size(self) -> f32 {
        self.rem_pixels(1.0)
    }
    /// The glyph of a tree row's chevron and icon, as the confirmed mock's `.row .ico`
    /// (0.85 rem, about 12 DIP at UI 14). It is drawn centred in the row's
    /// [`icon_size`](Self::icon_size) slot, so the labels keep their columns (package FU3-UI).
    pub fn row_icon_size(self) -> f32 {
        self.rem_pixels(0.85)
    }
    /// The information mark after a section's heading, as the mock's `.lsec .info .ico`
    /// (0.8 rem).
    pub fn section_info_size(self) -> f32 {
        self.rem_pixels(0.8)
    }
    /// From a section's heading to its information mark, as the mock's `.lsec` gap (6 DIP at
    /// UI 14).
    pub fn section_info_gap(self) -> Pixels {
        self.scaled_px(6.)
    }
    pub fn space(self) -> f32 {
        self.rem_pixels(0.25)
    }
    /// From one status item's content edge to the next: two padded button edges
    /// and the strip's two-DIP gap at the default UI size. Borders stay one DIP.
    pub fn status_item_gap(self) -> Pixels {
        (px(self.padding()) + px(self.line())) * 2. + self.scaled_px(2.)
    }

    /// Separation between status groups, including the status bar's one-DIP divider.
    pub fn status_group_gap(self) -> Pixels {
        self.scaled_px(8.) + px(self.line())
    }
    pub fn padding(self) -> f32 {
        self.rem_pixels(0.5)
    }
    pub fn splitter_hit(self) -> f32 {
        self.rem_pixels(0.5)
    }
    pub fn splitter_step(self) -> f32 {
        self.rem_pixels(0.5)
    }
    pub fn tab_width(self) -> f32 {
        self.rem_pixels(10.0)
    }
    pub fn menu_width(self) -> f32 {
        self.rem_pixels(16.0)
    }
    pub fn tooltip_max_width(self) -> f32 {
        self.rem_pixels(24.0)
    }
    /// Borders and separator lines remain one device-independent pixel.
    pub const fn line(self) -> f32 {
        1.0
    }
}

#[cfg(test)]
// Test assertions deliberately panic on invalid expected values.
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn font_size_rejects_outside_range_without_clamping() {
        for input in [i32::MIN, -1, 0, 11, 25, 100, i32::MAX] {
            assert_eq!(
                FontSize::new(input),
                Err(FontSizeError { requested: input })
            );
        }
        for input in 12..=24 {
            assert_eq!(FontSize::new(input).unwrap().pixels(), input as f32);
        }
    }

    #[test]
    fn rem_dimensions_scale_at_bounds_and_default_but_lines_do_not() {
        for (font, height, padding, space, icon, hit) in [
            (12, 24.0, 6.0, 3.0, 12.0, 6.0),
            (14, 28.0, 7.0, 3.5, 14.0, 7.0),
            (18, 36.0, 9.0, 4.5, 18.0, 9.0),
            (24, 48.0, 12.0, 6.0, 24.0, 12.0),
        ] {
            let metrics = UiMetrics::new(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT);
            assert_eq!(metrics.button_height(), 1.7 * font as f32);
            assert_eq!(metrics.segment_height(), 1.55 * font as f32);
            assert_eq!(metrics.tab_height(), height);
            assert_eq!(metrics.row_height(), height);
            assert_eq!(metrics.tree_row_height(), font as f32 * 1.6);
            assert_eq!(metrics.slot_row_height(), font as f32 * 1.9);
            assert_eq!(metrics.lane_row_height(), font as f32 * 2.4);
            assert_eq!(metrics.picker_row_height(), (25. / 14.) * font as f32);
            for reference in [4., 8., 10., 64., 90., 130., 250., 330.] {
                let actual = f32::from(metrics.scaled_px(reference));
                assert!((actual / reference - font as f32 / 14.).abs() < 0.0001);
            }
            assert_eq!(metrics.padding(), padding);
            let expected_status_gap = px(16. * font as f32 / 14. + 2.);
            assert!((metrics.status_item_gap() - expected_status_gap).abs() < px(0.001));
            assert_eq!(metrics.space(), space);
            assert_eq!(metrics.icon_size(), icon);
            assert_eq!(metrics.splitter_hit(), hit);
            assert_eq!(metrics.line(), 1.0);
            assert_eq!(metrics.body_size(), 0.875 * font as f32);
            assert_eq!(metrics.secondary_size(), 0.78 * font as f32);
            assert_eq!(metrics.title_size(), font as f32);
            assert_eq!(metrics.content_font_size(), 15.0);
        }
        let metrics = UiMetrics::default();
        assert_eq!(metrics.rem_pixels(1.), 14.0);
        assert_eq!(metrics.ui_font_size(), 12.25);
    }
}
