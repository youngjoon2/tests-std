//! Package AIC-TGL (`hbs_ui.md` 46.18): a tree row that carries a toggle. The source answers
//! the state (`TreeSource::toggle`); the tree draws the kit's switch in the row and a press on it
//! activates the row, as `Enter` on the selected leaf does. The row's switch has the toggle's
//! slightly rounded corners (package TGL-SOFT, ADR 0050).

use super::{Fixture, activated, open, row};
use crate::toggle::Switch;
use gpui::{Modifiers, SharedString, TestAppContext};
use hbs_ui::fixtures::rows::RowSource;
use hbs_ui::tree::{TreeRow, TreeSource};
use std::rc::Rc;

/// Rows of depth 0, each with the toggle state its source answers.
struct Switches {
    rows: Vec<(TreeRow, Option<bool>)>,
}

impl TreeSource for Switches {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        self.rows.get(index).map(|(row, _)| row.clone())
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.rows.iter().position(|(row, _)| row.id == id)
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
    fn toggle(&self, index: usize) -> Option<bool> {
        self.rows.get(index).and_then(|(_, on)| *on)
    }
}

fn give(f: &mut Fixture, rows: Vec<(TreeRow, Option<bool>)>) {
    let source: Rc<dyn TreeSource> = Rc::new(Switches { rows });
    f.harness.update(|tree, _, cx| tree.set_source(source, cx));
    f.harness.draw();
}

fn with_detail(id: &str, label: &str, detail: &str) -> TreeRow {
    TreeRow {
        detail: Some(SharedString::from(detail.to_owned())),
        ..row(id, 0, label, None)
    }
}

/// Catches a switch drawn on a row whose source gives none or on a faulty row, a switch that
/// shows another state than the source answers, and a source without toggles that draws one:
/// the switch of each row names its state and stands with its knob at the end while on and at
/// the start while off.
#[gpui::test]
fn a_row_draws_the_switch_of_the_state_its_source_answers(cx: &mut TestAppContext) {
    let mut f = open(cx);
    give(
        &mut f,
        vec![
            (with_detail("on", "가 · 예외", "승인"), Some(true)),
            (with_detail("off", "나 · 예외", "승인 안 함"), Some(false)),
            (row("plain", 0, "다", None), None),
            (row("faulty", 0, " ", None), Some(true)),
        ],
    );
    let on = f.harness.bounds("toggle:on:가 · 예외");
    let off = f.harness.bounds("toggle:off:나 · 예외");
    let (Some(on), Some(off)) = (on, off) else {
        panic!("the two switches were not painted")
    };
    let knob_on = f.harness.bounds("tree-toggle-knob-0");
    let knob_off = f.harness.bounds("tree-toggle-knob-1");
    let (Some(knob_on), Some(knob_off)) = (knob_on, knob_off) else {
        panic!("the knobs were not painted")
    };
    assert!(
        knob_on.center().x > on.center().x,
        "on: the knob at the end"
    );
    assert!(
        knob_off.center().x < off.center().x,
        "off: the knob at the start"
    );
    assert!(f.harness.bounds("toggle:off:가 · 예외").is_none());
    assert!(
        f.harness.bounds("tree-toggle-2").is_none(),
        "no state, no switch"
    );
    assert!(f.harness.bounds("tree-toggle-3").is_none(), "a faulty row");
    assert!(
        f.frame()
            .rows
            .iter()
            .any(|row| row.index == 3 && row.fault.is_some())
    );
    // The label keeps its place before the switch, the detail comes after it.
    let label = f.harness.bounds("tree-label-1");
    let detail = f.harness.bounds("tree-detail-1");
    let (Some(label), Some(detail)) = (label, detail) else {
        panic!("the row's label and detail were not painted")
    };
    assert!(label.right() <= off.left() && off.right() <= detail.left());
    // A source that does not answer toggles draws none.
    f.show(RowSource::new(vec![row("a", 0, "가 · 예외", None)]));
    assert!(f.harness.bounds("tree-toggle-0").is_none());
}

/// Catches a row's switch drawn square or with other radii than the toggle's (the tree drawing
/// a switch of its own), and radii that do not follow the UI font: at UI fonts 16 and 12, the
/// switches of an on row and an off row have every quad over the track with four corners of a
/// quarter rem and every quad over the knob four of an eighth rem.
#[gpui::test]
fn a_rows_switch_has_the_toggles_rounded_corners(cx: &mut TestAppContext) {
    let mut f = open(cx);
    give(
        &mut f,
        vec![
            (with_detail("on", "가 · 예외", "승인"), Some(true)),
            (with_detail("off", "나 · 예외", "승인 안 함"), Some(false)),
        ],
    );
    for ui in [16, 12] {
        f.harness.fonts(ui, 15);
        let switches = [
            Switch::drawn(&mut f.harness, "toggle:on:가 · 예외", "tree-toggle-knob-0"),
            Switch::drawn(&mut f.harness, "toggle:off:나 · 예외", "tree-toggle-knob-1"),
        ];
        let style = f.harness.style();
        let rounded = f.harness.cx.update(|window, _| {
            let quads = window.painted_quads();
            switches.map(|switch| switch.rounded(&quads, style, window.scale_factor()))
        });
        assert_eq!(rounded, [true, true], "UI {ui}: the on and the off switch");
    }
}

/// Catches a press on the switch that does not activate its row, that selects or activates
/// another row, or that leaves the focus outside the tree; and `Enter` on a leaf with a toggle
/// that no longer activates it.
#[gpui::test]
fn a_press_on_the_switch_and_enter_activate_the_row(cx: &mut TestAppContext) {
    let mut f = open(cx);
    give(
        &mut f,
        vec![
            (with_detail("first", "가 · 예외", "승인"), Some(true)),
            (
                with_detail("second", "나 · 예외", "승인 안 함"),
                Some(false),
            ),
        ],
    );
    f.at("first");
    let Some(switch) = f.harness.bounds("tree-toggle-1") else {
        panic!("the second row's switch was not painted")
    };
    f.harness.click(switch.center(), Modifiers::none());
    assert_eq!(f.events.take(), [activated("second")]);
    assert_eq!(
        f.selected().as_deref(),
        Some("first"),
        "the press does not select"
    );
    let focus = f.harness.read(gpui::Focusable::focus_handle);
    assert!(f.harness.is_focused(&focus));
    f.harness.key("enter");
    assert_eq!(f.events.take(), [activated("first")]);
}
