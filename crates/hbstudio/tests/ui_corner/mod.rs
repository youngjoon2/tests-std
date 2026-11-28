//! Package UI-CORNER (ADR 0046): the main window the assembly opens paints square boxes, the
//! shell's, the views' and the assembly's own, with one round shape, the dirty mark of a tab
//! strip (a dot whose shape is its meaning). The kit's parts in each of their states are
//! `hbs_ui`'s `tests/corners`; this case looks at the whole window as the person sees it.

use crate::start::{launch, open, open_project, overlay};
use crate::support::{ScratchApp, WindowDriver};
use gpui::{Corners, Quad, ScaledPixels, TestAppContext};
use hbs_shell::ShellOverlay;
use hbs_ui::metrics::UiMetrics;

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

/// The last frame's quads with a rounded corner, as (dirty marks, any other).
fn rounded(main: &mut WindowDriver) -> (usize, Vec<Quad>) {
    main.update(|window, _| {
        let scale = window.scale_factor();
        let (marks, others): (Vec<Quad>, Vec<Quad>) = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.corner_radii != Corners::default())
            .partition(|quad| is_dirty_mark(quad, scale));
        (marks.len(), others)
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
    let (marks, others) = rounded(&mut main);
    assert!(others.is_empty(), "rounded boxes: {others:?}");
    assert_eq!(
        marks, 1,
        "the unsaved tab's dirty mark is the one round shape"
    );
    main.key("ctrl-shift-p");
    assert_eq!(overlay(&h), Some(ShellOverlay::Palette));
    let (marks, others) = rounded(&mut main);
    assert!(
        others.is_empty(),
        "rounded boxes under the palette: {others:?}"
    );
    assert_eq!(marks, 1);
}
