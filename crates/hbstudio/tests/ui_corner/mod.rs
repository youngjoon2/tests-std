//! Package UI-CORNER (ADR 0046): the windows the assembly opens paint square boxes, the shell's,
//! the views' and the assembly's own. Two kinds of shapes may be round, each told apart by being
//! what it is, not by a small radius:
//!
//! - the dirty mark of a tab strip (a dot whose shape is its meaning), by its shape;
//! - the track and the knob of a toggle's switch (package TGL-SOFT, ADR 0050), by lying on the
//!   bounds of a switch the window drew (its selectors) with that part's radius.
//!
//! The kit's parts in each of their states are `hbs_ui`'s `tests/corners` and `tests/toggle`;
//! these cases look at the main window and at the settings window, whose setting 11 is a toggle,
//! as the person sees them.

use crate::start::{launch, open, open_project, overlay};
use crate::support::{ScratchApp, WindowDriver};
use gpui::{Bounds, Corners, Modifiers, Pixels, Quad, ScaledPixels, TestAppContext, px, size};
use hbs_shell::ShellOverlay;
use hbs_ui::metrics::UiMetrics;

/// The corner radius of a switch's track, in rem of the UI font (ADR 0050), written by hand.
const TRACK_RADIUS_REM: f32 = 0.25;
/// The corner radius of a switch's knob, in rem of the UI font (ADR 0050), written by hand.
const KNOB_RADIUS_REM: f32 = 0.125;

/// The track of setting 11's switch in the settings window, in the default language (English)
/// with the value unset (off): the kit's `toggle_selector(false, name)`.
const SETTING_11_TRACK: &str = "toggle:off:Proceed with AI operations without approval";
/// The knob of setting 11's switch: the toggle's id with `-knob` (`hbs_ui.md` 「꾸러미 AIC-TGL:
/// 토글」, 「기록」). The settings view gives its toggle the id `("settings-toggle", 10)`, the
/// item's place in `SETTINGS_ITEMS`.
const SETTING_11_KNOB: &str = "settings-toggle-10-knob";

/// Whether `quad` has the dirty mark's shape: a dot one padding wide (the default UI font's),
/// each corner half its side.
fn is_dirty_mark(quad: &Quad, scale: f32) -> bool {
    let side = UiMetrics::default().padding() * scale;
    let near = |value: ScaledPixels, wanted: f32| (value.0 - wanted).abs() <= 0.5;
    let radii = &quad.corner_radii;
    near(quad.bounds.size.width, side)
        && near(quad.bounds.size.height, side)
        && [
            radii.top_left,
            radii.top_right,
            radii.bottom_right,
            radii.bottom_left,
        ]
        .into_iter()
        .all(|radius| near(radius, side / 2.))
}

/// Whether `quad` was painted over `part`: paint snaps a quad to device pixels, so each edge may
/// lie up to one away.
fn over(quad: &Quad, part: Bounds<Pixels>, scale: f32) -> bool {
    let near =
        |painted: ScaledPixels, wanted: Pixels| (painted.0 - f32::from(wanted) * scale).abs() <= 1.;
    near(quad.bounds.left(), part.left())
        && near(quad.bounds.right(), part.right())
        && near(quad.bounds.top(), part.top())
        && near(quad.bounds.bottom(), part.bottom())
}

/// Whether all four corners of `quad` are `rem` rem of the default UI font, in scaled pixels.
fn radii_are(quad: &Quad, rem: f32, scale: f32) -> bool {
    let radius = rem * UiMetrics::default().rem_pixels(1.) * scale;
    let radii = &quad.corner_radii;
    [
        radii.top_left,
        radii.top_right,
        radii.bottom_right,
        radii.bottom_left,
    ]
    .into_iter()
    .all(|corner| corner.0 == radius)
}

/// The quads of one frame with a rounded corner, sorted.
struct Rounded {
    /// Dirty marks.
    marks: usize,
    /// Quads over a switch's track with the track's radius at every corner.
    tracks: usize,
    /// Quads over a switch's knob with the knob's radius at every corner.
    knobs: usize,
    /// Every other rounded quad.
    others: Vec<Quad>,
}

/// The last frame's quads with a rounded corner, sorted into dirty marks, parts of `switches`
/// (the selectors of a track and of its knob) and any other. A switch that was not painted fails.
fn rounded(window: &mut WindowDriver, switches: &[(&'static str, &'static str)]) -> Rounded {
    let mut bounds = |selector: &'static str| {
        window
            .cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} was not painted"))
    };
    let parts: Vec<(Bounds<Pixels>, Bounds<Pixels>)> = switches
        .iter()
        .map(|&(track, knob)| (bounds(track), bounds(knob)))
        .collect();
    window.update(|window, _| {
        let scale = window.scale_factor();
        let mut rounded = Rounded {
            marks: 0,
            tracks: 0,
            knobs: 0,
            others: Vec::new(),
        };
        for quad in window.painted_quads() {
            if quad.corner_radii == Corners::default() {
                continue;
            }
            if is_dirty_mark(&quad, scale) {
                rounded.marks += 1;
            } else if parts.iter().any(|&(track, _)| {
                over(&quad, track, scale) && radii_are(&quad, TRACK_RADIUS_REM, scale)
            }) {
                rounded.tracks += 1;
            } else if parts.iter().any(|&(_, knob)| {
                over(&quad, knob, scale) && radii_are(&quad, KNOB_RADIUS_REM, scale)
            }) {
                rounded.knobs += 1;
            } else {
                rounded.others.push(quad);
            }
        }
        rounded
    })
}

/// Catches a box of the shell, a view or the assembly drawn with rounded corners: with a project
/// open, an unsaved document and then the command palette over the window, every quad the main
/// window paints is square but the dirty mark of the unsaved tab.
#[gpui::test]
fn every_box_the_main_window_paints_is_square_but_the_dirty_marks(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-ui-corner");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    open(&mut h, &scratch.project_path("README.md"));
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    let found = rounded(&mut main, &[]);
    assert!(found.others.is_empty(), "rounded boxes: {:?}", found.others);
    assert_eq!(
        found.marks, 1,
        "the unsaved tab's dirty mark is the one round shape"
    );
    main.key("ctrl-shift-p");
    assert_eq!(overlay(&h), Some(ShellOverlay::Palette));
    let found = rounded(&mut main, &[]);
    assert!(
        found.others.is_empty(),
        "rounded boxes under the palette: {:?}",
        found.others
    );
    assert_eq!(found.marks, 1);
}

/// Catches a box of the settings window drawn with rounded corners, setting 11's switch drawn
/// square or with other radii than ADR 0050's, and a rounded box let through for being small:
/// with the category Agents chosen, the window paints setting 11's toggle, its rounded quads are
/// the switch's track and knob, each with its radius, and there is no other.
#[gpui::test]
fn the_settings_window_rounds_only_the_switch_of_its_toggle(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-ui-corner-settings");
    let mut h = launch(cx, &scratch);
    h.main_window().draw();
    h.main_window().key("ctrl-,");
    h.settle();
    let mut settings = h.settings_window();
    settings.draw();
    let agents = settings
        .cx
        .debug_bounds("text:Agents")
        .expect("the category button Agents is painted");
    settings
        .cx
        .simulate_click(agents.center(), Modifiers::none());
    settings.draw();
    // Setting 11 is the last item: in the window's first size (1080 DIP high) it lies below the
    // view and paint leaves its quads out. A window tall enough shows it without scrolling.
    settings.cx.simulate_resize(size(px(1536.), px(1600.)));
    settings.draw();
    let found = rounded(&mut settings, &[(SETTING_11_TRACK, SETTING_11_KNOB)]);
    assert!(found.others.is_empty(), "rounded boxes: {:?}", found.others);
    assert_eq!(found.marks, 0, "the settings window has no tab strip");
    assert!(
        found.tracks > 0 && found.knobs > 0,
        "setting 11's track and knob are rounded: {} and {} quads",
        found.tracks,
        found.knobs
    );
    drop(settings);
    drop(h);
    scratch.finish();
}
