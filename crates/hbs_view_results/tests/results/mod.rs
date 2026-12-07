#![cfg(test)]

use gpui::{Focusable, TestAppContext, VisualTestContext};
use hbs_record::{RefusalStage, Refused};
use hbs_runs::{RecordedDetails, RunResults, StoredText, fixtures};
use hbs_schema::{Source, Verdict};
use hbs_text::{ByteRange, Patch, TextDocument};
use hbs_view_results::{LinkState, ResultsEvent, ResultsView};
use hbs_workspace::EditMerge;
mod bb_fg;
mod calc_g;
mod fx_ask2;
mod fx_clean;
mod fx_meas2;
mod fx_mrg2;
mod fx_res;
mod fx_ui2;
mod fx_ui2b;
mod fx_ui2c;
mod fx_ui2d;
mod fx_ui2e;
mod fx_ui3;
mod language_change;
mod navigation;
mod painted_failures;
mod slot_g;
mod started_by;
mod suite_g;
mod uxr_run2;
mod uxr_w3k;
use navigation::Probe;
use std::{cell::RefCell, fs, path::Path, rc::Rc, sync::Arc};

fn draw(v: &mut VisualTestContext) {
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    v.run_until_parked();
}
fn show(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>, record: RunResults) {
    v.update(|w, cx| {
        view.update(cx, |r, cx| {
            r.show(Path::new("C:/example/run").into(), Arc::new(record), w, cx)
        })
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        v.update(|_, cx| view
            .read(cx)
            .frame()
            .message
            .unwrap_or_else(|| panic!("record search was not announced"))
            .to_string()),
        "찾는 중"
    );
    draw(v);
}
#[gpui::test]
fn recorded_evidence_channels_history_and_actual_stage_survive_presentation(
    cx: &mut TestAppContext,
) {
    let (mut visual, view, services) = crate::support::open(cx);
    let mut history = fixtures::history();
    let hbs_runs::HistoryState::Ready(entries) = &mut history.history else {
        panic!("ready hand history required");
    };
    let mut entries_with_bench = entries.to_vec();
    let mut bench = entries[0].clone();
    bench.folder = Path::new("C:/example/records/20260103T000000Z-example").into();
    bench.started_utc = Some("20260103T000000Z".into());
    bench.target = Some(Source::Bench);
    bench.source = Some(Source::Bench);
    let mut refused = bench.clone();
    refused.started_utc = Some("20260104T000000Z".into());
    refused.folder = Path::new("C:/example/records/20260104T000000Z-example").into();
    refused.refusal = Some(RefusalStage::Preflight);
    entries_with_bench.extend([bench, refused]);
    *entries = entries_with_bench.into();
    let expected_history = history.history.clone();
    visual.update(|_, cx| {
        services
            .runs()
            .update(cx, |s, cx| fixtures::publish(s, history, cx));
    });
    let pass = fixtures::pass_results();
    let expected = pass.verdicts().to_vec();
    let ends = pass.end_states().to_vec();
    show(&mut visual, &view, pass);
    let frame = visual.update(|_, cx| view.read(cx).frame());
    assert_eq!(frame.history, Some(expected_history));
    for (index, prefix) in [
        (
            1,
            "기록 · 20260102T000000Z UTC · 알 수 없음 · 알 수 없음 · ",
        ),
        (
            2,
            "기록 · 20260103T000000Z UTC · 벤치 실행 · 벤치 드라이버 · ",
        ),
        (
            3,
            "기록 · 20260104T000000Z UTC · 사전 점검 · 벤치 드라이버 · ",
        ),
    ] {
        let row = &frame.history_rows[index];
        assert!(
            visual
                .update(|_, cx| view.read(cx).history_tooltip(index))
                .is_some_and(|s| s.starts_with(prefix))
        );
        assert_eq!(row.icon, None);
    }
    let history = frame.history_rows.first().expect("history row was painted");
    assert_eq!(
        history.label.as_deref(),
        // Package UXR-RUN (contract change UXR-C2, `ux.md` 7): the date, and the test file the
        // hand record's header names as written (`*`).
        Some("2026-01-01 00:00 UTC · * · 시뮬레이션 · board_a")
    );
    assert!(
        visual
            .update(|_, cx| view.read(cx).history_tooltip(0))
            .unwrap()
            .starts_with("기록 · 20260101T000000Z UTC · 시뮬레이션 실행 · 시뮬레이션 · ")
    );
    assert_eq!(history.icon, None);
    let test = frame
        .visible_rows
        .iter()
        .find(|r| {
            r.label.as_deref() == Some("시뮬레이션 실행 · 통과 · Power on draws nominal current")
        })
        .expect("painted verdict row with stage and title");
    assert_eq!(test.icon, Some(hbs_ui::icons::Icon::Success));
    let shown = frame.shown.unwrap();
    assert_eq!(shown.source, Some("시뮬레이션"));
    assert!(shown.rows.iter().all(|r| r.stage == "시뮬레이션 실행"));
    assert_eq!(
        shown
            .rows
            .iter()
            .flat_map(|r| r.evidence.iter())
            .cloned()
            .collect::<Vec<_>>(),
        expected
    );
    assert!(expected.iter().any(|e| e.source == Source::Simulated
        && e.judgement.value.is_some()
        && e.judgement.origin.is_some()));
    for (row, source) in shown.channels.iter().zip(&ends) {
        assert_eq!(row.channel.as_ref(), source.channel.channel);
        assert_eq!(row.state, source.channel.state);
        assert_eq!(row.reason, source.channel.reason);
    }
    assert_eq!(shown.channels.len(), ends.len());
    for (stage, word, target, source) in [
        (
            RefusalStage::StaticCheck,
            "정적 검사",
            Source::Simulated,
            "시뮬레이션",
        ),
        (
            RefusalStage::Preflight,
            "사전 점검",
            Source::Bench,
            "벤치 드라이버",
        ),
    ] {
        let p = fixtures::pass_results();
        let mut base = hbs_record::fixtures::result_limit_static();
        base.complete = false;
        base.source = target;
        let mut header = p.header().clone();
        header.target = target;
        let r = RunResults::new(
            Arc::new(header),
            Arc::new(base),
            RecordedDetails {
                refusal: Some(Arc::new(Refused {
                    session: None,
                    stage,
                    diagnostics: vec![],
                    preflight: vec![],
                })),
                ..RecordedDetails::default()
            },
            Arc::from([]),
            Arc::from([]),
        );
        show(&mut visual, &view, r);
        let shown = visual.update(|_, cx| view.read(cx).frame().shown.unwrap());
        let frame = visual.update(|_, cx| view.read(cx).frame());
        assert!(
            frame
                .visible_rows
                .iter()
                .any(|row| row.label.as_deref() == Some("기록 미완")
                    && row.icon == Some(hbs_ui::icons::Icon::Warning))
        );
        assert_eq!(shown.refusal, Some(stage));
        assert!(shown.rows.is_empty());
        assert_eq!(shown.stage, word);
        assert_eq!(shown.source, Some(source));
        assert!(shown.notices.iter().any(|s| s.as_ref() == "기록 미완"));
    }
}
fn with_input(path: &Path, old: &str) -> RunResults {
    let p = fixtures::pass_results();
    let step = &p.result().tests[0].step;
    let mut h = p.header().clone();
    let file = h
        .inputs
        .iter_mut()
        .find(|i| i.input == step.input)
        .unwrap_or_else(|| panic!("hand record does not declare its test input"));
    file.path = path.to_string_lossy().into_owned();
    let old = TextDocument::parse(old.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    RunResults::new(
        Arc::new(h),
        Arc::new(p.result().clone()),
        RecordedDetails::default(),
        Arc::from([]),
        Arc::from([StoredText {
            digest: step.input.clone(),
            text: Ok(Arc::new(old)),
        }]),
    )
}
#[gpui::test]
fn open_compare_follow_edit_delete_and_limit_keep_korean_crlf_identity(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-links");
    let path = root.join("한글.hbt");
    let old = "제목\r\n준비\r\n한글 검사\r\n끝\r\n";
    fs::write(&path, old).unwrap();
    let (mut v, view, svc) = crate::support::open(cx);
    let probe = Probe::new(svc.navigator(), &mut v);
    let notices = Rc::new(RefCell::new(Vec::new()));
    let ns = notices.clone();
    let doc = svc.documents();
    let keep = v.update(|_, cx| {
        cx.subscribe(&view, move |_, event: &ResultsEvent, _| {
            let ResultsEvent::Notice(s) = event;
            ns.borrow_mut().push(s.korean.clone());
        })
    });
    show(&mut v, &view, with_input(&path, old));
    let head = |v: &mut VisualTestContext| {
        v.update(|_, cx| view.read(cx).frame().shown.unwrap().rows[0].link.clone())
    };
    assert_eq!(head(&mut v), LinkState::NotOpen);
    assert!(v.update(|_, cx| {
        view.read(cx)
            .frame()
            .visible_rows
            .iter()
            .any(|r| r.detail.as_deref() == Some("3줄"))
    }));
    let first = v.update(|_, cx| {
        view.read(cx)
            .frame()
            .visible_rows
            .iter()
            .find(|r| r.detail.as_deref() == Some("3줄"))
            .unwrap()
            .index
    });
    let enter = |v: &mut VisualTestContext| {
        v.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
        v.simulate_keystrokes("home");
        for _ in 0..first {
            v.simulate_keystrokes("down");
        }
        v.simulate_keystrokes("enter");
        v.run_until_parked();
    };
    enter(&mut v);
    assert_eq!(probe.requests.borrow().len(), 1);
    let request = probe.requests.borrow()[0].clone();
    assert_eq!(request.path.as_ref(), path.as_path());
    assert_eq!(request.recorded.as_bytes(), old.as_bytes());
    assert_eq!(request.line, 3);
    v.update(|_, cx| doc.update(cx, |d, cx| d.open(&path, cx)))
        .unwrap();
    draw(&mut v);
    let LinkState::Same(id) = head(&mut v) else {
        panic!("same line not linked")
    };
    let editor = v.update(|_, cx| doc.read(cx).ids()[0]);
    probe.answer(request.number, Ok((editor, id)), &mut v);
    draw(&mut v);
    assert_eq!(probe.requests.borrow().len(), 1);
    let replace = |v: &mut VisualTestContext, text: &str| {
        v.update(|_, cx| {
            doc.update(cx, |d, cx| {
                let s = d.snapshot(d.ids()[0]).unwrap();
                d.edit(
                    s.id,
                    s.revision,
                    &[Patch {
                        range: ByteRange {
                            start: 0,
                            end: s.text.as_bytes().len(),
                        },
                        text: text.into(),
                    }],
                    EditMerge::NewStep,
                    cx,
                )
            })
        })
        .unwrap();
        draw(v);
    };
    replace(&mut v, &format!("새 줄\r\n{old}"));
    let LinkState::Moved(moved) = head(&mut v) else {
        panic!("moved line not linked")
    };
    enter(&mut v);
    assert_eq!(probe.requests.borrow().len(), 2);
    let second = probe.requests.borrow()[1].clone();
    assert_eq!(second.line, request.line);
    assert_eq!(second.recorded.as_bytes(), old.as_bytes());
    assert_ne!(second.number, request.number);
    probe.answer(second.number, Ok((editor, moved)), &mut v);
    draw(&mut v);
    replace(&mut v, "제목\r\n준비\r\n끝\r\n");
    assert_eq!(head(&mut v), LinkState::Gone);
    let before = probe.requests.borrow().len();
    v.update(|w, cx| view.update(cx, |r, cx| r.go_to(0, w, cx)))
        .unwrap();
    assert_eq!(probe.requests.borrow().len(), before);
    assert_eq!(notices.borrow().last().unwrap(), "사라짐");
    replace(&mut v, &"다름\n".repeat(2050));
    show(&mut v, &view, with_input(&path, &"옛줄\n".repeat(2050)));
    assert!(matches!(head(&mut v), LinkState::Limit(_)));
    enter(&mut v);
    assert_eq!(notices.borrow().last().unwrap(), "쓸 수 없음(비교 한도)");
    assert_eq!(probe.requests.borrow().len(), before);
    assert_eq!(probe.ordinary.get(), 0);
    drop(keep);
    fs::remove_dir_all(root).unwrap();
}

#[gpui::test]
fn opening_an_earlier_result_link_does_not_undo_the_users_later_navigation(
    cx: &mut TestAppContext,
) {
    use hbs_record::{EventBody, fixtures as hand};
    let root = hbs_testkit::scratch_dir("results-link-order");
    let paths = [root.join("a.hbt"), root.join("b.hbt")];
    let text: String = (1..=16).map(|i| format!("줄 {i}\n")).collect();
    let bytes = Arc::new(TextDocument::parse(text.as_bytes()).unwrap());
    let EventBody::Header(mut header) = hand::events_pair().remove(0).body else {
        panic!("pair must start with its header")
    };
    let pair = hand::result_pair();
    let mut stored = Vec::new();
    for (test, path) in pair.tests.iter().zip(&paths) {
        let digest = &test.step.input;
        fs::write(path, text.as_bytes()).unwrap();
        header
            .inputs
            .iter_mut()
            .find(|input| &input.input == digest)
            .unwrap()
            .path = path.to_string_lossy().into_owned();
        stored.push(StoredText {
            digest: digest.clone(),
            text: Ok(bytes.clone()),
        });
    }
    let (mut v, view, svc) = crate::support::open(cx);
    let docs = svc.documents();
    let probe = Probe::new(svc.navigator(), &mut v);
    v.update(|_, cx| docs.update(cx, |d, cx| d.open(&paths[1], cx)))
        .unwrap();
    draw(&mut v);
    let first = pair.tests[0].step.clone();
    let second = pair.tests[1].step.clone();
    let record = RunResults::new(
        Arc::new(header),
        Arc::new(pair),
        RecordedDetails::default(),
        Arc::from([]),
        stored.into(),
    );
    show(&mut v, &view, record);
    let target = v.update(|w, cx| {
        view.update(cx, |r, cx| {
            let shown = r.frame().shown.unwrap();
            let a = shown.rows.iter().position(|row| row.step == first).unwrap();
            let b = shown
                .rows
                .iter()
                .position(|row| row.step == second)
                .unwrap();
            assert_eq!(shown.rows[a].link, LinkState::NotOpen);
            let LinkState::Same(line) = shown.rows[b].link else {
                panic!("the current file must already have a matching line")
            };
            r.go_to(a, w, cx).unwrap();
            r.go_to(b, w, cx).unwrap();
            line
        })
    });
    let calls = probe.requests.borrow().clone();
    assert_eq!(calls.len(), 2);
    for (request, path) in calls.iter().zip(&paths) {
        assert_eq!(request.path.as_ref(), path.as_path());
        assert_eq!(request.line, 10);
        assert_eq!(request.recorded.as_bytes(), text.as_bytes());
    }
    assert_ne!(calls[0].number, calls[1].number);
    let editor = v.update(|_, cx| docs.read(cx).ids()[0]);
    probe.answer(calls[1].number, Ok((editor, target)), &mut v);
    v.update(|_, cx| docs.update(cx, |d, cx| d.open(&paths[0], cx)))
        .unwrap();
    draw(&mut v);
    probe.answer(
        calls[0].number,
        Err(navigation::refused(
            "An earlier navigation failed",
            "앞선 탐색의 실패",
        )),
        &mut v,
    );
    draw(&mut v);
    assert!(v.update(|_, cx| view.read(cx).frame().message.is_none()));
    assert_eq!(probe.requests.borrow().len(), 2);
    assert_eq!(probe.ordinary.get(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[gpui::test]
fn many_results_are_virtual_and_unjudged_reasons_survive(cx: &mut TestAppContext) {
    let (mut v, view, _) = crate::support::open(cx);
    let pass = fixtures::pass_results();
    let mut folded = pass.result().clone();
    let t = &mut folded.tests[0];
    let mut line = t.lines[0].clone();
    line.verdict = Verdict::Inconclusive(hbs_schema::InconclusiveReason::NoSample);
    t.lines = vec![line; 10_000];
    t.verdict = Verdict::Skipped(hbs_schema::SkipReason::NotApplicable);
    t.scopes.clear();
    let many = RunResults::new(
        Arc::new(pass.header().clone()),
        Arc::new(folded),
        RecordedDetails::default(),
        Arc::from([]),
        Arc::from([]),
    );
    show(&mut v, &view, many);
    let f = v.update(|_, cx| view.read(cx).frame());
    let s = f.shown.unwrap();
    assert_eq!(s.rows.len(), 10_001);
    // The reason in the screen's words (FR-UXB-11), not the record spelling.
    assert_eq!(s.rows[0].word.as_ref(), "건너뜀(해당 없음)");
    assert_eq!(s.rows[1].word.as_ref(), "판정 불가(표본 없음)");
    assert_ne!(s.rows[1].icon, hbs_ui::icons::Icon::Success);
    assert!((1..100).contains(&f.rows_built.unwrap()));
}

#[gpui::test]
fn a_record_path_uses_its_own_open_answer_and_forgets_the_alias_on_close(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-alias");
    let sub = root.join("sub");
    fs::create_dir(&sub).unwrap();
    let file = root.join("source.hbt");
    let alias = sub.join("..").join("source.hbt");
    let other = root.join("unrelated.hbt");
    let old = "첫 줄\n준비\n검사\n끝\n";
    fs::write(&file, old).unwrap();
    fs::write(&other, old).unwrap();
    let (mut visual, view, services) = crate::support::open(cx);
    let docs = services.documents();
    visual
        .update(|_, cx| docs.update(cx, |d, cx| d.open(&alias, cx)))
        .unwrap();
    draw(&mut visual);
    let editor = visual.update(|_, cx| docs.read(cx).ids()[0]);
    let probe = Probe::new(services.navigator(), &mut visual);
    show(&mut visual, &view, with_input(&file, old));
    let go = |v: &mut VisualTestContext| {
        v.update(|w, cx| view.update(cx, |r, cx| r.go_to(0, w, cx)))
            .unwrap();
    };
    let link = |v: &mut VisualTestContext| {
        v.update(|_, cx| view.read(cx).frame().shown.unwrap().rows[0].link.clone())
    };
    go(&mut visual);
    go(&mut visual);
    assert_eq!(probe.requests.borrow().len(), 1);
    let request = probe.requests.borrow()[0].clone();
    assert_eq!(request.path.as_ref(), file.as_path());
    assert_eq!(request.recorded.as_bytes(), old.as_bytes());
    assert_eq!(request.line, 3);
    visual
        .update(|_, cx| docs.update(cx, |d, cx| d.open(&other, cx)))
        .unwrap();
    draw(&mut visual);
    assert_eq!(link(&mut visual), LinkState::Searching);
    let unrelated_number = visual.update(|_, cx| {
        services.navigator().update(cx, |nav, cx| {
            nav.request_line(
                other.as_path().into(),
                request.recorded.clone(),
                request.line,
                cx,
            )
        })
    });
    let (unrelated, other_line) = visual.update(|_, cx| {
        let d = docs.read(cx);
        let s = d.snapshot(d.ids()[1]).unwrap();
        (s.id, s.text.lines()[2].id)
    });
    probe.answer(unrelated_number, Ok((unrelated, other_line)), &mut visual);
    draw(&mut visual);
    assert_eq!(link(&mut visual), LinkState::Searching);
    visual
        .update(|_, cx| docs.update(cx, |d, cx| d.open(&file, cx)))
        .unwrap();
    draw(&mut visual);
    assert_eq!(link(&mut visual), LinkState::Searching);
    let line = visual.update(|_, cx| docs.read(cx).snapshot(editor).unwrap().text.lines()[2].id);
    probe.answer(request.number, Ok((editor, line)), &mut visual);
    draw(&mut visual);
    assert_eq!(link(&mut visual), LinkState::Same(line));
    visual
        .update(|_, cx| docs.update(cx, |d, cx| d.close(editor, cx)))
        .unwrap();
    draw(&mut visual);
    assert_eq!(link(&mut visual), LinkState::NotOpen);
    fs::remove_file(&file).unwrap();
    go(&mut visual);
    let failed = probe.requests.borrow()[2].number;
    visual
        .update(|_, cx| docs.update(cx, |d, cx| d.open(&file, cx)))
        .unwrap();
    draw(&mut visual);
    assert!(visual.update(|_, cx| view.read(cx).frame().message.is_none()));
    probe.answer(
        failed,
        Err(navigation::refused(
            "Unavailable (open failed)",
            "쓸 수 없음(열기 실패)",
        )),
        &mut visual,
    );
    draw(&mut visual);
    assert_eq!(
        visual.update(|_, cx| view.read(cx).frame().message.unwrap().to_string()),
        "쓸 수 없음(열기 실패)"
    );
    go(&mut visual);
    let superseded = probe.requests.borrow()[3].number;
    show(&mut visual, &view, with_input(&other, old));
    probe.answer(
        superseded,
        Err(navigation::refused(
            "A failure of the earlier record",
            "이전 기록의 실패",
        )),
        &mut visual,
    );
    draw(&mut visual);
    assert!(visual.update(|_, cx| view.read(cx).frame().message.is_none()));
    assert_eq!(probe.ordinary.get(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[gpui::test]
fn hand_iterations_and_absent_judgements_remain_distinct_from_attachment_faults(
    cx: &mut TestAppContext,
) {
    use hbs_record::{EventBody, ResourceOp, fixtures as hand};
    use hbs_runs::{AttachmentLine, AttachmentView, RecordedVerdict};
    let (mut v, view, _) = crate::support::open(cx);
    let events = hand::events_s3_cycle();
    let header = events
        .iter()
        .find_map(|e| match &e.body {
            EventBody::Header(h) => Some(Arc::new(h.clone())),
            _ => None,
        })
        .unwrap();
    let mut declaration = events
        .iter()
        .find_map(|e| match &e.body {
            EventBody::Resource(r) if r.op == ResourceOp::Attach => Some(r.clone()),
            _ => None,
        })
        .unwrap();
    declaration.path = None;
    declaration.items = None;
    let attachment = AttachmentView {
        path: None,
        record_line: 71,
        source: Source::Simulated,
        declaration,
        issues: Arc::from([hbs_schema::human_text!(
            "Event number mismatch",
            "사건 번호 다름"
        )]),
        lines: Arc::from([
            AttachmentLine {
                raw: Arc::from(&b"broken item\n"[..]),
                event: Err(hbs_schema::human_text!("Read failed", "읽기 실패")),
            },
            AttachmentLine {
                raw: vec![b'A'; hbs_record::MAX_RECORD_LINE_BYTES].into(),
                event: Err(hbs_schema::human_text!(
                    "Line 2 · missing final LF · 4194304 bytes",
                    "2행 · 끝 LF 없음 · 4194304바이트"
                )),
            },
        ]),
    };
    // Keep the attachment row inside the first painted viewport for this assertion.
    let mut short_header = (*header).clone();
    short_header.roles.clear();
    short_header.inputs.clear();
    let mut short_result = hand::result_no_verdict();
    short_result.tests.clear();
    short_result.files.clear();
    show(
        &mut v,
        &view,
        RunResults::new(
            Arc::new(short_header),
            Arc::new(short_result),
            RecordedDetails::default(),
            Arc::from([attachment.clone()]),
            Arc::from([]),
        ),
    );
    let frame = v.update(|_, cx| view.read(cx).frame());
    assert!(frame.visible_rows.iter().any(|row| row.label.as_deref()
        == Some("첨부가 기록과 맞지 않음 · 사건 번호 다름")
        && row.icon == Some(hbs_ui::icons::Icon::Warning)));

    let details = RecordedDetails {
        verdicts: events
            .iter()
            .filter_map(|e| match &e.body {
                EventBody::Verdict(j) => Some(RecordedVerdict {
                    number: e.n,
                    source: e.source,
                    judgement: j.clone(),
                    answer: None,
                }),
                _ => None,
            })
            .collect(),
        ..RecordedDetails::default()
    };
    let expected = hand::result_s3_cycle();
    let rounds = expected.tests[0].scopes.clone();
    let r = RunResults::new(
        header,
        Arc::new(expected),
        details,
        Arc::from([attachment]),
        Arc::from([]),
    );
    show(&mut v, &view, r);
    let shown = v.update(|_, cx| view.read(cx).frame().shown.unwrap());
    assert!(
        shown
            .notices
            .iter()
            .any(|s| s.as_ref() == "2행 · 끝 LF 없음 · 4194304바이트")
    );
    assert!(shown.notices.iter().all(|text| text.len() < 1024));
    assert_eq!(rounds.len(), 3);
    for scope in rounds {
        let hand_iteration = scope.iter.as_ref().unwrap();
        let hand_line = &scope.children[0].lines[0];
        let row = shown
            .rows
            .iter()
            .find(|r| r.step == hand_line.step)
            .unwrap();
        assert_eq!(
            row.iterations.as_ref(),
            std::slice::from_ref(hand_iteration)
        );
        assert_eq!(row.verdict, hand_line.verdict);
        assert_eq!(row.evidence.len(), 1);
        assert_eq!(row.evidence[0].judgement.step, hand_line.step);
    }
    assert!(
        shown
            .notices
            .iter()
            .any(|s| s.contains("첨부가 기록과 맞지 않음"))
    );
    assert!(
        shown
            .notices
            .iter()
            .any(|s| s.contains("읽기 실패") && s.contains("broken item"))
    );
    let p = fixtures::pass_results();
    let r = RunResults::new(
        Arc::new(p.header().clone()),
        Arc::new(hand::result_no_verdict()),
        RecordedDetails::default(),
        Arc::from([]),
        Arc::from([]),
    );
    show(&mut v, &view, r);
    let shown = v.update(|_, cx| view.read(cx).frame().shown.unwrap());
    assert_eq!(shown.rows[0].word.as_ref(), "판정 없음");
    assert_ne!(shown.rows[0].icon, hbs_ui::icons::Icon::Success);
}

#[gpui::test]
fn two_files_keep_their_own_setup_test_evidence_and_teardown(cx: &mut TestAppContext) {
    use hbs_record::{EventBody, InputKind, fixtures as hand};
    use hbs_runs::RecordedVerdict;
    use hbs_schema::ScopeSeg::{File, Setup, Teardown, Test};

    let events = hand::events_pair();
    let EventBody::Header(header) = &events[0].body else {
        panic!("pair record lacks its header")
    };
    let inputs: Vec<_> = header
        .inputs
        .iter()
        .filter(|input| input.kind == InputKind::Test)
        .map(|input| &input.input)
        .collect();
    let [first, second] = inputs.as_slice() else {
        panic!("pair record must have two test inputs")
    };
    let verdicts = events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Verdict(judgement) => Some(RecordedVerdict {
                number: event.n,
                source: event.source,
                judgement: judgement.clone(),
                answer: None,
            }),
            _ => None,
        })
        .collect();
    let record = RunResults::new(
        Arc::new(header.clone()),
        Arc::new(hand::result_pair()),
        RecordedDetails {
            verdicts,
            ..RecordedDetails::default()
        },
        Arc::from([]),
        Arc::from([]),
    );
    let (mut visual, view, _) = crate::support::open(cx);
    show(&mut visual, &view, record);
    let shown = visual.update(|_, cx| view.read(cx).frame().shown.unwrap());
    // Both tests and both checks have identical local coordinates in the two files.
    let expected = [
        (*first, 4, Setup, Verdict::NoVerdict),
        (*first, 10, Test(1), Verdict::Pass),
        (*first, 13, Test(1), Verdict::Pass),
        (*first, 8, Teardown, Verdict::NoVerdict),
        (*second, 5, Setup, Verdict::NoVerdict),
        (*second, 10, Test(1), Verdict::Fail),
        (*second, 13, Test(1), Verdict::Fail),
        (*second, 8, Teardown, Verdict::NoVerdict),
    ];
    assert_eq!(shown.rows.len(), expected.len());
    for (row, (file, line, scope, verdict)) in shown.rows.iter().zip(expected) {
        assert_eq!(
            (&row.step.input, row.step.line, row.verdict),
            (file, line, verdict)
        );
        assert_eq!(row.step.path.as_slice(), [File, scope]);
        if line == 13 {
            let [evidence] = row.evidence.as_ref() else {
                panic!("one judgement expected on each pair check")
            };
            assert_eq!(evidence.judgement.step, row.step);
        } else {
            assert!(row.evidence.is_empty());
        }
    }
}

#[gpui::test]
fn suite_setup_and_teardown_surround_the_recorded_test_and_evidence(cx: &mut TestAppContext) {
    use hbs_record::{EventBody, fixtures as hand};
    use hbs_runs::{RecordedEndState, RecordedVerdict};
    let (mut visual, view, _) = crate::support::open(cx);
    let events = hand::events_suite();
    let EventBody::Header(header) = &events[0].body else {
        panic!("missing suite header")
    };
    let verdicts: Vec<_> = events
        .iter()
        .filter_map(|event| {
            let EventBody::Verdict(judgement) = &event.body else {
                return None;
            };
            Some(RecordedVerdict {
                number: event.n,
                source: event.source,
                judgement: judgement.clone(),
                answer: None,
            })
        })
        .collect();
    let end_states = events
        .iter()
        .filter_map(|event| {
            let EventBody::EndState(channel) = &event.body else {
                return None;
            };
            Some(RecordedEndState {
                number: event.n,
                source: event.source,
                channel: channel.clone(),
            })
        })
        .collect();
    let details = RecordedDetails {
        verdicts: verdicts.clone().into(),
        end_states,
        ..RecordedDetails::default()
    };
    let folded = Arc::new(hand::result_suite());
    let record = RunResults::new(
        Arc::new(header.clone()),
        folded.clone(),
        details,
        Arc::from([]),
        Arc::from([]),
    );
    show(&mut visual, &view, record);
    let shown = visual.update(|_, cx| view.read(cx).frame().shown.unwrap());
    let setup = folded.files[0].setup.as_deref().unwrap();
    let teardown = folded.files[0].teardown.as_deref().unwrap();
    assert_eq!(shown.rows.first().unwrap().step, setup.step);
    assert_eq!(shown.rows.last().unwrap().step, teardown.step);
    let mut previous = 0;
    for test in &folded.tests {
        let index = shown
            .rows
            .iter()
            .position(|row| row.step == test.step)
            .unwrap();
        assert!(previous < index);
        previous = index;
        assert_eq!(shown.rows[index].verdict, test.verdict);
        assert_eq!(shown.rows[index].title.as_ref(), test.title);
    }
    let actual: Vec<_> = shown
        .rows
        .iter()
        .flat_map(|row| row.evidence.iter().cloned())
        .collect();
    assert_eq!(actual, verdicts);
    assert_eq!(shown.channels.len(), folded.end_states.len());
}
