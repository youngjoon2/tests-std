//! Package FX-LANE: the window lanes of a card (FR-UXA-14, FR-ALL-15, FR-GAP-20 (1)) and the
//! lines of a move's `소속 바뀜` report as places to go to (FR-GAP-20 (2)).

use super::{only, open, publish, wait};
use crate::support::Harness;
use gpui::{Modifiers, TestAppContext};
use hbs_plan::{
    Count, Length, LengthUnknown, PlanValue, Projected, ProjectedAction, ProjectedKind,
    ProjectedWindow, SlotId, SourceMap, WindowAnchor,
};
use hbs_schema::Nanos;
use hbs_text::Line;
use hbs_ui::lane::LaneShape;
use hbs_view_steps::{LaneDrawn, MoveDirection, StepsView};

const MS: u64 = 1_000_000;
const S: u64 = 1_000_000_000;

fn source(line: &Line) -> SourceMap {
    SourceMap {
        file: 0,
        line: line.id,
        range: line.content,
    }
}

fn part(line: &Line, kind: ProjectedKind) -> Projected {
    let mut part = wait(line, 0);
    part.kind = kind;
    part
}

fn window(line: &Line, delay: Option<Length>, length: Length) -> ProjectedWindow {
    ProjectedWindow {
        step: wait(line, 0).step,
        source: source(line),
        anchor: WindowAnchor::Action,
        delay,
        length,
        full: false,
        marks: vec![],
    }
}

fn action(line: &Line, verb: &str, windows: Vec<ProjectedWindow>) -> Projected {
    part(
        line,
        ProjectedKind::Action(ProjectedAction {
            role: hbs_schema::fixtures::name("main"),
            vendor: None,
            verb: hbs_schema::fixtures::name(verb),
            length: Length::Unknown(LengthUnknown::Action),
            windows,
        }),
    )
}

fn step(line: &Line, title: &str, parts: Vec<Projected>) -> Projected {
    part(
        line,
        ProjectedKind::Step {
            title: Some(title.into()),
            slot: None,
            parts,
        },
    )
}

fn known(nanos: u64) -> Length {
    Length::Known(Nanos(nanos))
}

/// Two steps: `Power` with two windows of other delays and lengths under one action, and `Loop`
/// with a window in a `repeat 3` and one whose length a `for each` name gives at run time; then
/// a card without a window.
const LANES: &str = "test Lanes\n  step Power\n    main.on\n      within 3 s\n        expect main.voltage in 11 V .. 13 V\n      within 200 ms .. 1 s\n        expect main.current in 0.1 A .. 0.5 A for 100 ms\n    wait 1 s\n  step Loop\n    repeat 3\n      main.off\n        within 10 ms\n          expect main.voltage < 1 V\n    for each t\n      in 1 s, 2 s\n      main.on\n        within $t\n          expect main.voltage > 11 V\n  wait 5 s\n";

/// The hand projection of [`LANES`] (lines by their 0-based index).
fn lanes_projection(lines: &[Line]) -> hbs_plan::Projection {
    let mut held = window(&lines[5], Some(known(200 * MS)), known(S));
    held.marks.push(hbs_plan::ProjectedMark {
        source: source(&lines[6]),
        step: wait(&lines[6], 0).step,
        mode: hbs_plan::MarkMode::Expect {
            hold: Some(known(100 * MS)),
        },
    });
    let power = step(
        &lines[1],
        "Power",
        vec![
            action(
                &lines[2],
                "on",
                vec![window(&lines[3], None, known(3 * S)), held],
            ),
            wait(&lines[7], S),
        ],
    );
    let repeated = part(
        &lines[9],
        ProjectedKind::Repeat {
            count: Count::Known(3),
            parts: vec![action(
                &lines[10],
                "off",
                vec![window(&lines[11], None, known(10 * MS))],
            )],
        },
    );
    let each = part(
        &lines[13],
        ProjectedKind::ForEach {
            slot: SlotId(0),
            values: vec![
                PlanValue::Literal(hbs_schema::Value::Int(1)),
                PlanValue::Literal(hbs_schema::Value::Int(2)),
            ],
            parts: vec![action(
                &lines[15],
                "on",
                vec![window(
                    &lines[16],
                    None,
                    Length::Unknown(LengthUnknown::Slot(SlotId(0))),
                )],
            )],
        },
    );
    only(vec![
        power,
        step(&lines[8], "Loop", vec![repeated, each]),
        wait(&lines[18], 5 * S),
    ])
}

fn bounds(h: &mut Harness<StepsView>, selector: &'static str) -> (f32, f32) {
    let found =
        h.cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} not painted"));
    (f32::from(found.left()), f32::from(found.right()))
}

/// AC 1 (FR-UXA-14, FR-ALL-15, FR-GAP-20 (1)): the chosen card `Power` draws a lane for each of
/// its two windows on one axis (proportional, 3 s, with the hatched lead of the action's own
/// time): `within 3 s` starts in the lead at the sending and ends at 3 s; `within 200 ms .. 1 s`
/// has the dashed part before its start mark at 200 ms and its bar to 1 s. The places are the
/// snapshot's; the painted parts stand at the same shares of one track. The chips and the axis
/// words are painted. Before FX-LANE the card had only the text row `계획 · 상대 · … | D ━ T`
/// per window and no lane: `frame.lanes` and the lane parts did not exist.
#[gpui::test]
fn the_chosen_card_draws_its_windows_as_lanes_on_one_axis(cx: &mut TestAppContext) {
    let mut h = open(cx, LANES.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(&mut h, lanes_projection(lines));
    assert_eq!(h.frame(|view, cx| view.frame(cx).lanes), None);
    let on = lines[2].id;
    assert!(
        h.update(|view, window, cx| view.select_line(on, window, cx))
            .is_ok()
    );
    h.draw();
    let frame = h.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.card, Some(lines[1].id));
    let first_card = h.cx.debug_bounds("slot-card:0").unwrap();
    let next_card = h.cx.debug_bounds("slot-card:1").unwrap();
    assert_eq!(first_card.left(), next_card.left());
    assert_eq!(first_card.right(), next_card.right());
    assert!(h.cx.debug_bounds("slot-title:Power").is_some());
    assert!(h.cx.debug_bounds("text:2줄").is_some());
    assert!(
        h.cx.debug_bounds("slot-counts:expect 1 · wait 1 · within 2 · 동작 1")
            .is_some()
    );
    assert!(h.cx.debug_bounds("lane-start:slot-preview-0").is_some());
    let track = h.cx.debug_bounds("slot-role-track:0").unwrap();
    let action = h.cx.debug_bounds("role-action:0").unwrap();
    let first = h.cx.debug_bounds("role-window-end:0-0").unwrap();
    let second = h.cx.debug_bounds("role-window-end:0-1").unwrap();
    assert!(h.cx.debug_bounds("role-hold:0-0").is_some());
    assert!((action.left() - track.left()).abs() <= gpui::px(1.));
    assert!((first.right() - track.right()).abs() <= gpui::px(1.));
    assert!((second.right() - track.left() - track.size.width * 0.4333).abs() <= gpui::px(1.));
    assert!(h.cx.debug_bounds("text:main.on").is_some());
    assert!(h.cx.debug_bounds("text:3줄").is_some());
    assert!(
        h.cx.debug_bounds("text:계획 · 상대 · 기준 동작 지령 · 길이 모름(장비 동작)")
            .is_some()
    );
    assert!(!frame.visible.contains(&lines[10].id));
    let line_row = frame
        .rows
        .iter()
        .find(|r| r.label.as_deref() == Some("main.on"))
        .unwrap();
    assert_eq!(line_row.detail.as_deref(), Some("3줄"));
    let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let received = events.clone();
    let view = h.view.clone();
    let _sub = h.cx.update(|_, cx| {
        cx.subscribe(&view, move |_, e: &hbs_view_steps::GoToLine, _| {
            received.borrow_mut().push(e.0)
        })
    });
    let go = h.cx.debug_bounds("text:줄로 가기").unwrap();
    h.cx.simulate_click(go.center(), Modifiers::none());
    h.draw();
    assert_eq!(*events.borrow(), [on]);
    let Some(lanes) = frame.lanes else {
        panic!("the chosen card shows no lanes")
    };
    assert_eq!(lanes.card.line, lines[1].id);
    assert_eq!(
        lanes.caption.as_ref(),
        "창 레인 · 계획 · 상대 · 비례 축 · 기준 ━ 3 s · 빗금: 지령부터 응답까지, 모름(장비 동작)"
    );
    let drawn = lanes
        .lanes
        .iter()
        .map(|lane| {
            (
                lane.label.to_string(),
                lane.rounds.clone(),
                lane.drawn.clone(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        drawn,
        [
            (
                "main.on · within 3 s".to_owned(),
                None,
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
                None,
                LaneDrawn::Known {
                    // 1500 + 8500 * 0.2 / 3 and 1500 + 8500 / 3, rounded.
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
    assert_eq!(lanes.lanes[0].owner.map(|o| o.line), Some(lines[2].id));
    assert_eq!(lanes.lanes[1].source.line, lines[5].id);
    // The painted parts: one track, the second lane's start and end at the first lane's shares.
    let lead = bounds(&mut h, "lane-lead:steps-0");
    let bar = bounds(&mut h, "lane-bar:steps-0");
    let width = bar.1 - lead.0;
    assert!(width > 100., "{width}");
    let at = |share: f32| lead.0 + width * share;
    assert!((lead.1 - at(0.15)).abs() < 1.5, "{lead:?} {bar:?}");
    let before = bounds(&mut h, "lane-before:steps-1");
    let second = bounds(&mut h, "lane-bar:steps-1");
    assert!((before.0 - at(0.15)).abs() < 1.5, "{before:?}");
    assert!((second.0 - at(0.2067)).abs() < 1.5, "{second:?}");
    assert!((second.1 - at(0.4333)).abs() < 1.5, "{second:?}");
    assert!((bounds(&mut h, "lane-start:steps-1").0 - at(0.2067)).abs() < 1.5);
    assert!(h.cx.debug_bounds("lane-lead:steps-1").is_none());
    for words in ["text:기준 ━ 3 s", "text:200 ms ━ 1 s", "text:상대 · 3 s"] {
        assert!(h.cx.debug_bounds(words).is_some(), "{words}");
    }
    assert!(h.cx.debug_bounds("lane-label:steps-1").is_some());
    let font = hbs_ui::metrics::FontSize::new(14).unwrap();
    let label_size = gpui::px(hbs_ui::metrics::UiMetrics::new(font, font).ui_font_size());
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        h.appearance.update(&mut h.cx, |a, cx| {
            a.set_fonts(font, font, cx);
            a.set_language(lang, cx);
        });
        h.draw();
        // BB3-UI F6: the Timeline head is the plan's clock name with its capital and the span
        // (`hbs_plan::words::relative_length`), and the chosen card's head the plan's position
        // word, in both languages. Before, `relative · 3 s` in English.
        for words in [
            lang.label("text:Relative · 3 s", "text:상대 · 3 s"),
            lang.label("text:Plan", "text:계획"),
        ] {
            assert!(h.cx.debug_bounds(words).is_some(), "{words}");
        }
        let cards = h.cx.debug_bounds("slots-region-slots").unwrap();
        let timeline = h.cx.debug_bounds("slots-region-timeline").unwrap();
        let rows = h.cx.debug_bounds("slots-region-rows").unwrap();
        let detail = h.cx.debug_bounds("slots-region-details").unwrap();
        let place =
            h.cx.debug_bounds(lang.label("text:line 3", "text:3줄"))
                .expect("one localized source position");
        let go =
            h.cx.debug_bounds(lang.label("text:Go to line", "text:줄로 가기"))
                .expect("source navigation");
        assert!(detail.contains(&place.center()) && detail.contains(&go.center()));
        let count = events.borrow().len();
        h.cx.simulate_click(go.center(), Modifiers::none());
        h.draw();
        assert_eq!(&events.borrow()[count..], &[on]);
        assert!(cards.right() <= timeline.left() && timeline.right() <= detail.left());
        assert!(timeline.bottom() <= rows.top());
        for id in ["move-up-icon", "move-down-icon"] {
            assert!(h.cx.debug_bounds(id).is_some(), "{id}");
        }
        {
            let (id, en, ko) = ("author-card-label", "text:Edit structure", "text:구조 편집");
            let selector = lang.label(en, ko);
            let words = selector.strip_prefix("text:").unwrap();
            let b = h.cx.debug_bounds(selector).unwrap();
            let label = h.cx.debug_bounds(id).unwrap();
            let width = h.cx.update(|window, _| {
                window
                    .text_system()
                    .shape_line(
                        words.into(),
                        label_size,
                        &[gpui::TextRun {
                            len: words.len(),
                            font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            assert!(
                label.size.width + gpui::px(1.) >= width,
                "{words}: {label:?} vs {width:?}"
            );
            assert!(
                label.left() >= b.left()
                    && label.right() <= b.right()
                    && b.bottom() <= timeline.top()
            );
        }
    }
    h.update(|view, window, cx| view.select_line(lines[3].id, window, cx))
        .unwrap();
    h.draw();
    assert!(h.cx.debug_bounds("text:Lanes · 단계 1").is_some());
    assert!(
        h.cx.debug_bounds("text:빗금: 지령부터 응답까지, 모름(장비 동작)")
            .is_some()
    );
    h.finish();
}

/// AC 3 and the rounds: in the card `Loop` the window of `repeat 3` is a lane with its loop
/// (`반복 3 · 각 회차`), and the window whose length a `for each` name gives has no lane: its
/// row shows `모름(슬롯 0)` in the window's span with the window's source. Catches an unknown
/// length drawn as zero or as a default length, and a lane without the loop it is repeated in.
#[gpui::test]
fn a_length_the_plan_does_not_know_builds_no_lane_and_loops_are_named(cx: &mut TestAppContext) {
    let mut h = open(cx, LANES.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(&mut h, lanes_projection(lines));
    let off = lines[10].id;
    assert!(
        h.update(|view, window, cx| view.select_line(off, window, cx))
            .is_ok()
    );
    h.draw();
    let Some(lanes) = h.frame(|view, cx| view.frame(cx).lanes) else {
        panic!("the card Loop shows no lanes")
    };
    assert_eq!(lanes.card.line, lines[8].id);
    // Only the known lane sets the axis: 10 ms from the sending's lead.
    assert_eq!(
        lanes.caption.as_ref(),
        "창 레인 · 계획 · 상대 · 비례 축 · 기준 ━ 10 ms · 빗금: 지령부터 응답까지, 모름(장비 동작)"
    );
    assert_eq!(lanes.lanes.len(), 2);
    assert_eq!(lanes.lanes[0].rounds.as_deref(), Some("반복 3 · 각 회차"));
    assert_eq!(
        lanes.lanes[0].drawn,
        LaneDrawn::Known {
            shape: LaneShape {
                origin: 1_500,
                start: 0,
                end: 10_000,
                lead: true
            },
            chip: "기준 ━ 10 ms".into()
        }
    );
    assert_eq!(lanes.lanes[1].label.as_ref(), "main.on · within $t");
    assert_eq!(
        lanes.lanes[1].rounds.as_deref(),
        Some("반복 값 2개 · 각 회차")
    );
    assert_eq!(
        lanes.lanes[1].drawn,
        LaneDrawn::Unknown {
            words: "기준 ━ 모름(슬롯 0)".into()
        }
    );
    for words in [
        "text:기준 ━ 모름(슬롯 0)",
        "text:반복 3 · 각 회차",
        "text:반복 값 2개 · 각 회차",
    ] {
        assert!(h.cx.debug_bounds(words).is_some(), "{words}");
    }
    assert!(h.cx.debug_bounds("lane-bar:steps-0").is_some());
    for part in ["bar", "start", "lead", "before"] {
        let selector = format!("lane-{part}:steps-1");
        assert!(
            h.cx.debug_bounds(Box::leak(selector.into_boxed_str()))
                .is_none(),
            "{part}"
        );
    }
    // A card without a window has no lane pane.
    let plain = lines[18].id;
    assert!(
        h.update(|view, window, cx| view.select_line(plain, window, cx))
            .is_ok()
    );
    h.draw();
    let frame = h.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.card, Some(plain));
    assert!(frame.lanes.is_none());
    assert!(h.cx.debug_bounds("steps-lanes").is_none());
    assert!(h.cx.debug_bounds("text:순서 · 시간 창 없음").is_some());
    h.finish();
}

/// One step with a role a `uses` line types, an action and a window of 3 s and 200 ms .. 1 s
/// under it.
const TYPED: &str = "uses supply main\ntest Typed\n  step Power\n    main.on\n      within 3 s\n        expect main.voltage in 11 V .. 13 V\n      within 200 ms .. 1 s\n        expect main.current in 0.1 A .. 0.5 A\n  step Off\n    main.off\n";

fn typed_projection(lines: &[Line]) -> hbs_plan::Projection {
    let mut first = window(&lines[4], None, known(3 * S));
    first.marks.push(hbs_plan::ProjectedMark {
        source: source(&lines[5]),
        step: wait(&lines[5], 0).step,
        mode: hbs_plan::MarkMode::Expect { hold: None },
    });
    only(vec![
        step(
            &lines[2],
            "Power",
            vec![action(
                &lines[3],
                "on",
                vec![first, window(&lines[6], Some(known(200 * MS)), known(S))],
            )],
        ),
        step(&lines[8], "Off", vec![action(&lines[9], "off", vec![])]),
    ])
}

/// R3 of package FU3-PLAN (UIX owner check 2), closed in the kit by package FU3-KIT K3: the
/// role name and the device word under it (`supply` under the last role) are kit labels whose
/// stacked line box (`STACKED_LABEL_LINE_HEIGHT`, the mock's `.tl-lane .rn`) holds their glyphs
/// (the kit's ink test), and both boxes stand inside the role's lane row (the mock's
/// `.tl-lane`, 2.4 rem) and the role list at every size. Before, the word's one-em box ended at
/// the list's bottom and cut the tails of p and y; with the kit's 1.4 em boxes the two lines did
/// not fit the 2 rem row. The role name is the code font at the mock's label size `--lbl` (the
/// body size, judgment J80 2): catches the name at the content font size, as before package
/// FU3-FIX-B.
#[gpui::test]
fn the_device_word_under_the_last_role_keeps_its_descenders(cx: &mut TestAppContext) {
    let mut h = open(cx, TYPED.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(&mut h, typed_projection(lines));
    let on = lines[3].id;
    assert!(
        h.update(|view, window, cx| view.select_line(on, window, cx))
            .is_ok()
    );
    for (ui, content) in [(14, 15), (18, 19), (12, 12)] {
        let fonts = (
            hbs_ui::metrics::FontSize::new(ui).unwrap(),
            hbs_ui::metrics::FontSize::new(content).unwrap(),
        );
        h.appearance
            .update(&mut h.cx, |a, cx| a.set_fonts(fonts.0, fonts.1, cx));
        h.draw();
        let metrics = hbs_ui::metrics::UiMetrics::new(fonts.0, fonts.1);
        let list = h.cx.debug_bounds("steps-roles").expect("the role list");
        let word = h.cx.debug_bounds("text:supply").expect("the device word");
        let name = h.cx.debug_bounds("text:main").expect("the role name");
        let stacked = hbs_ui::metrics::STACKED_LABEL_LINE_HEIGHT;
        let half = gpui::px(0.5);
        assert!(
            (word.size.height - gpui::px(metrics.secondary_size() * stacked)).abs() <= half,
            "UI {ui}: the line box of `supply` is {:?}",
            word.size.height
        );
        assert!(
            (name.size.height - gpui::px(metrics.body_size() * stacked)).abs() <= half,
            "UI {ui}: the line box of `main` is {:?}, not the label size's",
            name.size.height
        );
        // The last role's lane row: the list's last row of the mock's height.
        let row = gpui::px(metrics.lane_row_height());
        let row_top = list.bottom() - row;
        assert!(
            name.top() + half >= row_top && word.bottom() <= list.bottom() + half,
            "UI {ui}: `main` {name:?} and `supply` {word:?} leave their row {row_top:?}..{:?}",
            list.bottom()
        );
        assert!(name.bottom() <= word.top() + half);
    }
    h.finish();
}

/// Package FU3-KIT K4 (FU3-PLAN request 4, UIX owner check 3): the Rows of a slot are the
/// confirmed mock's `.srow2`, 1.9 rem (26.6 DIP at UI 14), at every UI size. Before, they were
/// the kit tree's 1.6 rem (22.4 DIP at UI 14). Catches the Rows back at the tree row height.
#[gpui::test]
fn the_rows_of_a_slot_are_the_mock_s_row_height(cx: &mut TestAppContext) {
    let mut h = open(cx, TYPED.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(&mut h, typed_projection(lines));
    let on = lines[3].id;
    assert!(
        h.update(|view, window, cx| view.select_line(on, window, cx))
            .is_ok()
    );
    for (ui, content) in [(14, 15), (18, 19), (12, 12)] {
        let fonts = (
            hbs_ui::metrics::FontSize::new(ui).unwrap(),
            hbs_ui::metrics::FontSize::new(content).unwrap(),
        );
        h.appearance
            .update(&mut h.cx, |a, cx| a.set_fonts(fonts.0, fonts.1, cx));
        h.draw();
        let rows = h.frame(|view, cx| view.frame(cx).rows);
        assert!(rows.len() >= 3, "UI {ui}: {} rows", rows.len());
        let expected =
            gpui::px(hbs_ui::metrics::UiMetrics::new(fonts.0, fonts.1).slot_row_height());
        for row in rows.iter() {
            assert!(
                (row.bounds.size.height - expected).abs() <= gpui::px(0.5),
                "UI {ui}: row {} is {:?}, not {expected:?}",
                row.index,
                row.bounds.size.height
            );
        }
    }
    h.finish();
}

/// P3 of package FU3-PLAN: the Details of a window under an action says that its end counts
/// from the response, that the time from the command to the response is not known to the plan,
/// and, with a delay, from where to where; the diagram's window mark has the same words
/// (`hbs_plan::words::window`). Before, the line read `길이 3 s (동작 지령부터 응답까지)`.
#[gpui::test]
fn the_details_of_a_window_under_an_action_say_where_its_end_counts_from(cx: &mut TestAppContext) {
    let mut h = open(cx, TYPED.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(&mut h, typed_projection(lines));
    for (line, korean, english) in [
        (
            4,
            "계획 · 상대 · 기준 동작 지령 · 응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)",
            "Plan · Relative · Anchor Action command · Until 3 s after the response · Command to response, Unknown (device action)",
        ),
        (
            6,
            "계획 · 상대 · 기준 동작 지령 · 응답 뒤 200 ms부터 1 s까지 · 지령부터 응답까지, 모름(장비 동작)",
            "Plan · Relative · Anchor Action command · From 200 ms to 1 s after the response · Command to response, Unknown (device action)",
        ),
    ] {
        let id = lines[line].id;
        assert!(
            h.update(|view, window, cx| view.select_line(id, window, cx))
                .is_ok()
        );
        for (lang, words) in [
            (hbs_ui::UiLanguage::Korean, korean),
            (hbs_ui::UiLanguage::English, english),
        ] {
            h.appearance
                .update(&mut h.cx, |a, cx| a.set_language(lang, cx));
            h.draw();
            let selector = Box::leak(format!("text:{words}").into_boxed_str());
            assert!(h.cx.debug_bounds(selector).is_some(), "{words}");
        }
    }
    h.finish();
}

/// J87 (B-F2 of the independent review of FU3, `ux.md` 3 「계획 구간의 기준」): at +4 in English a
/// narrow Details column ends the chunk `Unknown (device action)` of the Plan line in an
/// ellipsis, and the line's whole words, the state and its reason whole, are the tooltip of the
/// line. Before, no tooltip had them (`uc05-steps-en-dark-zoom+4.png`: `Unknown (device act…`).
#[gpui::test]
fn a_cut_plan_chunk_keeps_the_whole_line_in_its_tooltip(cx: &mut TestAppContext) {
    use gpui::{Modifiers, px, size};
    let mut h = open(cx, TYPED.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(&mut h, typed_projection(lines));
    h.appearance.update(&mut h.cx, |a, cx| {
        a.set_language(hbs_ui::UiLanguage::English, cx);
        a.set_fonts(
            hbs_ui::metrics::FontSize::new(18).unwrap(),
            hbs_ui::metrics::FontSize::new(19).unwrap(),
            cx,
        );
    });
    h.cx.simulate_resize(size(px(760.), px(700.)));
    let id = lines[4].id;
    assert!(
        h.update(|view, window, cx| view.select_line(id, window, cx))
            .is_ok()
    );
    h.draw();
    let words = "Plan · Relative · Anchor Action command · Until 3 s after the response · Command to response, Unknown (device action)";
    let selector: &'static str = Box::leak(format!("text:{words}").into_boxed_str());
    // The Details' value; the rail's card has the same chunk.
    let line = h.cx.debug_bounds(selector).expect("the Plan line");
    let whole = h.cx.update(|window, _| {
        let size = px(18. * 0.875);
        window
            .text_system()
            .shape_line(
                "Unknown (device action)".into(),
                size,
                &[gpui::TextRun {
                    len: "Unknown (device action)".len(),
                    font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                    ..Default::default()
                }],
                None,
            )
            .width
    });
    // The chunk is one piece wider than the column: it ends in an ellipsis.
    assert!(
        line.size.width + px(1.) < whole,
        "the column {line:?} holds the chunk of {whole:?}"
    );
    assert!(h.cx.debug_bounds("tooltip").is_none());
    // The value's last row, where the cut chunk stands.
    let point = gpui::point(line.left() + px(10.), line.bottom() - px(6.));
    h.cx.simulate_mouse_move(point, None, Modifiers::none());
    h.draw();
    h.cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    h.draw();
    let tooltip = h.cx.debug_bounds("tooltip").expect("the line's tooltip");
    let shown = h.cx.debug_bounds(selector).expect("the tooltip's words");
    assert!(
        tooltip.contains(&shown.center()) && shown != line,
        "{tooltip:?} does not hold the whole line {shown:?}"
    );
    h.finish();
}

/// P5 of package FU3-PLAN (UIX owner check 3, 견본 6판 `.slots3 .list`): two cards of the rail
/// stand 8 DIP apart. Before, 3 DIP.
#[gpui::test]
fn the_cards_of_the_rail_stand_eight_dip_apart(cx: &mut TestAppContext) {
    let mut h = open(cx, TYPED.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(&mut h, typed_projection(lines));
    h.draw();
    let first = h.cx.debug_bounds("slot-card:0").expect("the first card");
    let next = h.cx.debug_bounds("slot-card:1").expect("the next card");
    let gap = next.top() - first.bottom();
    assert!((gap - gpui::px(8.)).abs() < gpui::px(0.5), "{gap:?}");
    h.finish();
}

/// P5 of package FU3-PLAN (UIX owner check 3, 견본 6판 `.mk.waitc`): a card that waits for a
/// condition up to a known limit shows the wait's dashed box in its preview; a card with a window
/// keeps its lane and a card with neither its dotted line. Before, the waiting card was a dotted
/// line like a card without any length.
#[gpui::test]
fn a_waiting_card_shows_the_dashed_box_of_its_limit(cx: &mut TestAppContext) {
    let text = "uses supply main\ntest Wait\n  wait until main.voltage > 1 V timeout 5 s\n  step Power\n    main.on\n      within 3 s\n        expect main.voltage in 11 V .. 13 V\n  wait 1 s\n";
    let mut h = open(cx, text.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(
        &mut h,
        only(vec![
            part(
                &lines[2],
                ProjectedKind::WaitUntil {
                    length: Length::Unknown(LengthUnknown::Until),
                    timeout: known(5 * S),
                },
            ),
            step(
                &lines[3],
                "Power",
                vec![action(
                    &lines[4],
                    "on",
                    vec![window(&lines[5], None, known(3 * S))],
                )],
            ),
            wait(&lines[7], S),
        ]),
    );
    h.draw();
    assert!(h.cx.debug_bounds("slot-preview-wait:0").is_some());
    assert!(h.cx.debug_bounds("slot-preview-wait:1").is_none());
    assert!(h.cx.debug_bounds("slot-preview-wait:2").is_none());
    assert!(h.cx.debug_bounds("lane-start:slot-preview-1").is_some());
    h.finish();
}

/// BB3-UI F10 (whether the dashed box's condition, which looks the lanes up by line only, reaches
/// a card of another file): a card a call brought in from another file (file 1, whose line ids
/// count from 1 as this file's do) that waits up to a known limit, with the line id of this
/// file's card with a window, is not drawn in the rail (the rail draws this file's cards), so
/// neither its box nor a lane of this file is drawn for it; this file's card keeps its lane and
/// draws no box. Catches a rail that starts drawing another file's cards, where the condition
/// would then give such a card this file's lane state.
#[gpui::test]
fn a_card_of_another_file_is_not_in_the_rail_and_takes_no_lane(cx: &mut TestAppContext) {
    let text = "uses supply main\ntest Wait\n  wait until main.voltage > 1 V timeout 5 s\n  step Power\n    main.on\n      within 3 s\n        expect main.voltage in 11 V .. 13 V\n";
    let mut h = open(cx, text.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    let mut other = part(
        &lines[3],
        ProjectedKind::WaitUntil {
            length: Length::Unknown(LengthUnknown::Until),
            timeout: known(5 * S),
        },
    );
    other.source.file = 1;
    publish(
        &mut h,
        only(vec![
            other,
            step(
                &lines[3],
                "Power",
                vec![action(
                    &lines[4],
                    "on",
                    vec![window(&lines[5], None, known(3 * S))],
                )],
            ),
        ]),
    );
    h.draw();
    let cards = h.frame(|view, cx| view.frame(cx).cards.clone());
    assert_eq!(cards.len(), 2);
    assert_eq!((cards[0].source.file, cards[1].source.file), (1, 0));
    assert_eq!(cards[0].source.line, cards[1].source.line);
    assert!(
        h.cx.debug_bounds("slot-card:0").is_none(),
        "another file's card"
    );
    assert!(h.cx.debug_bounds("slot-preview-wait:0").is_none());
    assert!(h.cx.debug_bounds("lane-start:slot-preview-0").is_none());
    assert!(h.cx.debug_bounds("slot-card:1").is_some());
    assert!(h.cx.debug_bounds("slot-preview-wait:1").is_none());
    assert!(h.cx.debug_bounds("lane-start:slot-preview-1").is_some());
    h.finish();
}

/// The lane pane is a virtual list: a card with 2000 windows builds a bounded number of lane
/// rows, and a lane row chosen in it makes its window line the shared selection. Catches a pane
/// that builds every lane of the card in one frame.
#[gpui::test]
fn the_lane_pane_builds_only_its_visible_rows(cx: &mut TestAppContext) {
    let text = format!(
        "test Many\n  step Wide\n    main.on\n{}",
        "      within 1 s\n".repeat(2_000)
    );
    let mut h = open(cx, text.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    let windows = lines[3..2_003]
        .iter()
        .map(|line| window(line, None, known(S)))
        .collect();
    publish(
        &mut h,
        only(vec![step(
            &lines[1],
            "Wide",
            vec![action(&lines[2], "on", windows)],
        )]),
    );
    let head = lines[1].id;
    assert!(
        h.update(|view, window, cx| view.select_line(head, window, cx))
            .is_ok()
    );
    h.draw();
    let frame = h.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.lanes.map(|lanes| lanes.lanes.len()), Some(2_000));
    // BB3-UI F1 (`ux.md` 4, J57): more lanes than the pane's five rows scroll with the kit's
    // bar; the one role fits its rows and shows none. Before, the pane scrolled without one.
    let [lane_bar, role_bar] = h.frame(|view, cx| view.list_scrollbars(cx));
    assert!(
        lane_bar.is_some_and(|bar| bar.content > bar.viewport),
        "{lane_bar:?}"
    );
    assert!(role_bar.is_none(), "{role_bar:?}");
    // All two thousand windows finish at exactly the same place on this role.
    assert!(h.cx.debug_bounds("role-window-end:0-0").is_some());
    assert!(h.cx.debug_bounds("role-window-end:0-1").is_none());
    assert!(
        (1..20).contains(&frame.lane_rows_built),
        "{}",
        frame.lane_rows_built
    );
    let Some(row) = h.cx.debug_bounds("lane-label:steps-1") else {
        panic!("the second lane row is not painted")
    };
    h.cx.simulate_click(row.center(), Modifiers::none());
    h.draw();
    let shared = h.cx.update(|_, cx| {
        h.services
            .navigator
            .read(cx)
            .selection()
            .map(|selection| selection.line)
    });
    assert_eq!(shared, Some(lines[4].id));
    assert_eq!(h.frame(|view, cx| view.frame(cx).card), Some(head));
    h.finish();
}

/// AC 4 (FR-GAP-20 (2)): after a move that changes the owner of a comment, the report names the
/// line and a button goes to it: it makes that line (the comment, line 4 of the moved text) the
/// shared selection, which the source follows. The analysis of the moved text keeps the report;
/// the next edit (an undo) ends it. Before FX-LANE the report was a count or numbers without a
/// way to go, and the analysis of the moved text ended it at once.
#[gpui::test]
fn the_report_of_a_move_goes_to_each_line_whose_owner_changed(cx: &mut TestAppContext) {
    let original = "test Sweep\n  repeat 2\n    wait 1 s\n\t\t# remains\n    step Check\n      wait 2 s\n\t\twait 3 s\n  wait 4 s\n";
    let mut h = open(cx, original.as_bytes());
    let before = h.snapshot();
    let lines = before.text.lines();
    publish(&mut h, super::moves::sweep(lines, 7));
    assert!(
        h.update(|view, window, cx| view.move_card(lines[4].id, MoveDirection::Down, window, cx))
            .is_ok()
    );
    // The edit, then the analysis of the moved text.
    h.draw();
    let moved = h.snapshot();
    assert_ne!(moved.revision, before.revision);
    let frame = h.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.key.map(|key| key.revision), Some(moved.revision));
    assert_eq!(frame.reparented.as_ref(), &[lines[3].id]);
    assert_eq!(frame.reparented_lines.as_ref(), &[4]);
    assert_eq!(frame.reparented_at.as_ref(), &[moved.text.lines()[3].id]);
    assert!(
        h.cx.debug_bounds("status:triangle-alert.svg:소속 바뀜: 4줄")
            .is_some()
    );
    let Some(go) = h.cx.debug_bounds("text:4줄로 가기") else {
        panic!("no button goes to line 4")
    };
    h.cx.simulate_click(go.center(), Modifiers::none());
    h.draw();
    let comment = moved.text.lines()[3].id;
    let shared =
        h.cx.update(|_, cx| h.services.navigator.read(cx).selection());
    assert_eq!(shared.map(|selection| selection.line), Some(comment));
    assert_eq!(
        h.frame(|view, cx| view.frame(cx).highlighted),
        Some(comment)
    );
    let documents = h.services.documents.clone();
    let id = h.id;
    assert!(
        documents
            .update(&mut h.cx, |documents, cx| documents.undo(id, cx))
            .is_ok()
    );
    h.draw();
    let frame = h.frame(|view, cx| view.frame(cx));
    assert!(frame.reparented.is_empty() && frame.reparented_at.is_empty());
    assert!(h.cx.debug_bounds("text:4줄로 가기").is_none());
    h.finish();
}
