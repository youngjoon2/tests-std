//! FX-UI2b (judgment 96): a running frame names its file and reads its round with the loop's
//! total (FR-UXB-26, FR-GAP-20 (3)); the debug toolbar names the file, reads its time and shows
//! its states with an icon (FR-UXB-26, FR-UXB-10); [Save and run] names the documents it saves
//! (FR-UXB-27); a rerun does not change the DUT or the target in silence (FR-UXB-28).
use super::*;
use hbs_runs::{Frame, FrameKind, Known};

fn painted(v: &mut VisualTestContext, selector: &str) -> bool {
    let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    v.debug_bounds(selector).is_some()
}
fn info(text: &str) -> String {
    format!("run-position:{text}")
}
fn warning(text: &str) -> String {
    format!("status:triangle-alert.svg:{text}")
}

/// The panel, with the appearance its window draws with.
fn panel(
    cx: &mut TestAppContext,
) -> (
    VisualTestContext,
    gpui::Entity<hbs_view_run::RunPanel>,
    RunServices,
    gpui::Entity<hbs_ui::UiAppearance>,
) {
    let look = Rc::new(RefCell::new(None));
    let keep = look.clone();
    let (v, p, s) = crate::support::open(cx, move |_, s, a, w, c| {
        *keep.borrow_mut() = Some(a.clone());
        create_run_panel(s, a, 0, w, c)
    });
    let look = look.borrow_mut().take().unwrap();
    (v, p, s, look)
}

/// Catches a frame without its file (`… · 8줄` of which file?), the round written as a count
/// (`· 37 iterations`) and a round without its total (`· 37회`), and an unknown total drawn as
/// nothing instead of `모름(이유)`.
#[gpui::test]
fn a_running_frame_names_its_file_and_reads_its_round_with_the_loop_total(cx: &mut TestAppContext) {
    let (mut v, p, s, look) = panel(cx);
    let mut snapshot = fixtures::running();
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    let mut frames = run.frames.to_vec();
    frames.last_mut().unwrap().iteration = vec![37];
    // A frame of a group whose file is not among the run's inputs.
    frames.push(Frame {
        kind: Known::Known(FrameKind::Step),
        title: "foreign".into(),
        step: hbs_schema::StepRef {
            input: hbs_schema::fixtures::digest('f'),
            line: 2,
            path: vec![],
        },
        iteration: vec![],
    });
    run.frames = frames.into();
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot.clone(), cx))
    });
    draw(&mut v);
    assert!(painted(
        &mut v,
        &info("실행 중 · test · Power · example.hbt · 3줄")
    ));
    assert!(painted(
        &mut v,
        &info("실행 중 · step · step · example.hbt · 8줄 · 37회 / 모름(이 실행의 계획 없음)")
    ));
    assert!(painted(
        &mut v,
        &info("실행 중 · step · foreign · 파일 알 수 없음 · 2줄")
    ));
    // The host knows the plan of the run's bytes: the loop is written `repeat 1000`.
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    v.update(|_, cx| {
        p.update(cx, |p, cx| {
            p.set_loop_rounds(
                Rc::new(move |request, step, _| {
                    seen.borrow_mut()
                        .push((request.file.path.clone(), step.line));
                    Some(Arc::from([Some(1000)]))
                }),
                cx,
            )
        })
    });
    draw(&mut v);
    assert!(painted(
        &mut v,
        &info("실행 중 · step · step · example.hbt · 8줄 · 37회 / 1000회")
    ));
    assert!(!asked.borrow().is_empty());
    assert!(
        asked.borrow().iter().all(|(file, line)| file.as_ref()
            == Path::new("C:/example/tests/example.hbt")
            && *line == 8),
        "only the frame with a round asks: {:?}",
        asked.borrow()
    );
    // A loop over a name: the run gives its count.
    v.update(|_, cx| {
        p.update(cx, |p, cx| {
            p.set_loop_rounds(Rc::new(|_, _, _| Some(Arc::from([None]))), cx)
        })
    });
    draw(&mut v);
    assert!(painted(
        &mut v,
        &info("실행 중 · step · step · example.hbt · 8줄 · 37회 / 모름(실행이 정하는 횟수)")
    ));
    // An answer that does not name the frame's loops is no answer.
    v.update(|_, cx| {
        p.update(cx, |p, cx| {
            p.set_loop_rounds(Rc::new(|_, _, _| Some(Arc::from([Some(4), Some(5)]))), cx)
        })
    });
    draw(&mut v);
    assert!(painted(
        &mut v,
        &info("실행 중 · step · step · example.hbt · 8줄 · 37회 / 모름(이 실행의 계획 없음)")
    ));
    // The English words: `iteration 37 / 1000`.
    v.update(|_, cx| {
        p.update(cx, |p, cx| {
            p.set_loop_rounds(Rc::new(|_, _, _| Some(Arc::from([Some(1000)]))), cx)
        });
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx));
    });
    draw(&mut v);
    assert!(painted(
        &mut v,
        &info("Running · step · step · example.hbt · line 8 · iteration 37 / 1000")
    ));
}

/// Catches a debug position without its file, an observation time left as a bare count of
/// nanoseconds, and the powered bench and the pause countdown drawn as words without an icon.
#[gpui::test]
fn the_debug_toolbar_names_the_file_reads_its_time_and_marks_its_states(cx: &mut TestAppContext) {
    let (mut v, p, s, _) = panel(cx);
    let mut snapshot = fixtures::paused_debug(true);
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    run.debug_received = Some(std::time::Instant::now());
    let debug = Arc::make_mut(run.debug.as_mut().unwrap());
    debug.at = Some((
        Known::Known(hbs_schema::ClockName::Engine),
        hbs_schema::Nanos(1_500_000_000),
    ));
    debug.until = Some(hbs_schema::Nanos(3_500_000_000));
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
    });
    draw(&mut v);
    let frame = v.update(|_, cx| p.read(cx).frame()).debug.unwrap();
    assert_eq!(frame.position.as_ref(), "일시 정지 · 중단점 · 11줄");
    assert_eq!(frame.timestamp.as_ref(), "1.5 s · 엔진 시계");
    assert!(painted(
        &mut v,
        &warning("벤치 일시 정지 중 · 장비 전원 공급 중")
    ));
    let remaining = frame.remaining.unwrap();
    assert!(painted(&mut v, &warning(&remaining)), "{remaining}");
}

/// Catches a [Save and run] that does not say which documents it writes: an unsaved DUT
/// profile is saved with the test (FR-UXB-27).
#[gpui::test]
fn save_and_run_names_the_documents_it_saves(cx: &mut TestAppContext) {
    let temp = hbs_testkit::scratch_dir("run-save-list");
    let mut s = Settings::open(cx, &temp.join("missing.exe"));
    let profile = s.root.join("example.dut.toml");
    s.v.update(|_, cx| {
        s.svc
            .documents()
            .update(cx, |d, cx| d.open(&profile, cx))
            .unwrap()
    });
    draw(&mut s.v);
    s.v.update(|_, cx| {
        s.svc.documents().update(cx, |d, cx| {
            let id = d
                .ids()
                .into_iter()
                .find(|id| d.snapshot(*id).is_some_and(|s| s.path.as_ref() == profile))
                .unwrap();
            let snap = d.snapshot(id).unwrap();
            let end = snap.text.as_bytes().len();
            d.edit(
                id,
                snap.revision,
                &[Patch {
                    range: ByteRange { start: end, end },
                    text: "# edited\n".into(),
                }],
                EditMerge::NewStep,
                cx,
            )
            .unwrap()
        })
    });
    draw(&mut s.v);
    let frame = s.v.update(|_, cx| s.view.read(cx).frame());
    assert_eq!(frame.confirm, Some(ConfirmState::SaveAndRun));
    let list = frame.save_list().unwrap_or_else(|| panic!("no save list"));
    assert!(list.starts_with("저장할 문서 · "), "{list}");
    assert!(
        list.contains("selected.hbt") && list.contains("example.dut.toml"),
        "{list}"
    );
    let selector: &'static str = Box::leak(hbs_ui::text_selector(&list).into_boxed_str());
    assert!(s.v.debug_bounds(selector).is_some(), "{list} is not drawn");
    fs::remove_dir_all(temp).unwrap();
    fs::remove_dir_all(s.root).unwrap();
}

/// Catches a rerun that puts back the last run's DUT and target in silence: with another DUT or
/// target chosen, [Rerun last] is off and names the last run's, and the choice is unchanged.
#[gpui::test]
fn rerun_with_another_dut_or_target_says_so_and_changes_nothing(cx: &mut TestAppContext) {
    let temp = hbs_testkit::scratch_dir("run-rerun-differs");
    let place = EnginePlace::new(Arc::<Path>::from(temp.join("missing.exe").as_path())).unwrap();
    let station = cx.new(|cx| Station::new(Some(place), cx));
    let (mut v, p, s) = crate::support::open(cx, |_, s, a, w, c| {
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
    // The last run: `C:/example/duts/example.dut.toml`, a simulation run.
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, fixtures::ended(), cx))
    });
    let last_dut: Arc<Path> = Path::new("C:/example/duts/example.dut.toml").into();
    let other: Arc<Path> = Path::new("C:/example/duts/other.dut.toml").into();
    let differs = "DUT 프로필 또는 대상이 마지막 실행과 다름 · 마지막 실행 · example.dut.toml · 시뮬레이션 실행";
    for (dut, target) in [
        (Some(other.clone()), Some(Target::Simulation)),
        (Some(last_dut.clone()), Some(Target::Bench)),
        (Some(last_dut.clone()), None),
    ] {
        v.update(|_, cx| {
            s.context()
                .update(cx, |c, cx| c.set(dut.clone(), None, target, cx))
        });
        draw(&mut v);
        assert_eq!(
            v.update(|_, cx| p.read(cx).frame().rerun),
            Some(ActionState::Unavailable(differs.into())),
            "{dut:?} {target:?}"
        );
        let refused = v
            .update(|w, cx| p.update(cx, |p, cx| p.rerun(w, cx)))
            .err()
            .unwrap_or_else(|| panic!("the rerun went with {dut:?} {target:?}"));
        assert_eq!(
            refused.text(hbs_ui::UiLanguage::Korean),
            format!("쓸 수 없음({differs})")
        );
        let after = v.update(|_, cx| s.context().read(cx).snapshot());
        assert_eq!((after.dut.clone(), after.target), (dut, target));
    }
    // The last run's own DUT and target: the rerun is offered as the start is.
    v.update(|_, cx| {
        s.context().update(cx, |c, cx| {
            c.set(Some(last_dut.clone()), None, Some(Target::Simulation), cx)
        })
    });
    draw(&mut v);
    let frame = v.update(|_, cx| p.read(cx).frame());
    assert_eq!(frame.rerun, frame.start);
    fs::remove_dir_all(temp).unwrap();
}

#[gpui::test]
fn an_unknown_running_axis_keeps_its_whole_value_in_the_label(cx: &mut TestAppContext) {
    let (mut view, _, services, _) = panel(cx);
    let mut snapshot = fixtures::running();
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    let mut frames = run.frames.to_vec();
    frames[0].kind = Known::Unrecognized("example · detail".into());
    run.frames = frames.into();
    view.update(|_, cx| {
        services
            .runs()
            .update(cx, |runs, cx| fixtures::publish(runs, snapshot, cx))
    });
    draw(&mut view);
    assert!(painted(
        &mut view,
        "text:이 버전이 모르는 값 example · detail"
    ));
}
