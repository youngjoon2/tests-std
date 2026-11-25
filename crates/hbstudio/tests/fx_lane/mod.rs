//! Package FX-LANE through the assembly and the real plan: the step card's window lanes and the
//! diagram's axis (FR-UXA-14, FR-ALL-15, FR-GAP-20 (1)), and the lines of a move's
//! `소속 바뀜` report as places the source goes to (FR-GAP-20 (2)).

use gpui::{Modifiers, TestAppContext};
use hbs_ui::lane::{LaneShape, Scale};
use hbs_view_diagram::MarkKind;
use hbs_view_steps::{LaneDrawn, MoveDirection};
use hbs_workspace::NavTarget;

use crate::scenario::{caret, frame, line_id, line_start, open, run_title, start_scenario, text};
use crate::support::{AppHarness, ScratchApp};

/// One step with two windows of other delays and lengths under one action, and a window whose
/// length a `for each` name gives at run time.
const LANES: &str = "uses supply main\n\ntest Lanes\n  step Power\n    main.on\n      within 3 s\n        expect main.voltage in 11 V .. 13 V\n      within 200 ms .. 1 s\n        expect main.current in 0.1 A .. 0.5 A for 100 ms\n  for each t in 1 s, 2 s\n    step Named\n      main.off\n        within $t\n          expect main.voltage < 1 V\n";

fn steps(h: &AppHarness, id: hbs_workspace::DocumentId) -> gpui::Entity<hbs_view_steps::StepsView> {
    h.read(|a, _| a.steps_view(&a.tab_of(id).unwrap()).unwrap())
}

/// AC 1 and 3 through the real plan of a written example: the card `Power` draws its two
/// windows as lanes on one proportional axis (3 s, with the hatched lead of `main.on`'s own
/// time), each with its start mark, interval and chip; the card `Named` has no lane for the
/// window of `$t` and shows `모름` with the window's source and its loop. The diagram puts the
/// same windows on its axis. Before FX-LANE neither view had a lane or an axis.
#[gpui::test]
fn a_written_step_with_two_windows_draws_two_lanes_on_one_axis(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-lane-lanes");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let file = "tests/lanes.hbt";
    scratch.write(&scratch.project_path(file), LANES.as_bytes());
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    let source = text(&h, id);
    run_title(&mut h, "보기: 단계");
    h.settle();
    let view = steps(&h, id);
    let mut main = h.main_window();
    main.update(|window, cx| {
        view.update(cx, |v, cx| v.select_line(line_id(&source, 5), window, cx))
    })
    .unwrap();
    h.settle();
    main.draw();
    let lanes =
        h.cx.read(|cx| view.read(cx).frame(cx).lanes)
            .expect("the card Power shows lanes");
    assert_eq!(lanes.card.line, line_id(&source, 4));
    assert_eq!(
        lanes.caption.as_ref(),
        "창 레인 · 계획 · 상대 · 비례 축 · 기준 ━ 3 s · 빗금: 지령부터 응답까지, 모름(장비 동작)"
    );
    let drawn = lanes
        .lanes
        .iter()
        .map(|lane| (lane.label.to_string(), lane.drawn.clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        drawn,
        [
            (
                "main.on · within 3 s".to_owned(),
                LaneDrawn::Known {
                    shape: LaneShape {
                        origin: 1_500,
                        start: 0,
                        end: 10_000,
                        lead: true
                    },
                    chip: "기준 ━ 3 s".into()
                }
            ),
            (
                "main.on · within 200 ms .. 1 s".to_owned(),
                LaneDrawn::Known {
                    shape: LaneShape {
                        origin: 1_500,
                        start: 2_067,
                        end: 4_333,
                        lead: false
                    },
                    chip: "200 ms ━ 1 s".into()
                }
            ),
        ]
    );
    for selector in [
        "lane-lead:steps-0",
        "lane-bar:steps-0",
        "lane-start:steps-1",
        "lane-bar:steps-1",
        "text:기준 ━ 3 s",
        "text:200 ms ━ 1 s",
    ] {
        assert!(main.cx.debug_bounds(selector).is_some(), "{selector}");
    }
    // The card `Named`: the window of `$t` builds no lane.
    main.update(|window, cx| {
        view.update(cx, |v, cx| v.select_line(line_id(&source, 12), window, cx))
    })
    .unwrap();
    h.settle();
    main.draw();
    let lanes =
        h.cx.read(|cx| view.read(cx).frame(cx).lanes)
            .expect("the card Named shows its lane row");
    assert_eq!(lanes.card.line, line_id(&source, 11));
    assert_eq!(lanes.lanes.len(), 1);
    let lane = &lanes.lanes[0];
    assert_eq!(lane.label.as_ref(), "main.off · within $t");
    assert_eq!(lane.rounds.as_deref(), Some("반복 값 2개 · 각 회차"));
    let LaneDrawn::Unknown { words } = &lane.drawn else {
        panic!("a lane was built for a length the plan does not know: {lane:?}")
    };
    assert!(words.starts_with("기준 ━ 모름(슬롯 "), "{words}");
    assert!(main.cx.debug_bounds("lane-bar:steps-0").is_none());
    drop(main);
    // The diagram: the same windows on its one axis, by their plan lengths.
    run_title(&mut h, "보기: 다이어그램");
    h.settle();
    let diagram = h.read(|a, _| a.diagram_view(&a.tab_of(id).unwrap()).unwrap());
    let f = h.cx.read(|cx| diagram.read(cx).frame(cx));
    let axis = f.axis.expect("the diagram has an axis");
    assert_eq!(
        (axis.scale(), axis.span(), axis.origin()),
        (Scale::Proportional, 3_000_000_000, 1_500)
    );
    let marks = f.timeline.unwrap_or_default();
    let bar = |number| {
        marks
            .iter()
            .find(|m| m.kind == MarkKind::WindowBar && m.source.line == line_id(&source, number))
            .and_then(|m| m.shape)
    };
    assert_eq!(
        bar(6),
        Some(LaneShape {
            origin: 1_500,
            start: 0,
            end: 10_000,
            lead: true
        })
    );
    assert_eq!(
        bar(8),
        Some(LaneShape {
            origin: 1_500,
            start: 2_067,
            end: 4_333,
            lead: false
        })
    );
    drop(h);
    scratch.finish();
}

/// AC 4 through the assembly: after a move that changes the owner of a comment, the steps
/// view's [4줄로 가기] makes the comment line the shared selection; the source view goes there.
/// The analysis of the moved text keeps the report. Before FX-LANE the report had no way to the
/// line and that analysis ended it.
#[gpui::test]
fn the_report_of_a_move_takes_the_source_to_the_line(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-lane-report");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let file = "tests/sweep.hbt";
    // A comment indented by two tabs comes to stand over the tab line `\t\twait 3 s` when the
    // step leaves from between them (`hbs_view_steps` tests, D-6).
    let original = "test Sweep\n  repeat 2\n    wait 1 s\n\t\t# remains\n    step Check\n      wait 2 s\n\t\twait 3 s\n  wait 4 s\n";
    scratch.write(&scratch.project_path(file), original.as_bytes());
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    let before = text(&h, id);
    run_title(&mut h, "보기: 단계");
    h.settle();
    let view = steps(&h, id);
    let mut main = h.main_window();
    main.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.move_card(line_id(&before, 5), MoveDirection::Down, window, cx)
        })
    })
    .unwrap();
    h.settle();
    main.draw();
    let moved = text(&h, id);
    assert_eq!(
        moved.as_str(),
        "test Sweep\n  repeat 2\n    wait 1 s\n\t\t# remains\n\t\twait 3 s\n  wait 4 s\n  step Check\n    wait 2 s\n"
    );
    let report = h.cx.read(|cx| view.read(cx).frame(cx));
    assert_eq!(report.reparented_lines.as_ref(), &[4]);
    let Some(go) = main.cx.debug_bounds("text:4줄로 가기") else {
        panic!("no button goes to line 4")
    };
    main.cx.simulate_click(go.center(), Modifiers::none());
    main.draw();
    h.settle();
    let comment = line_id(&moved, 4);
    let shared = h.read(|a, cx| a.models().navigator().read(cx).selection());
    assert_eq!(shared.map(|selection| selection.line), Some(comment));
    drop(main);
    run_title(&mut h, "보기: 원문");
    h.settle();
    h.main_window().draw();
    assert_eq!(frame(&h, id).followed_line(), Some(comment));
    assert_eq!(caret(&h, id), line_start(&moved, 4));
    drop(h);
    scratch.finish();
}
