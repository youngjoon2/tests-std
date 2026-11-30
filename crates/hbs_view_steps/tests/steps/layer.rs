//! `StepsFrame::layer` (`hbs_view_steps.md` 2): the line of the third layer
//! (`CheckLayer::Bench`) when the text and registry layers ran and it did not, in the view's
//! language, and the status label that shows it; `None` otherwise.

use super::{now, only, open, wait};
use crate::support::Harness;
use gpui::TestAppContext;
use hbs_view_steps::StepsView;
use hbs_workspace::fixtures::projection as given;
use hbs_workspace::{DerivedState, LayerReason, LayerState};
use std::sync::Arc;

const TEXT: &[u8] = b"test Layer\n  wait 1 s\n";
/// The line for `LayerReason::NoDutProfile`, by hand from the contract's form and the reason's
/// words (`DUT 프로필을 고르지 않음` / `No DUT profile selected`).
const KOREAN: &str = "DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)";
const ENGLISH: &str = "DUT profile and bench: Unavailable (no DUT profile selected)";
/// The status labels of those lines (the kit's `status:{icon}:{words}`, the warning icon).
const KOREAN_LABEL: &str =
    "status:triangle-alert.svg:DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)";
const ENGLISH_LABEL: &str =
    "status:triangle-alert.svg:DUT profile and bench: Unavailable (no DUT profile selected)";

fn no_dut() -> LayerState {
    LayerState::Unavailable(LayerReason::NoDutProfile)
}

/// Hands the view a current analysis of the open text with `layers`, and draws.
fn analysed(h: &mut Harness<StepsView>, layers: [LayerState; 3]) {
    let snapshot = h.snapshot();
    let line = &snapshot.text.lines()[1];
    let mut analysis =
        (*given::projected_analysis(&snapshot, only(vec![wait(line, 1_000_000_000)]))).clone();
    analysis.script = Some(Arc::new(hbs_script::parse(&snapshot.text)));
    analysis.layers = layers;
    let current = now(analysis.key);
    assert!(
        h.update(|view, window, cx| view.set_analysis(
            Some(Arc::new(analysis)),
            Some(current),
            window,
            cx
        ))
        .is_ok()
    );
    h.draw();
}

fn layer(h: &mut Harness<StepsView>) -> Option<String> {
    h.frame(|view, cx| view.frame(cx).layer.as_deref().map(str::to_owned))
}

/// Only the bench layer did not run: the plan's card is drawn, the state is `현재`, and the
/// layer's line is the frame's `layer` and a warning label, in Korean and, once the window's
/// language is English, in English; an analysis whose layers all ran has no line. Catches a
/// view that leaves `layer` unset, a line not made again in the new language, and a line kept
/// from an earlier analysis.
#[gpui::test]
fn the_bench_layer_that_did_not_run_is_the_frames_layer_in_the_views_language(
    cx: &mut TestAppContext,
) {
    let mut h = open(cx, TEXT);
    analysed(&mut h, [LayerState::Done, LayerState::Done, no_dut()]);
    let frame = h.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.state, DerivedState::Current);
    assert_eq!(frame.cards.len(), 1);
    assert_eq!(frame.layer.as_deref(), Some(KOREAN));
    assert!(h.cx.debug_bounds(KOREAN_LABEL).is_some());

    let appearance = h.appearance.clone();
    h.cx.update(|_, cx| {
        appearance.update(cx, |appearance, cx| {
            appearance.set_language(hbs_ui::UiLanguage::English, cx)
        })
    });
    h.draw();
    assert_eq!(layer(&mut h).as_deref(), Some(ENGLISH));
    assert!(h.cx.debug_bounds(ENGLISH_LABEL).is_some());
    assert!(h.cx.debug_bounds(KOREAN_LABEL).is_none());

    analysed(
        &mut h,
        [LayerState::Done, LayerState::Done, LayerState::Done],
    );
    assert_eq!(layer(&mut h), None);
    assert!(h.cx.debug_bounds(ENGLISH_LABEL).is_none());
    h.finish();
}

/// The bench layer did not run, but neither did an earlier layer: there is no layer line (the
/// state is `쓸 수 없음` with the earlier layer's reason), and no line without an analysis.
/// Catches a line that does not look at the text and registry layers, and one that outlives the
/// analysis it was made from.
#[gpui::test]
fn no_layer_line_without_the_earlier_layers_or_an_analysis(cx: &mut TestAppContext) {
    let mut h = open(cx, TEXT);
    for (earlier, reason) in [
        (
            [
                LayerState::Done,
                LayerState::Unavailable(LayerReason::RegistryLoading),
            ],
            "레지스트리를 읽는 중",
        ),
        (
            [
                LayerState::Unavailable(LayerReason::NotThisKind),
                LayerState::Done,
            ],
            "이 파일 종류에는 없음",
        ),
    ] {
        analysed(&mut h, [LayerState::Done, LayerState::Done, no_dut()]);
        assert_eq!(layer(&mut h).as_deref(), Some(KOREAN), "{reason}");
        let [text, registry] = earlier;
        analysed(&mut h, [text, registry, no_dut()]);
        let frame = h.frame(|view, cx| view.frame(cx));
        assert_eq!(frame.state, DerivedState::Unavailable(Arc::from(reason)));
        assert_eq!(frame.layer, None, "{reason}");
        assert!(h.cx.debug_bounds(KOREAN_LABEL).is_none(), "{reason}");
    }
    analysed(&mut h, [LayerState::Done, LayerState::Done, no_dut()]);
    assert_eq!(layer(&mut h).as_deref(), Some(KOREAN));
    assert!(
        h.update(|view, window, cx| view.set_analysis(None, None, window, cx))
            .is_ok()
    );
    h.draw();
    assert_eq!(layer(&mut h), None);
    assert!(h.cx.debug_bounds(KOREAN_LABEL).is_none());
    h.finish();
}
