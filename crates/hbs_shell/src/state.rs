use gpui::{App, Bounds, Pixels, TitlebarOptions, WindowBounds, WindowOptions, point, px, size};
use std::fmt;

/// The version of the layout state (contract 48; 2 from package UXR-WORK, which added the panel
/// places). A state of another version is refused as a whole: no older version is read.
pub const STATE_VERSION: u32 = 2;
// T055/T009 native minimum and initial dimensions, in device-independent pixels.
pub const NATIVE_MIN: [f32; 2] = [400., 320.];
pub const INITIAL_SIZE: [f32; 2] = [1280., 800.];
// Bounded UI preferences preserve half-rem keyboard increments and avoid loss
// of the adjacent minimum in f32 subtraction. This is a numeric contract, not
// a configuration knob; values above it are explicitly rejected.
pub(crate) const MAX_PREFERRED_REM: f32 = 65_536.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Left,
    Center,
    Right,
    Bottom,
    Auxiliary,
}
impl Region {
    pub const ALL: [Self; 5] = [
        Self::Left,
        Self::Center,
        Self::Right,
        Self::Bottom,
        Self::Auxiliary,
    ];
    /// The regions a panel can be moved between (`ux.md` 1 「패널 옮기기와 영역 최대화」): the
    /// left, the right and the bottom. The center and the auxiliary region are not.
    pub const MOVABLE: [Self; 3] = [Self::Left, Self::Right, Self::Bottom];
    pub const fn index(self) -> usize {
        self as usize
    }
    /// Whether a panel can be moved into or out of the region.
    pub const fn is_movable(self) -> bool {
        matches!(self, Self::Left | Self::Right | Self::Bottom)
    }
    pub const fn label_in(self, lang: hbs_ui::UiLanguage) -> &'static str {
        match self {
            Self::Left => lang.label("Left", "왼쪽"),
            Self::Center => lang.label("Center", "가운데"),
            Self::Right => lang.label("Right", "오른쪽"),
            Self::Bottom => lang.label("Bottom", "아래"),
            Self::Auxiliary => lang.label("Auxiliary", "보조"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
    pub(crate) fn valid(self) -> bool {
        [
            self.x,
            self.y,
            self.width,
            self.height,
            self.x + self.width,
            self.y + self.height,
        ]
        .iter()
        .all(|n| n.is_finite())
            && self.width > 0.
            && self.height > 0.
    }
    pub(crate) fn contains(self, other: Self) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.x + other.width <= self.x + self.width
            && other.y + other.height <= self.y + self.height
    }
    pub(crate) fn bounds(self) -> Bounds<Pixels> {
        Bounds::new(
            point(px(self.x), px(self.y)),
            size(px(self.width), px(self.height)),
        )
    }
}
impl From<Bounds<Pixels>> for Rect {
    fn from(b: Bounds<Pixels>) -> Self {
        Self::new(
            b.origin.x.into(),
            b.origin.y.into(),
            b.size.width.into(),
            b.size.height.into(),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PreferredSize {
    Flexible,
    WidthRem(f32),
    HeightRem(f32),
}
impl PreferredSize {
    pub(crate) fn value(self) -> f32 {
        match self {
            Self::Flexible => 0.,
            Self::WidthRem(v) | Self::HeightRem(v) => v,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RegionState {
    pub open: bool,
    pub preferred: PreferredSize,
    pub active_panel: Option<String>,
}
/// A panel the person moved out of the region it is registered in (package UXR-WORK, `ux.md`
/// 1 「패널 옮기기와 영역 최대화」): the panel's id and the region it is in. A panel without a
/// place is in its own region.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelPlace {
    pub panel: String,
    pub region: Region,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutState {
    pub version: u32,
    pub normal_bounds: Rect,
    pub maximized: bool,
    pub regions: [RegionState; 5],
    /// The moved panels, each once, each in a movable region (`Region::MOVABLE`).
    pub places: Vec<PanelPlace>,
}
impl Default for LayoutState {
    fn default() -> Self {
        Self {
            version: STATE_VERSION,
            normal_bounds: Rect::new(0., 0., INITIAL_SIZE[0], INITIAL_SIZE[1]),
            maximized: false,
            regions: [
                PreferredSize::WidthRem(14.),
                PreferredSize::Flexible,
                PreferredSize::WidthRem(18.),
                PreferredSize::HeightRem(12.),
                PreferredSize::HeightRem(12.),
            ]
            .map(|preferred| RegionState {
                open: true,
                preferred,
                active_panel: None,
            }),
            places: Vec::new(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateError {
    Version(u32),
    WindowBounds,
    RegionSize(Region),
    EmptyPanelId(Region),
    /// A panel place whose id is empty or listed twice, or whose region is not movable.
    PanelPlace(String),
}
impl StateError {
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        let region = |r: &Region| match r {
            Region::Left => lang.label("left", "왼쪽"),
            Region::Right => lang.label("right", "오른쪽"),
            Region::Auxiliary => lang.label("auxiliary", "보조"),
            Region::Center => lang.label("center", "가운데"),
            Region::Bottom => lang.label("bottom", "아래"),
        };
        match self {
            Self::Version(v) => hbs_ui::ui_format!(
                lang,
                "Unsupported layout version {v}",
                "지원하지 않는 배치 판 {v}"
            ),
            Self::WindowBounds => lang
                .label(
                    "Window bounds must be finite and at least 400 by 320 DIP",
                    "창 크기는 유한하고 400 × 320 DIP 이상이어야 함",
                )
                .into(),
            Self::RegionSize(r) => hbs_ui::ui_format!(
                lang,
                "Invalid preferred size for {} region",
                "{} 영역 기본 크기 오류",
                region(r)
            ),
            Self::EmptyPanelId(r) => hbs_ui::ui_format!(
                lang,
                "Active panel ID is empty in {} region",
                "{} 영역의 활성 패널 ID가 비어 있음",
                region(r)
            ),
            Self::PanelPlace(panel) => hbs_ui::ui_format!(
                lang,
                "Invalid place of panel {panel}",
                "패널 {panel}의 자리 오류"
            ),
        }
    }
}
impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version(v) => write!(f, "unsupported layout version {v}"),
            Self::WindowBounds => {
                f.write_str("window bounds must be finite and at least 400 by 320 DIP")
            }
            Self::RegionSize(r) => write!(f, "invalid preferred size for {r:?}"),
            Self::EmptyPanelId(r) => write!(f, "empty active panel ID for {r:?}"),
            Self::PanelPlace(panel) => write!(f, "invalid place of panel {panel}"),
        }
    }
}
impl std::error::Error for StateError {}
impl LayoutState {
    pub fn validate(&self) -> Result<(), StateError> {
        if self.version != STATE_VERSION {
            return Err(StateError::Version(self.version));
        }
        if !self.normal_bounds.valid()
            || self.normal_bounds.width < NATIVE_MIN[0]
            || self.normal_bounds.height < NATIVE_MIN[1]
        {
            return Err(StateError::WindowBounds);
        }
        for r in Region::ALL {
            let state = &self.regions[r.index()];
            let valid = match (r, state.preferred) {
                (Region::Center, PreferredSize::Flexible) => true,
                (Region::Left, PreferredSize::WidthRem(v)) => valid_rem(v, 10.),
                (Region::Right, PreferredSize::WidthRem(v)) => valid_rem(v, 12.),
                (Region::Bottom | Region::Auxiliary, PreferredSize::HeightRem(v)) => {
                    valid_rem(v, 7.)
                }
                _ => false,
            };
            if !valid {
                return Err(StateError::RegionSize(r));
            }
            if state
                .active_panel
                .as_ref()
                .is_some_and(|id| id.trim().is_empty())
            {
                return Err(StateError::EmptyPanelId(r));
            }
        }
        let mut seen = std::collections::HashSet::new();
        for place in &self.places {
            if place.panel.trim().is_empty()
                || !place.region.is_movable()
                || !seen.insert(place.panel.as_str())
            {
                return Err(StateError::PanelPlace(place.panel.clone()));
            }
        }
        Ok(())
    }
}
fn valid_rem(v: f32, min: f32) -> bool {
    v.is_finite() && v >= min && v <= MAX_PREFERRED_REM
}

#[derive(Clone, Debug, PartialEq)]
pub struct RejectedState {
    pub original: LayoutState,
    pub reason: StateError,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PlacementAdjusted {
    pub requested: Rect,
    pub visible: Rect,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoUsableDisplay;
impl fmt::Display for NoUsableDisplay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no display can contain the native minimum window size")
    }
}
impl std::error::Error for NoUsableDisplay {}
impl NoUsableDisplay {
    /// The refusal in `lang`, as the screen shows it (FX-UI1b device).
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> &'static str {
        lang.label(
            "no display can contain the native minimum window size",
            "창의 최소 크기가 들어갈 화면이 없음",
        )
    }
}

/// Validated startup input. Rejected input remains owned by the caller-facing result.
#[derive(Clone, Debug)]
pub struct PreparedLayout {
    pub(crate) state: LayoutState,
    pub rejected: Option<RejectedState>,
    pub placement_adjusted: Option<PlacementAdjusted>,
}
impl PreparedLayout {
    pub fn state(&self) -> &LayoutState {
        &self.state
    }
    pub fn prepare(saved: Option<LayoutState>, displays: &[Rect]) -> Result<Self, NoUsableDisplay> {
        let primary = displays
            .iter()
            .copied()
            .find(|b| b.valid() && b.width >= NATIVE_MIN[0] && b.height >= NATIVE_MIN[1])
            .ok_or(NoUsableDisplay)?;
        let mut rejected = None;
        let mut state = match saved {
            Some(value) => match value.validate() {
                Ok(()) => value,
                Err(reason) => {
                    rejected = Some(RejectedState {
                        original: value,
                        reason,
                    });
                    LayoutState::default()
                }
            },
            None => LayoutState::default(),
        };
        let requested = state.normal_bounds;
        let mut placement_adjusted = None;
        // Keep a fully visible rectangle unchanged. Otherwise center and fit on
        // the first usable display; do not leave the titlebar outside its bounds.
        if !displays.iter().any(|b| b.valid() && b.contains(requested)) {
            let width = requested.width.min(primary.width);
            let height = requested.height.min(primary.height);
            state.normal_bounds = Rect::new(
                primary.x + (primary.width - width) / 2.,
                primary.y + (primary.height - height) / 2.,
                width,
                height,
            );
            placement_adjusted = Some(PlacementAdjusted {
                requested,
                visible: state.normal_bounds,
            });
        }
        Ok(Self {
            state,
            rejected,
            placement_adjusted,
        })
    }
    pub fn for_app(saved: Option<LayoutState>, cx: &App) -> Result<Self, NoUsableDisplay> {
        let displays: Vec<_> = cx
            .displays()
            .iter()
            .map(|d| Rect::from(d.bounds()))
            .collect();
        Self::prepare(saved, &displays)
    }
    pub fn window_options(&self) -> WindowOptions {
        let bounds = self.state.normal_bounds.bounds();
        WindowOptions {
            window_bounds: Some(if self.state.maximized {
                WindowBounds::Maximized(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            }),
            titlebar: Some(TitlebarOptions {
                title: None,
                appears_transparent: true,
                traffic_light_position: None,
            }),
            window_min_size: Some(size(px(NATIVE_MIN[0]), px(NATIVE_MIN[1]))),
            ..WindowOptions::default()
        }
    }
}
