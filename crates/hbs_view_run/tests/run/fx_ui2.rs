//! FX-UI2 (judgment 96): the run settings point at exactly one test (decision D-16, FR-ALL-01),
//! a finished run shows no live position and its own end words (FR-ALL-10, FR-UXB-14), no run
//! shows no stage word (FR-ALL-11, FR-UXB-7), Stop is off with the right reason while a stop
//! awaits its reply or the run starts (FR-ALL-23, FR-UXB-15), and the confirmation of a rerun is
//! revealed and read to its end from the keyboard (FR-UXB-4, FR-ALL-13).
use super::*;
use hbs_runs::reviewed_input::{ReviewedLine, ReviewedRunInput, RunImpact};
use hbs_view_run::RevealReview;

fn painted(v: &mut VisualTestContext, text: &str) -> bool {
    let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
    v.debug_bounds(selector).is_some()
}
fn replace_text(s: &mut Settings, text: &str) {
    let (docs, doc) = (s.svc.documents(), s.doc);
    s.v.update(|_, cx| {
        docs.update(cx, |d, cx| {
            let snap = d.snapshot(doc).unwrap();
            d.edit(
                doc,
                snap.revision,
                &[Patch {
                    range: ByteRange {
                        start: 0,
                        end: snap.text.as_bytes().len(),
                    },
                    text: text.into(),
                }],
                EditMerge::NewStep,
                cx,
            )
        })
        .unwrap()
    });
    draw(&mut s.v);
}

#[gpui::test]
fn a_test_choice_names_exactly_that_test_and_a_name_two_tests_answer_to_is_refused(
    cx: &mut TestAppContext,
) {
    let temp = hbs_testkit::scratch_dir("run-one-test");
    let mut s = Settings::open(cx, &temp.join("missing.exe"));
    // The title of one test is the id of the other (FR-ALL-01).
    replace_text(
        &mut s,
        "test Banner\n  id first\n  wait 1 ms\n\ntest Other\n  id Banner\n  wait 1 ms\n\ntest Plain\n  wait 1 ms\n",
    );
    let choices = s.v.update(|_, cx| s.view.read(cx).frame().choices.unwrap());
    let scope = |title: &str| {
        choices
            .iter()
            .find(|c| c.title.as_ref() == title)
            .unwrap_or_else(|| panic!("no choice {title}: {choices:?}"))
            .clone()
    };
    // Banner is chosen by its id, which no other test has as its title or id.
    assert_eq!(
        scope("테스트 · Banner").scope,
        Some(RunScope::Test("first".into()))
    );
    // Other's id is Banner's title: the engine would run both. Refused, no first match.
    let other = scope("테스트 · Other");
    assert_eq!(other.scope, None);
    assert_eq!(
        other.availability,
        ActionState::Unavailable("다른 테스트도 고르는 이름 · Banner".into())
    );
    // A test without an id is chosen by its title.
    assert_eq!(
        scope("테스트 · Plain").scope,
        Some(RunScope::Test("Plain".into()))
    );
    // The cursor's test the same way.
    let nav = s.svc.navigator();
    s.v.update(|_, cx| {
        let doc = s.svc.documents().read(cx).snapshot(s.doc).unwrap();
        nav.update(cx, |n, cx| {
            let by = n.new_tag();
            n.select(
                SelectionSnapshot {
                    document: s.doc,
                    revision: doc.revision,
                    line: doc.text.lines()[2].id,
                    range: None,
                    by,
                },
                cx,
            );
        });
    });
    draw(&mut s.v);
    let choices = s.v.update(|_, cx| s.view.read(cx).frame().choices.unwrap());
    assert!(
        choices
            .iter()
            .any(|c| c.title.as_ref() == "커서 위치의 테스트 · Banner"
                && c.scope == Some(RunScope::Test("first".into()))),
        "{choices:?}"
    );
    fs::remove_dir_all(temp).unwrap();
    fs::remove_dir_all(s.root).unwrap();
}

#[gpui::test]
fn a_finished_debug_run_shows_no_running_position_and_its_own_end_words(cx: &mut TestAppContext) {
    let (mut v, p, s) = crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    // The last debug report held frames; then the run ended without a final report.
    for (cause, word) in [
        (hbs_runs::EndCause::Stopped, "정지 완료"),
        (
            fixtures::unsuccessful_ends()[1]
                .current
                .as_ref()
                .unwrap()
                .outcome
                .as_ref()
                .unwrap()
                .cause
                .clone(),
            "엔진 종료 · 알 수 없음",
        ),
    ] {
        let mut snapshot = fixtures::paused_debug(false);
        let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
        run.phase = Phase::Ended;
        run.frames = Arc::from([]);
        run.outcome = Some(Arc::new(hbs_runs::RunOutcome {
            cause,
            exit: None,
            results: Err(hbs_runs::ResultsError::NoRecord),
        }));
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        let frame = v.update(|_, cx| p.read(cx).frame());
        assert_eq!(frame.frames.as_deref(), Some(&[][..]), "{word}");
        for line in [
            "실행 중 · test · Power · example.hbt · 3줄",
            "실행 중 · group · group · example.hbt · 6줄",
            "실행 중 · step · step · example.hbt · 11줄",
        ] {
            let selector: &'static str = Box::leak(format!("run-position:{line}").into_boxed_str());
            assert!(v.debug_bounds(selector).is_none(), "{word}: {line}");
        }
        // The debug toolbar's line says how the run ended, as the status line does.
        let debug = frame.debug.unwrap();
        assert_eq!(debug.position.as_ref(), word);
        assert!(frame.status.unwrap().starts_with(word));
    }
}

#[gpui::test]
fn without_a_run_the_panel_names_the_next_target_and_no_stage_word(cx: &mut TestAppContext) {
    let (mut v, p, s) = crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    for (target, line) in [
        (None, "대상을 고르지 않음"),
        (Some(Target::Bench), "대상 · 벤치 실행"),
        (Some(Target::Simulation), "대상 · 시뮬레이션 실행"),
    ] {
        v.update(|_, cx| {
            s.context()
                .update(cx, |c, cx| c.set(None, None, target, cx))
        });
        draw(&mut v);
        assert_eq!(v.update(|_, cx| p.read(cx).frame().stage), line);
        let selector: &'static str = Box::leak(hbs_ui::text_selector(line).into_boxed_str());
        assert!(v.debug_bounds(selector).is_some(), "{line}");
        for word in ["시뮬레이션 실행", "벤치 실행"] {
            let selector: &'static str = Box::leak(hbs_ui::text_selector(word).into_boxed_str());
            assert!(v.debug_bounds(selector).is_none(), "{line}: {word}");
        }
    }
}

#[gpui::test]
fn stop_is_off_with_its_reason_while_a_stop_awaits_its_reply_and_while_starting(
    cx: &mut TestAppContext,
) {
    let (mut v, p, s) = crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    let mut waiting = fixtures::running();
    Arc::make_mut(waiting.current.as_mut().unwrap()).stop_pending = true;
    let mut debug_waiting = fixtures::paused_debug(false);
    Arc::make_mut(debug_waiting.current.as_mut().unwrap()).stop_pending = true;
    for (snapshot, reason) in [
        (waiting, "엔진 응답 대기"),
        (debug_waiting, "엔진 응답 대기"),
        (fixtures::starting(), "시작 중"),
    ] {
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        assert_eq!(
            v.update(|_, cx| p.read(cx).frame().stop),
            Some(ActionState::Unavailable(reason.into()))
        );
        assert!(
            v.debug_bounds(Box::leak(
                format!("run-stop-unavailable:쓸 수 없음({reason})").into_boxed_str()
            ))
            .is_some()
        );
        let refused = v
            .update(|w, cx| p.update(cx, |p, cx| p.stop(w, cx)))
            .err()
            .unwrap_or_else(|| panic!("Stop sent while {reason}"));
        assert_eq!(
            refused.text(hbs_ui::UiLanguage::Korean),
            format!("쓸 수 없음({reason})")
        );
    }
}

/// `count` accepted lines of `file`; thirty are more than the list's box shows.
fn accepted_lines(file: &hbs_runs::RunInputFile, count: u32) -> ReviewedRunInput {
    ReviewedRunInput {
        file: file.clone(),
        lines: (1..=count)
            .map(|n| ReviewedLine {
                file: file.clone(),
                line: std::num::NonZeroU32::new(n).unwrap(),
                text: format!("  accepted line {n:02}").into(),
                impact: RunImpact::Energize,
            })
            .collect(),
    }
}

/// A drawn run panel whose rerun of the last run (the saved test, simulated) asks to confirm
/// `count` accepted lines, before the rerun: the window, the panel, the station of its engine (a
/// missing program) and the scratch folder.
fn rerun_review(
    cx: &mut TestAppContext,
    name: &str,
    count: u32,
) -> (
    VisualTestContext,
    gpui::Entity<hbs_view_run::RunPanel>,
    gpui::Entity<Station>,
    PathBuf,
) {
    let temp = hbs_testkit::scratch_dir(name);
    let place = EnginePlace::new(Arc::<Path>::from(temp.join("missing.exe").as_path())).unwrap();
    let station = cx.new(|cx| Station::new(Some(place), cx));
    let engine = station.clone();
    let (mut v, panel, svc) = crate::support::open(cx, |_, s, a, w, c| {
        let s = RunServices::new(
            station,
            s.runs(),
            s.documents(),
            s.analysis(),
            s.navigator(),
            s.context(),
            s.project(),
        );
        create_run_panel(s, a, 0, w, c)
    });
    let doc = v.update(|_, cx| svc.documents().read(cx).ids()[0]);
    let path = v.update(|_, cx| svc.documents().read(cx).snapshot(doc).unwrap().path.clone());
    let profile = path.parent().unwrap().join("example.dut.toml");
    fs::write(&profile, "schema = 1\nname = \"example\"\n").unwrap();
    v.update(|_, cx| {
        svc.project().update(cx, |p, cx| p.rescan(cx)).unwrap();
        svc.context().update(cx, |c, cx| {
            c.set(
                Some(Arc::from(profile.as_path())),
                None,
                Some(Target::Simulation),
                cx,
            )
        });
    });
    draw(&mut v);
    let RunInputsState::Ready(ready) = v.update(|_, cx| svc.analysis().read(cx).run_inputs(doc))
    else {
        panic!("the saved test has no run inputs")
    };
    let test = hbs_runs::RunInputFile {
        path: ready.test.path.clone(),
        digest: ready.test.digest.clone(),
    };
    let input = |i: &hbs_workspace::AnalysisInput| hbs_runs::RunInputFile {
        path: i.path.clone(),
        digest: i.digest.clone(),
    };
    let last = hbs_runs::RunRequest {
        target: hbs_runs::RunTarget::Simulated,
        file: test.clone(),
        scope: RunScope::File,
        profile_chain: ready.profile_chain.iter().map(input).collect(),
        inputs: ready.files.iter().map(input).collect(),
        input_digest: ready.digest.clone(),
        out: ready.out.clone(),
    };
    let mut snapshot = fixtures::ended();
    snapshot.last = Some(Arc::new(last));
    v.update(|_, cx| {
        svc.runs().update(cx, |r, cx| {
            fixtures::publish(r, snapshot, cx);
            r.note_reviewed(accepted_lines(&test, count), cx);
        })
    });
    draw(&mut v);
    (v, panel, engine, temp)
}

#[gpui::test]
fn a_rerun_confirmation_asks_to_be_revealed_and_its_lines_are_read_to_the_end_by_keys(
    cx: &mut TestAppContext,
) {
    let (mut v, panel, engine, temp) = rerun_review(cx, "run-rerun-review", 30);
    let revealed = Rc::new(std::cell::Cell::new(0));
    let count = revealed.clone();
    let _watch = v.update(|_, cx| {
        cx.subscribe(&panel, move |_, _: &RevealReview, _| {
            count.set(count.get() + 1)
        })
    });
    v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
        .unwrap();
    draw(&mut v);
    // The prompt is the panel's; the host is asked to bring the panel forward (FR-UXB-4).
    assert_eq!(revealed.get(), 1);
    assert!(painted(&mut v, "  accepted line 01"));
    assert!(!painted(&mut v, "  accepted line 30"));
    assert!(painted(
        &mut v,
        "1 / 30줄 · 위, 아래, Page Up, Page Down, Home, End"
    ));
    // The keys of the prompt reach every line while the focus is on its buttons (FR-ALL-13).
    v.simulate_keystrokes("end");
    draw(&mut v);
    assert!(painted(&mut v, "  accepted line 30"));
    assert!(painted(
        &mut v,
        "30 / 30줄 · 위, 아래, Page Up, Page Down, Home, End"
    ));
    assert!(!painted(&mut v, "  accepted line 01"));
    v.simulate_keystrokes("home pagedown down");
    draw(&mut v);
    assert!(painted(
        &mut v,
        "6 / 30줄 · 위, 아래, Page Up, Page Down, Home, End"
    ));
    assert!(painted(&mut v, "  accepted line 06"));
    // Nothing was sent: the prompt waits for the person; Escape cancels it.
    assert_eq!(
        v.update(|_, cx| engine.read(cx).snapshot().session.clone()),
        SessionState::Idle
    );
    v.simulate_keystrokes("escape");
    draw(&mut v);
    assert!(!painted(&mut v, "  accepted line 06"));
    fs::remove_dir_all(temp).unwrap();
}

/// BB3-FIX-REST (`ux.md` 4, J57; the same failure as BB3-UI F1): thirty accepted lines are
/// taller than their 180 DIP box and scroll with the kit's vertical bar over the box, at the
/// top first and at the end after End; one line fits its box and shows no bar, and a closed
/// confirmation has none. Catches the list of lines that scrolled without a bar before, and a
/// bar drawn over a list that fits.
#[gpui::test]
fn accepted_lines_taller_than_their_box_show_the_kit_bar(cx: &mut TestAppContext) {
    for (count, scrolls) in [(30, true), (1, false)] {
        let (mut v, panel, _, temp) = rerun_review(cx, "run-review-bar", count);
        let bar = |v: &mut VisualTestContext| v.update(|_, cx| panel.read(cx).review_scrollbar(cx));
        v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
            .unwrap();
        draw(&mut v);
        assert!(painted(&mut v, "  accepted line 01"), "{count}");
        if scrolls {
            let frame = bar(&mut v).expect("thirty lines scroll with a bar");
            let shown = v
                .debug_bounds("reviewed-run-lines")
                .unwrap_or_else(|| panic!("no list of lines"));
            assert!(frame.content > frame.viewport, "{frame:?}");
            assert_eq!(frame.offset, 0., "{frame:?}");
            assert!(
                frame.track.top() >= shown.top() && frame.track.bottom() <= shown.bottom(),
                "{frame:?} outside {shown:?}"
            );
            assert!(
                frame.track.right() <= shown.right() && frame.track.left() >= shown.left(),
                "{frame:?} outside {shown:?}"
            );
            v.simulate_keystrokes("end");
            draw(&mut v);
            let end = bar(&mut v).expect("the bar at the last line");
            assert!(
                (end.offset - (end.content - end.viewport)).abs() < 1.,
                "{end:?}"
            );
        } else {
            assert!(bar(&mut v).is_none(), "one line fits its box");
        }
        v.simulate_keystrokes("escape");
        draw(&mut v);
        assert!(bar(&mut v).is_none(), "{count}: a closed confirmation");
        fs::remove_dir_all(temp).unwrap();
    }
}
