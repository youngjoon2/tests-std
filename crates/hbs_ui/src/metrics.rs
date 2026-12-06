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

/// The named height steps of rows and controls (package UXR-VIS, review L3). At the default UI
/// size (14) each is a whole number of DIP on the 4-DIP grid and neighbouring steps are 4 DIP
/// apart; at every other size the step scales with the UI font and is rounded to a whole DIP.
/// These are the only heights a row or a control has: every role below (a button, a tab, a
/// tree row, a section row) names one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Height {
    /// 20 DIP: an item of the status bar, a chip in a row.
    Compact,
    /// 24 DIP: a button, an input field, a tree or menu row, the status bar.
    Control,
    /// 28 DIP: a tab, a panel header, the editor tool bar, a section header, a list row.
    Bar,
    /// 32 DIP: the title bar, a key/value row of a section, a Timeline lane, a dialog header,
    /// the find line of the palette.
    Wide,
}

impl Height {
    /// The step at a UI font of `rem` DIP, rounded to a whole DIP ([`UiMetrics`] uses it).
    pub fn at(self, rem: f32) -> f32 {
        (self.at_default() * rem / FontSize::UI_DEFAULT.pixels()).round()
    }

    pub const ALL: [Self; 4] = [Self::Compact, Self::Control, Self::Bar, Self::Wide];

    /// The step at the default UI size.
    pub const fn at_default(self) -> f32 {
        match self {
            Self::Compact => 20.,
            Self::Control => 24.,
            Self::Bar => 28.,
            Self::Wide => 32.,
        }
    }
}

/// The named icon sizes (review L15). A glyph beside body or secondary text is `Small`, the
/// glyph of an icon button and of a title is `Regular`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconSize {
    /// 12 DIP: a glyph in a row of body or secondary text (tree rows, status items, chips,
    /// breadcrumbs, section marks, status labels, window buttons).
    Small,
    /// 14 DIP (1 rem): an icon button, a glyph beside a title.
    Regular,
}

impl IconSize {
    /// The step at a UI font of `rem` DIP, rounded to a whole DIP ([`UiMetrics`] uses it).
    pub fn at(self, rem: f32) -> f32 {
        (self.at_default() * rem / FontSize::UI_DEFAULT.pixels()).round()
    }

    pub const ALL: [Self; 2] = [Self::Small, Self::Regular];

    pub const fn at_default(self) -> f32 {
        match self {
            Self::Small => 12.,
            Self::Regular => 14.,
        }
    }
}

/// The named spacing steps, one 4-DIP grid with its half step (review A section 3). Views and the
/// shell take every gap, padding and margin from these; none writes a DIP or rem value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    /// 2 DIP: between touching items of one strip (status items, panel tabs, menu bar items).
    Hair,
    /// 4 DIP: between a glyph and its words, inside a chip, above and below a status line.
    Tight,
    /// 8 DIP: between controls of one row, between sections, the inner edge of a box.
    Gap,
    /// 12 DIP: the start line of every region (tabs, tool bar, panel headers, panel bodies).
    Inset,
    /// 16 DIP: one tree level, the space around a dialog's body and between blocks.
    Wide,
}

impl Space {
    /// The step at a UI font of `rem` DIP, rounded to a whole DIP ([`UiMetrics`] uses it).
    pub fn at(self, rem: f32) -> f32 {
        (self.at_default() * rem / FontSize::UI_DEFAULT.pixels()).round()
    }

    pub const ALL: [Self; 5] = [Self::Hair, Self::Tight, Self::Gap, Self::Inset, Self::Wide];

    pub const fn at_default(self) -> f32 {
        match self {
            Self::Hair => 2.,
            Self::Tight => 4.,
            Self::Gap => 8.,
            Self::Inset => 12.,
            Self::Wide => 16.,
        }
    }
}

/// The widths of the key column of a key/value row (review A section 3: 58, 84, 90 and 130
/// before). On the 4-DIP grid; the mock's `.help .sect-r` (88) and `.sect-r` (130).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyWidth {
    /// 64 DIP: a narrow column beside another (the run summary, a slot's details).
    Short,
    /// 88 DIP: a side panel (command help, bench, a pack's details, CSV details).
    Narrow,
    /// 128 DIP: a wide surface (results, settings, dialogs).
    Wide,
}

impl KeyWidth {
    /// The step at a UI font of `rem` DIP, rounded to a whole DIP ([`UiMetrics`] uses it).
    pub fn at(self, rem: f32) -> f32 {
        (self.at_default() * rem / FontSize::UI_DEFAULT.pixels()).round()
    }

    pub const ALL: [Self; 3] = [Self::Short, Self::Narrow, Self::Wide];

    pub const fn at_default(self) -> f32 {
        match self {
            Self::Short => 64.,
            Self::Narrow => 88.,
            Self::Wide => 128.,
        }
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

    /// One rem: the UI font size in DIP. Layouts kept in rem multiply by it.
    pub fn rem(self) -> f32 {
        self.ui.pixels()
    }

    pub fn rem_pixels(self, units: f32) -> f32 {
        units * self.ui.pixels()
    }

    /// Convert a dimension given at the default 14-DIP UI to this window's size. Views and the
    /// shell call it only with a named constant of their own (a column width, a dialog width),
    /// never with a number (`source_check`).
    pub fn scaled_px(self, at_default: f32) -> Pixels {
        px(at_default * (self.ui.pixels() / FontSize::UI_DEFAULT.pixels()))
    }

    pub fn height(self, step: Height) -> f32 {
        step.at(self.ui.pixels())
    }

    pub fn icon(self, size: IconSize) -> f32 {
        size.at(self.ui.pixels())
    }

    pub fn spacing(self, step: Space) -> f32 {
        step.at(self.ui.pixels())
    }

    /// [`Self::spacing`] as pixels, for the style methods.
    pub fn gap(self, step: Space) -> Pixels {
        px(self.spacing(step))
    }

    pub fn key_width(self, width: KeyWidth) -> Pixels {
        px(width.at(self.ui.pixels()))
    }

    /// The start line of a region: where tab labels, the path of the tool bar, panel titles,
    /// section words and empty-state words begin ([`Space::Inset`], review L2).
    pub fn start_line(self) -> Pixels {
        self.gap(Space::Inset)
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

    /// A button, an input field and a segment group share one height, so a field and the
    /// buttons beside it line up (review L6).
    pub fn button_height(self) -> f32 {
        self.height(Height::Control)
    }
    /// A segment inside a segment group: the group is [`Self::button_height`] tall and its
    /// border takes one line at each side.
    pub fn segment_height(self) -> f32 {
        self.button_height() - 2. * self.line()
    }
    pub fn tab_height(self) -> f32 {
        self.height(Height::Bar)
    }
    pub fn tree_row_height(self) -> f32 {
        self.height(Height::Control)
    }
    /// The rows of a Timeline lane that stack a name and the word under it (the mock's
    /// `.tl-lane`; package FU3-KIT K3): two stacked labels need the widest step.
    pub fn lane_row_height(self) -> f32 {
        self.height(Height::Wide)
    }
    /// The rows of a slot in the steps view, the mock's `.srow2` (package FU3-KIT K4).
    pub fn slot_row_height(self) -> f32 {
        self.height(Height::Bar)
    }
    /// Command palette and finder rows.
    pub fn picker_row_height(self) -> f32 {
        self.height(Height::Control)
    }
    /// The rows of a list and a table.
    pub fn row_height(self) -> f32 {
        self.height(Height::Bar)
    }
    /// A section header and a panel header.
    pub fn header_height(self) -> f32 {
        self.height(Height::Bar)
    }
    /// A key/value row of a section.
    pub fn section_row_height(self) -> f32 {
        self.height(Height::Wide)
    }
    /// The title bar with the menu bar.
    pub fn title_bar_height(self) -> f32 {
        self.height(Height::Wide)
    }
    /// The status bar.
    pub fn status_bar_height(self) -> f32 {
        self.height(Height::Control)
    }
    /// An item of the status bar.
    pub fn status_item_height(self) -> f32 {
        self.height(Height::Compact)
    }
    pub fn icon_size(self) -> f32 {
        self.icon(IconSize::Regular)
    }
    /// The glyph of a tree row's chevron and icon (the mock's `.row .ico`), drawn centred in
    /// the row's [`Self::row_icon_slot`] (package FU3-UI).
    pub fn row_icon_size(self) -> f32 {
        self.icon(IconSize::Small)
    }
    /// The slot of a tree row's icon: as wide as its glyph.
    pub fn row_icon_slot(self) -> f32 {
        self.icon(IconSize::Small)
    }
    /// The slot of a tree row's chevron: the start line less the row's gap, so the icon or the
    /// words after it stand on the region's start line at depth 0 (review L2). The chevron's
    /// glyph is centred on it; its ink is narrower than the slot.
    pub fn chevron_slot(self) -> f32 {
        self.spacing(Space::Gap)
    }
    /// The information mark after a section's heading (the mock's `.lsec .info .ico`).
    pub fn section_info_size(self) -> f32 {
        self.icon(IconSize::Small)
    }
    /// From a section's heading to its information mark.
    pub fn section_info_gap(self) -> Pixels {
        self.gap(Space::Gap)
    }
    /// One tree level (review L23; the Zed reference 2.7 names a 20 px indent at its 16 px UI
    /// font, 1.25 rem; the 4-DIP grid step nearest to that at UI 14 is 16).
    pub fn tree_indent(self) -> f32 {
        self.spacing(Space::Wide)
    }
    pub fn space(self) -> f32 {
        self.spacing(Space::Tight)
    }
    /// From one status item's content edge to the next: two padded button edges and the
    /// strip's hair gap. Borders stay one DIP.
    pub fn status_item_gap(self) -> Pixels {
        (self.gap(Space::Tight) + px(self.line())) * 2. + self.gap(Space::Hair)
    }

    /// Separation between status groups, including the status bar's one-DIP divider.
    pub fn status_group_gap(self) -> Pixels {
        self.gap(Space::Gap) + px(self.line())
    }
    /// The inset at each side of a text button's words, the confirmed mock's `.b`
    /// (`padding:0 calc(var(--ui)*.75)`, review L26). It is the one horizontal inset off the
    /// spacing grid: the mock gives it in rem.
    pub fn button_padding(self) -> f32 {
        self.rem_pixels(0.75)
    }
    pub fn padding(self) -> f32 {
        self.spacing(Space::Gap)
    }
    pub fn splitter_hit(self) -> f32 {
        self.spacing(Space::Gap)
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
    fn text_sizes_and_free_dimensions_scale_with_the_ui_font_but_lines_do_not() {
        for font in [12, 14, 18, 24] {
            let metrics = UiMetrics::new(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT);
            for reference in [4., 8., 10., 64., 90., 130., 250., 330.] {
                let actual = f32::from(metrics.scaled_px(reference));
                assert!((actual / reference - font as f32 / 14.).abs() < 0.0001);
            }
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

    /// Catches a fifth height, a height off the whole DIP, two heights closer than 4 DIP at the
    /// default size, or a role (button, tab, row) that is no step (review L3, L6).
    #[test]
    fn heights_are_four_whole_steps_at_least_four_dip_apart() {
        let metrics = UiMetrics::default();
        let steps: Vec<f32> = Height::ALL.iter().map(|&h| metrics.height(h)).collect();
        assert_eq!(steps.len(), 4);
        assert_eq!(steps, [20., 24., 28., 32.]);
        for pair in steps.windows(2) {
            assert!(pair[1] - pair[0] >= 4., "{pair:?}");
        }
        for font in 12..=24 {
            let metrics = UiMetrics::new(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT);
            let steps: Vec<f32> = Height::ALL.iter().map(|&h| metrics.height(h)).collect();
            for (step, height) in Height::ALL.iter().zip(&steps) {
                assert_eq!(height.fract(), 0., "{step:?} at UI {font}");
                assert!((height - step.at_default() * font as f32 / 14.).abs() <= 0.5);
            }
            for role in [
                metrics.button_height(),
                metrics.tab_height(),
                metrics.tree_row_height(),
                metrics.lane_row_height(),
                metrics.slot_row_height(),
                metrics.picker_row_height(),
                metrics.row_height(),
                metrics.header_height(),
                metrics.section_row_height(),
                metrics.title_bar_height(),
                metrics.status_bar_height(),
                metrics.status_item_height(),
            ] {
                assert!(steps.contains(&role), "{role} at UI {font} is no step");
            }
            // A segment fills its group, which is a button's height.
            assert_eq!(
                metrics.segment_height() + 2. * metrics.line(),
                metrics.button_height()
            );
        }
    }

    /// Catches a third icon size, a fractional icon at the default size, or a row glyph or
    /// section mark that is not a step (review L15).
    #[test]
    fn icons_are_two_whole_steps() {
        let metrics = UiMetrics::default();
        let steps: Vec<f32> = IconSize::ALL.iter().map(|&i| metrics.icon(i)).collect();
        assert_eq!(steps, [12., 14.]);
        for font in 12..=24 {
            let metrics = UiMetrics::new(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT);
            let steps: Vec<f32> = IconSize::ALL.iter().map(|&i| metrics.icon(i)).collect();
            assert!(steps.iter().all(|s| s.fract() == 0.));
            for role in [
                metrics.icon_size(),
                metrics.row_icon_size(),
                metrics.row_icon_slot(),
                metrics.section_info_size(),
            ] {
                assert!(steps.contains(&role), "{role} at UI {font}");
            }
        }
    }

    /// Catches a sixth spacing step, a step off the 2-DIP grid at the default size, the old
    /// 3.5 and 7 DIP tokens, or a spacing role that is no step (review A section 3).
    #[test]
    fn spacing_is_five_steps_of_one_grid() {
        let metrics = UiMetrics::default();
        let steps: Vec<f32> = Space::ALL.iter().map(|&s| metrics.spacing(s)).collect();
        assert_eq!(steps, [2., 4., 8., 12., 16.]);
        assert!(steps.iter().all(|s| s % 2. == 0.));
        for font in 12..=24 {
            let metrics = UiMetrics::new(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT);
            let steps: Vec<f32> = Space::ALL.iter().map(|&s| metrics.spacing(s)).collect();
            for role in [
                metrics.space(),
                metrics.padding(),
                metrics.splitter_hit(),
                metrics.tree_indent(),
                metrics.chevron_slot(),
                f32::from(metrics.start_line()),
                f32::from(metrics.section_info_gap()),
            ] {
                assert!(steps.contains(&role), "{role} at UI {font}");
            }
        }
        assert_eq!(metrics.start_line(), px(12.));
        let widths: Vec<f32> = KeyWidth::ALL
            .iter()
            .map(|&w| f32::from(metrics.key_width(w)))
            .collect();
        assert_eq!(widths, [64., 88., 128.]);
    }
}
