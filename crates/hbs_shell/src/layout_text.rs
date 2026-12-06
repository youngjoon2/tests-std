//! The text form of the `LayoutState` (contract 48; S2-CG plan 6.2, 6.3 item 11; version 2
//! from package UXR-WORK, which added `places`): JSON with the `version` member, decoded into
//! typed structs that refuse unknown and repeated members. A text of another version, version
//! 1 among them, is refused with its version: no older shape is read. Decoding only; a decoded value still goes through
//! `PreparedLayout::prepare`.
//!
//! The registrant persists the text without knowing the fields (`hbs_shell.md` 48.11). Two
//! failures, two types: a text that does not decode is a [`LayoutTextError`] and gives no
//! `LayoutState`; a decoded value that is not valid is refused later by
//! `PreparedLayout::prepare` with the existing `RejectedState`.

use crate::{LayoutState, PanelPlace, PreferredSize, Rect, Region, RegionState, STATE_VERSION};
use gpui::SharedString;
use serde::{Deserialize, Deserializer, Serialize};

/// The most Unicode scalars of a [`LayoutTextError::Malformed`] excerpt ([출발점]).
pub const LAYOUT_TEXT_EXCERPT_MAX: usize = 32;

/// A layout text that does not decode. The caller still holds the text it passed in and
/// keeps it: a failed input is not a discarded one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutTextError {
    /// Not JSON, not one object, a missing, repeated or unknown member, or a member of the
    /// wrong shape. `excerpt` is the text of the line where decoding stopped: at most
    /// [`LAYOUT_TEXT_EXCERPT_MAX`] scalars that end at that place.
    Malformed { excerpt: SharedString },
    /// The `version` member is not `STATE_VERSION` (2); `found` is its value as JSON text.
    Version { found: SharedString },
}

impl LayoutTextError {
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::Malformed { excerpt } => hbs_ui::ui_format!(
                lang,
                "Could not read layout text: {excerpt}",
                "배치 글을 읽을 수 없음: {excerpt}"
            ),
            Self::Version { found } => hbs_ui::ui_format!(
                lang,
                "Unknown layout text version: {found}",
                "모르는 배치 글의 판: {found}"
            ),
        }
    }
}

/// The text of `state`: one line of JSON, members in a fixed order, each number as the
/// shortest text that reads back to the same `f32`. A number that is not finite is written as
/// `null`, which `layout_from_text` refuses (`Malformed`); the shell's own state is finite.
pub fn layout_to_text(state: &LayoutState) -> String {
    let [left, center, right, bottom, auxiliary] = state.regions.each_ref().map(TextRegion::from);
    let text = TextV2 {
        version: state.version,
        normal_bounds: TextRect {
            x: state.normal_bounds.x,
            y: state.normal_bounds.y,
            width: state.normal_bounds.width,
            height: state.normal_bounds.height,
        },
        maximized: state.maximized,
        regions: TextRegions {
            left,
            center,
            right,
            bottom,
            auxiliary,
        },
        places: state
            .places
            .iter()
            .map(|place| TextPlace {
                panel: place.panel.clone(),
                region: TextRegionName::of(place.region),
            })
            .collect(),
    };
    match serde_json::to_string(&text) {
        Ok(text) => text,
        // Numbers, booleans and strings in structs with named members always serialize.
        Err(error) => panic!("the layout text of plain values: {error}"),
    }
}

/// The `LayoutState` of `text`. First the `version` member is read: a version other than
/// `STATE_VERSION` is `Version`. Then the whole text is decoded into the version-2 structs;
/// anything else is `Malformed` with an excerpt. The value is not validated here.
pub fn layout_from_text(text: &str) -> Result<LayoutState, LayoutTextError> {
    let probe: VersionProbe =
        serde_json::from_str(text).map_err(|error| malformed(text, &error))?;
    // A number that is the integer 2; `2.0`, `"2"`, `1` and the rest are another version.
    if probe.version != STATE_VERSION {
        return Err(LayoutTextError::Version {
            found: probe.version.to_string().into(),
        });
    }
    let decoded: TextV2 = serde_json::from_str(text).map_err(|error| malformed(text, &error))?;
    let TextRegions {
        left,
        center,
        right,
        bottom,
        auxiliary,
    } = decoded.regions;
    Ok(LayoutState {
        version: decoded.version,
        normal_bounds: Rect::new(
            decoded.normal_bounds.x,
            decoded.normal_bounds.y,
            decoded.normal_bounds.width,
            decoded.normal_bounds.height,
        ),
        maximized: decoded.maximized,
        regions: [left, center, right, bottom, auxiliary].map(RegionState::from),
        places: decoded
            .places
            .into_iter()
            .map(|place| PanelPlace {
                panel: place.panel,
                region: place.region.region(),
            })
            .collect(),
    })
}

/// The excerpt of the place where `error` stopped decoding `text`: the scalars of that line
/// that end at the place, at most `LAYOUT_TEXT_EXCERPT_MAX`, without a CR. serde_json counts
/// lines from 1 and the column in bytes; a place inside a scalar moves to the scalar's end.
fn malformed(text: &str, error: &serde_json::Error) -> LayoutTextError {
    let line_start = if error.line() <= 1 {
        0
    } else {
        text.match_indices('\n')
            .nth(error.line() - 2)
            .map_or(text.len(), |(at, _)| at + 1)
    };
    let mut place = line_start.saturating_add(error.column()).min(text.len());
    while !text.is_char_boundary(place) {
        place += 1;
    }
    let line: Vec<char> = text[line_start..place]
        .chars()
        .filter(|c| !matches!(c, '\r' | '\n'))
        .collect();
    let excerpt: String = line[line.len().saturating_sub(LAYOUT_TEXT_EXCERPT_MAX)..]
        .iter()
        .collect();
    LayoutTextError::Malformed {
        excerpt: excerpt.into(),
    }
}

/// The first pass: only `version`, in any JSON object. Other members are skipped here and
/// checked by the second pass; a repeated `version` is refused here.
#[derive(Deserialize)]
struct VersionProbe {
    version: serde_json::Value,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextV2 {
    version: u32,
    normal_bounds: TextRect,
    maximized: bool,
    regions: TextRegions,
    /// Always written, `[]` when no panel was moved; a text without it is refused.
    places: Vec<TextPlace>,
}

/// One moved panel: its id and the region it is in.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextPlace {
    panel: String,
    region: TextRegionName,
}

/// A region as the text spells it. The text has every region's name; `validate` refuses a
/// place in one a panel cannot be moved to.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum TextRegionName {
    Left,
    Center,
    Right,
    Bottom,
    Auxiliary,
}

impl TextRegionName {
    fn of(region: Region) -> Self {
        match region {
            Region::Left => Self::Left,
            Region::Center => Self::Center,
            Region::Right => Self::Right,
            Region::Bottom => Self::Bottom,
            Region::Auxiliary => Self::Auxiliary,
        }
    }
    fn region(self) -> Region {
        match self {
            Self::Left => Region::Left,
            Self::Center => Region::Center,
            Self::Right => Region::Right,
            Self::Bottom => Region::Bottom,
            Self::Auxiliary => Region::Auxiliary,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextRect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// The five regions by name, in the order of `Region::ALL`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextRegions {
    left: TextRegion,
    center: TextRegion,
    right: TextRegion,
    bottom: TextRegion,
    auxiliary: TextRegion,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextRegion {
    open: bool,
    preferred: TextPreferred,
    /// Written as `null` when there is none. A text without the member is refused: with
    /// `deserialize_with` the derive reports a missing member instead of reading `None`.
    #[serde(deserialize_with = "present")]
    active_panel: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum TextPreferred {
    Flexible,
    WidthRem(f32),
    HeightRem(f32),
}

fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(deserializer)
}

impl From<&RegionState> for TextRegion {
    fn from(region: &RegionState) -> Self {
        TextRegion {
            open: region.open,
            preferred: match region.preferred {
                PreferredSize::Flexible => TextPreferred::Flexible,
                PreferredSize::WidthRem(value) => TextPreferred::WidthRem(value),
                PreferredSize::HeightRem(value) => TextPreferred::HeightRem(value),
            },
            active_panel: region.active_panel.clone(),
        }
    }
}

impl From<TextRegion> for RegionState {
    fn from(region: TextRegion) -> Self {
        RegionState {
            open: region.open,
            preferred: match region.preferred {
                TextPreferred::Flexible => PreferredSize::Flexible,
                TextPreferred::WidthRem(value) => PreferredSize::WidthRem(value),
                TextPreferred::HeightRem(value) => PreferredSize::HeightRem(value),
            },
            active_panel: region.active_panel,
        }
    }
}
