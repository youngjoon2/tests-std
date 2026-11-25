//! Package FX-UI2b (FR judgment 96) through the assembly. The views' own tests stand in their
//! crates; here is the join the assembly makes: a running round shows its loop's total from the
//! plan of the run's own bytes (FR-GAP-20 (3)), which only the workspace's analysis holds.
use crate::support::{AppHarness, ScratchApp};
use gpui::TestAppContext;
use hbs_plan::PlanNodeKind;
use hbs_runs::{Frame, FrameKind, Known, RunInputFile};
use hbs_schema::ScopeSeg;
use hbs_workspace::{NavTarget, Target};
use std::sync::Arc;

const LOOPS: &[u8] = b"test Loop\n  repeat 3\n    step Inner\n      wait 1 ms\n";

/// Catches a running round shown without its total (`· iteration 2`), and a total taken from a
/// plan that is not of the run's bytes.
#[gpui::test]
fn a_running_round_shows_its_loop_total_from_the_plan_of_the_run_s_bytes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui2b-loop-rounds");
    scratch.write_scenario();
    let path = scratch.project_path("loops.hbt");
    scratch.write(&path, LOOPS);
    let dut = scratch.project_path("duts/loops.dut.toml");
    scratch.write(&dut, b"schema = 1\nname = \"loops\"\n");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    h.update(|a, cx| {
        a.models().context().update(cx, |c, cx| {
            c.set(
                Some(dut.as_path().into()),
                None,
                Some(Target::Simulation),
                cx,
            )
        });
        a.open_document(&path, NavTarget::Start, cx);
    });
    h.settle();
    let (docs, analysis, runs, panel) = h.read(|a, _| {
        (
            a.models().documents().clone(),
            a.models().analysis().unwrap().clone(),
            a.models().runs().unwrap().clone(),
            a.run_panel().unwrap(),
        )
    });
    let (file, plan) = h.cx.read(|cx| {
        let docs = docs.read(cx);
        let id = docs
            .ids()
            .into_iter()
            .find(|id| docs.snapshot(*id).is_some_and(|d| d.path.as_ref() == path))
            .unwrap();
        let doc = docs.snapshot(id).unwrap();
        let plan = analysis
            .read(cx)
            .snapshot(id)
            .and_then(|a| a.plan.clone())
            .unwrap_or_else(|| panic!("the open test has no plan"));
        (doc.path.clone(), plan)
    });
    let PlanNodeKind::Repeat { nodes, .. } = &plan.tests()[0].body[0].kind else {
        panic!("the test's first line is not its repeat")
    };
    let inner = nodes[0].step.clone();
    assert_eq!(inner.line, 3);
    // The engine's frame: the step, in its second round (its path holds the round).
    let mut frame_step = inner.clone();
    frame_step
        .path
        .insert(frame_step.path.len() - 1, ScopeSeg::Iter(2));
    let publish = |h: &mut AppHarness, digest: hbs_schema::Digest| {
        let mut snapshot = hbs_runs::fixtures::running();
        let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
        let request = Arc::make_mut(&mut run.request);
        request.file = RunInputFile {
            path: file.clone(),
            digest: digest.clone(),
        };
        request.inputs = Arc::from([request.file.clone()]);
        run.frames = Arc::from([Frame {
            kind: Known::Known(FrameKind::Step),
            title: "Inner".into(),
            step: frame_step.clone(),
            iteration: vec![2],
        }]);
        runs.update(&mut h.cx, |r, cx| {
            hbs_runs::fixtures::publish(r, snapshot, cx)
        });
        h.settle();
        panel.read_with(&h.cx, |p, _| p.positions())
    };
    let shown = publish(&mut h, plan.files()[0].clone());
    assert_eq!(
        shown.first().map(|s| s.as_ref()),
        Some("Running · step · Inner · loops.hbt · Line 3 · iteration 2 / 3"),
        "{shown:?}"
    );
    // A run of other bytes than the open document's: its plan is not the run's.
    let other = hbs_schema::Digest::new(&format!("sha256:{}", "e".repeat(64))).unwrap();
    let shown = publish(&mut h, other);
    assert!(
        shown.first().is_some_and(
            |s| s.ends_with("iteration 2 / Unknown duration or count (no plan of this run)")
        ),
        "{shown:?}"
    );
    scratch.finish();
}
