#![cfg(test)]
mod aic_p;
#[cfg(feature = "fixtures")]
mod fu_run2;
mod fx_ask2;
mod fx_ask3;
mod fx_brk;
mod fx_clean;
#[cfg(feature = "fixtures")]
mod fx_live;
mod fx_res;
mod fx_start;
mod fx_ui2;
mod fx_ui2b;
mod fx_ui2d;
mod fx_ui2e;
mod fx_ui3;
// Package KEY-G1: the bench rerun confirmation (judgment J133).
mod key_g1;
// Review I9: a message said at an event follows the window's language.
mod language_change;
mod op_failure;
mod second_stop;
// Package SLOT-G: the overrun of a slot at the end of a run (ADR 0067).
mod slot_g;
// Package SUITE-G: the run settings and the panel of a run suite (ADR 0058).
mod suite_g;
// Package UXR-T1: the names and the stop cause as rows.
#[cfg(feature = "fixtures")]
mod uxr_t1;
mod uxr_w3l;

use gpui::{AppContext, TestAppContext, VisualTestContext};
use hbs_runs::{Phase, RunScope, fixtures};
use hbs_schema::Name;
use hbs_station::{EnginePlace, SessionState, Station, StationEvent};
use hbs_text::{ByteRange, Patch};
use hbs_view_run::{
    ActionState, ConfirmState, RunServices, RunSettingsView, create_run_panel, create_run_settings,
};
use hbs_workspace::{DocumentId, EditMerge, RunInputsState, SelectionSnapshot, Target};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    task::{Poll, Waker},
    time::Duration,
};
/// The engine session `generation` as a start reads it from the station: no run monitor yet, so
/// the run's own is the station's first (MON-FIX2).
fn session(generation: u64) -> hbs_runs::StartSession {
    hbs_runs::StartSession {
        generation,
        monitor_from: 1,
    }
}
fn draw(v: &mut VisualTestContext) {
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    v.run_until_parked();
}

#[gpui::test]
fn run_panel_keeps_the_simulation_source_frames_and_separate_stop_states(cx: &mut TestAppContext) {
    let (mut v, p, s) = crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    let selected = Arc::<Path>::from(Path::new("selected.dut.toml"));
    v.update(|_, cx| {
        s.context().update(cx, |context, cx| {
            context.set(Some(selected.clone()), None, None, cx)
        })
    });
    draw(&mut v);
    assert!(
        v.debug_bounds("status:info.svg:진행 중인 실행 없음")
            .is_some()
    );
    assert_eq!(v.update(|_, cx| p.read(cx).frame().dut), Some(selected));
    for (snapshot, phase, word) in [
        (fixtures::starting(), Phase::Starting, "시작 중"),
        (fixtures::running(), Phase::Running, "실행 중"),
        (
            fixtures::stop_requested(),
            Phase::StopRequested,
            "정지 요청됨",
        ),
        (
            fixtures::second_stop_requested(),
            Phase::StopRequested,
            "정지 요청됨",
        ),
        (fixtures::ended(), Phase::Ended, "끝남"),
        (fixtures::outcome_unknown(), Phase::Ended, "결과 불명"),
    ] {
        let current = snapshot.current.clone().unwrap();
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        let frame = v.update(|_, cx| p.read(cx).frame());
        assert!(v.debug_bounds("text:시뮬레이션 실행").is_some());
        let visible = match (phase, word) {
            (Phase::Starting, _) => Some("status:info.svg:시작 중"),
            (Phase::Running, _) => Some("status:info.svg:실행 중"),
            (Phase::StopRequested, _) => Some("status:triangle-alert.svg:정지 요청됨"),
            (Phase::Ended, "끝남") => Some("status:info.svg:끝남"),
            (Phase::Ended, "결과 불명") => {
                Some("status:triangle-alert.svg:결과 불명 · 예상하지 않은 답 · unknown response")
            }
            _ => None,
        };
        if let Some(selector) = visible {
            assert!(v.debug_bounds(selector).is_some(), "{selector}");
        }
        assert_eq!(frame.stage, "시뮬레이션 실행");
        assert_eq!(frame.phase, Some(phase));
        assert!(frame.status.as_ref().unwrap().starts_with(word));
        if phase == Phase::Running {
            for selector in [
                "run-position:실행 중 · test · Power · example.hbt · 3줄",
                "run-position:실행 중 · group · group · example.hbt · 6줄",
                "run-position:실행 중 · step · step · example.hbt · 8줄",
            ] {
                assert!(v.debug_bounds(selector).is_some(), "{selector}");
            }
        }
        assert_eq!(frame.frames, Some(current.frames.clone()));
        assert_eq!(
            frame.dut.as_ref(),
            Some(&current.request.profile_chain[0].path)
        );
        // Stop stays on after the first accepted stop: the second one skips cleanup (ux 7).
        let second = current.stops == hbs_runs::AcceptedStops::SkippingCleanup;
        assert_eq!(
            frame.stop == Some(ActionState::Enabled),
            phase == Phase::Running || (phase == Phase::StopRequested && !second)
        );
        if second {
            assert_eq!(
                frame.stop,
                Some(ActionState::Unavailable("정지가 이미 요청됨".into()))
            );
        }
        assert!(
            matches!(frame.start,Some(ActionState::Unavailable(ref reason)) if !reason.is_empty())
        );
    }
}
#[gpui::test]
fn bench_progress_paints_only_its_own_stage(cx: &mut TestAppContext) {
    let (mut visual, panel, services) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    let mut active = fixtures::running();
    let run = Arc::make_mut(active.current.as_mut().unwrap());
    Arc::make_mut(&mut run.request).target = hbs_runs::RunTarget::Bench { session: 9 };
    visual.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| fixtures::publish(r, active, cx))
    });
    draw(&mut visual);
    assert_eq!(
        visual.update(|_, cx| panel.read(cx).frame().stage),
        "벤치 실행"
    );
    assert!(visual.debug_bounds("text:벤치 실행").is_some());
    assert!(visual.debug_bounds("text:시뮬레이션 실행").is_none());
}
#[gpui::test]
fn refusal_engine_end_and_control_error_render_their_own_cause_and_icon(cx: &mut TestAppContext) {
    for (lang, labels) in [
        (
            hbs_ui::UiLanguage::English,
            [
                "status:circle-x.svg:Engine raw text: 선택이 없음",
                "status:circle-x.svg:Engine ended · Unknown",
                "status:circle-x.svg:Control error · Control channel not ready",
            ],
        ),
        (
            hbs_ui::UiLanguage::Korean,
            [
                "status:circle-x.svg:엔진 원문: 선택이 없음 · 엔진 원문: 엔진이 시작 요청을 거부함 · 선택이 없음",
                "status:circle-x.svg:엔진 종료 · 알 수 없음",
                "status:circle-x.svg:제어 오류 · 제어 통로가 준비되지 않음",
            ],
        ),
    ] {
        let (mut v, _, svc) = crate::support::open(cx, |_, s, a, w, c| {
            a.update(c, |a, c| a.set_language(lang, c));
            create_run_panel(s, a, 0, w, c)
        });
        for (snapshot, selector) in fixtures::unsuccessful_ends().into_iter().zip(labels) {
            v.update(|_, cx| {
                svc.runs()
                    .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
            });
            draw(&mut v);
            assert!(v.debug_bounds(selector).is_some(), "{selector}");
        }
    }
}
const EDITED: &str =
    "# 고른 파일\n\ntest First\n  tags one two\n  wait 2 ms\n\ntest Second\n  wait 1 ms\n";
struct Settings {
    v: VisualTestContext,
    view: gpui::Entity<RunSettingsView>,
    svc: RunServices,
    doc: DocumentId,
    root: PathBuf,
    path: PathBuf,
}
impl Settings {
    fn open(cx: &mut TestAppContext, program: &Path) -> Self {
        let place = EnginePlace::new(Arc::<Path>::from(program))
            .unwrap_or_else(|| panic!("expected absolute test engine path"));
        let station = cx.new(|cx| Station::new(Some(place), cx));
        let (mut v, view, _) = crate::support::open(cx, |id, s, a, w, c| {
            let s = RunServices::new(
                station,
                s.runs(),
                s.documents(),
                s.analysis(),
                s.navigator(),
                s.context(),
                s.project(),
            );
            create_run_settings(Some(id), s, a, 0, w, c)
        });
        let (svc, doc) = v.update(|_, cx| {
            (
                view.read(cx).services().clone(),
                view.read(cx)
                    .document()
                    .unwrap_or_else(|| panic!("settings has no active test")),
            )
        });
        let path = v.update(|_, cx| {
            svc.documents()
                .read(cx)
                .snapshot(doc)
                .unwrap_or_else(|| panic!("active document has no snapshot"))
                .path
                .to_path_buf()
        });
        let root = path
            .parent()
            .unwrap_or_else(|| panic!("test path has no parent"))
            .to_owned();
        let profile = root.join("example.dut.toml");
        fs::write(&profile, "schema = 1\nname = \"example\"\n").unwrap_or_else(|e| panic!("{e}"));
        v.update(|_, cx| {
            svc.project()
                .update(cx, |p, cx| p.rescan(cx))
                .unwrap_or_else(|e| panic!("{e:?}"));
            svc.context().update(cx, |c, cx| {
                c.set(
                    Some(Arc::from(profile.as_path())),
                    None,
                    Some(Target::Simulation),
                    cx,
                )
            });
            svc.documents()
                .update(cx, |d, cx| {
                    let s = d
                        .snapshot(doc)
                        .unwrap_or_else(|| panic!("open document has no snapshot"));
                    d.edit(
                        doc,
                        s.revision,
                        &[Patch {
                            range: ByteRange {
                                start: 0,
                                end: s.text.as_bytes().len(),
                            },
                            text: EDITED.into(),
                        }],
                        EditMerge::NewStep,
                        cx,
                    )
                })
                .unwrap_or_else(|e| panic!("{e:?}"));
        });
        draw(&mut v);
        Settings {
            v,
            view,
            svc,
            doc,
            root,
            path,
        }
    }
    fn confirm(&mut self) {
        let view = self.view.clone();
        assert_eq!(
            self.v.update(|_, cx| view.read(cx).frame().confirm),
            Some(ConfirmState::SaveAndRun)
        );
        self.v
            .update(|w, cx| view.update(cx, |s, cx| s.confirm(w, cx)))
            .unwrap_or_else(|e| panic!("{e:?}"));
    }
}
#[gpui::test]
fn disconnected_bench_keeps_one_unavailable_reason_on_confirmation(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("run-confirm-refusal");
    let mut s = Settings::open(cx, &root.join("missing.exe"));
    s.v.update(|_, cx| {
        s.svc.context().update(cx, |context, cx| {
            let settings = context.snapshot();
            context.set(
                settings.dut.clone(),
                settings.bench.clone(),
                Some(Target::Bench),
                cx,
            );
        });
    });
    draw(&mut s.v);
    let frame = s.v.update(|_, cx| s.view.read(cx).frame());
    assert_eq!(
        frame.confirm,
        Some(ConfirmState::Unavailable("벤치 연결 없음".into()))
    );
    assert_eq!(frame.confirm_label(), "쓸 수 없음(벤치 연결 없음)");
}

#[gpui::test]
fn four_scope_choices_follow_the_current_outline_and_stay_in_one_file(cx: &mut TestAppContext) {
    let temp = hbs_testkit::scratch_dir("run-choices");
    let mut s = Settings::open(cx, &temp.join("missing.exe"));
    let frame = s.v.update(|_, cx| s.view.read(cx).frame());
    assert!(s.v.debug_bounds("text:시뮬레이션").is_some());
    assert!(
        s.v.debug_bounds("status:triangle-alert.svg:쓸 수 없음(연결된 벤치 없음)")
            .is_some()
    );
    assert_eq!(frame.target, "시뮬레이션 실행");
    assert_eq!(frame.bench, "쓸 수 없음(연결된 벤치 없음)");
    let list = s.v.debug_bounds("run-settings-choices").unwrap();
    let close = s.v.debug_bounds("text:취소").unwrap();
    assert!(list.size.height >= gpui::px(100.) && list.bottom() <= close.top());
    let choices = frame.choices.unwrap();
    assert!(choices.iter().any(|c| c.scope == Some(RunScope::File)));
    assert!(
        choices
            .iter()
            .any(|c| c.scope == Some(RunScope::Test("First".into())))
    );
    let tag = RunScope::Tag(Name::new("two").unwrap());
    assert!(choices.iter().any(|c| c.scope.as_ref() == Some(&tag)));
    assert!(
        choices
            .iter()
            .any(|c| c.title.starts_with("커서 위치") && c.scope.is_none())
    );
    let nav = s.svc.navigator();
    s.v.update(|_, cx| {
        let doc = s.svc.documents().read(cx).snapshot(s.doc).unwrap();
        nav.update(cx, |n, cx| {
            let by = n.new_tag();
            n.select(
                SelectionSnapshot {
                    document: s.doc,
                    revision: doc.revision,
                    line: doc.text.lines()[4].id,
                    range: None,
                    by,
                },
                cx,
            );
        });
    });
    draw(&mut s.v);
    let choices = s.v.update(|_, cx| s.view.read(cx).frame().choices.unwrap());
    assert!(choices.iter().any(
        |c| c.title.starts_with("커서 위치") && c.scope == Some(RunScope::Test("First".into()))
    ));
    s.v.update(|_, cx| s.view.update(cx, |v, cx| v.select_scope(tag.clone(), cx)))
        .unwrap();
    assert_eq!(s.v.update(|_, cx| s.view.read(cx).frame().scope), Some(tag));
    s.v.update(|_, cx| {
        s.svc
            .context()
            .update(cx, |c, cx| c.set(None, None, Some(Target::Simulation), cx))
    });
    draw(&mut s.v);
    let tree_focus =
        s.v.update(|_, cx| gpui::Focusable::focus_handle(s.view.read(cx), cx));
    s.v.update(|w, cx| tree_focus.focus(w, cx));
    s.v.simulate_keystrokes("end enter");
    draw(&mut s.v);
    let frame = s.v.update(|_, cx| s.view.read(cx).frame());
    assert!(frame.debug && frame.pause_on_failure);
    s.v.simulate_keystrokes("end up enter");
    draw(&mut s.v);
    let frame = s.v.update(|_, cx| s.view.read(cx).frame());
    assert!(!frame.debug && !frame.pause_on_failure);
    s.v.simulate_keystrokes("end up up up up enter");
    draw(&mut s.v);
    let expected = s.root.join("example.dut.toml");
    assert_eq!(
        s.v.update(|_, cx| s.svc.context().read(cx).snapshot().dut.clone())
            .as_deref(),
        Some(expected.as_path())
    );
    // Forward traversal from the choices reaches Close before Run.
    let closes = Rc::new(std::cell::Cell::new(0usize));
    let count = Rc::clone(&closes);
    let subscription = s.v.update(|_, cx| {
        cx.subscribe(&s.view, move |_, _: &hbs_view_run::RunSettingsEvent, _| {
            count.set(count.get() + 1)
        })
    });
    s.v.simulate_keystrokes("tab enter");
    draw(&mut s.v);
    assert_eq!(closes.get(), 1);
    drop(subscription);
    fs::remove_dir_all(temp).unwrap();
    fs::remove_dir_all(s.root).unwrap();
}
#[gpui::test]
fn failed_save_keeps_foreign_bytes_and_starts_no_session(cx: &mut TestAppContext) {
    let temp = hbs_testkit::scratch_dir("run-save-failed");
    let mut s = Settings::open(cx, &temp.join("missing.exe"));
    fs::write(&s.path, b"# changed elsewhere\n").unwrap();
    s.confirm();
    draw(&mut s.v);
    assert_eq!(fs::read(&s.path).unwrap(), b"# changed elsewhere\n");
    assert!(s.v.update(|_, cx| {
        s.view
            .read(cx)
            .frame()
            .message
            .unwrap()
            .contains("저장하지 못함 · 디스크의 파일이 바뀜")
    }));
    assert_eq!(
        s.v.update(|_, cx| s.svc.station().read(cx).snapshot().session.clone()),
        SessionState::Idle
    );
    assert!(s.v.update(|_, cx| s.svc.runs().read(cx).snapshot().last.is_none()));
    fs::remove_dir_all(temp).unwrap();
    fs::remove_dir_all(s.root).unwrap();
}
#[gpui::test]
async fn saved_current_input_opens_one_session_and_reuses_the_selection(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "run::saved_current_input_opens_one_session_and_reuses_the_selection",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let temp = hbs_testkit::scratch_dir("run-input-session");
    let program = temp.join("hbs.exe");
    let test = std::env::current_exe().unwrap();
    let peer = test
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("hbs-peer.exe");
    fs::copy(peer, &program).unwrap();
    fs::write(
        hbs_testkit::peer::script_path(&program),
        include_str!("../../../../fixtures/s3/control/c_digest.transcript"),
    )
    .unwrap();
    let mut s = Settings::open(cx, &program);
    s.v.update(|_, cx| {
        s.view.update(cx, |v, cx| {
            v.select_scope(RunScope::Test("First".into()), cx)
        })
    })
    .unwrap();
    let (station, analysis, docs) = (s.svc.station(), s.svc.analysis(), s.svc.documents());
    let done = Rc::new(RefCell::new((false, None::<Waker>)));
    let completed = done.clone();
    let started = Rc::new(RefCell::new(Vec::new()));
    let observer = started.clone();
    let id = s.doc;
    let keep = s.v.update(|_, cx| {
        cx.subscribe(&station, move |_, e: &StationEvent, cx| {
            let StationEvent::Changed(state) = e else {
                return;
            };
            match &state.session {
                SessionState::Starting => {
                    let RunInputsState::Ready(ready) = analysis.read(cx).run_inputs(id) else {
                        panic!("session opened without Ready inputs")
                    };
                    let snap = docs.read(cx).snapshot(id).unwrap();
                    assert!(!snap.dirty);
                    assert_eq!(ready.key.revision, snap.revision);
                    observer.borrow_mut().push(ready.digest.clone());
                }
                SessionState::Ended(_) => {
                    let mut latch = completed.borrow_mut();
                    latch.0 = true;
                    if let Some(w) = latch.1.take() {
                        w.wake();
                    }
                }
                _ => {}
            }
        })
    });
    cx.executor().allow_parking();
    // A reviewed edit on this document survives cancelling the first prompt.
    let change = hbs_runs::reviewed_input::ReviewedRunInput {
        file: hbs_runs::RunInputFile {
            path: s.path.as_path().into(),
            digest: fixtures::request().file.digest,
        },
        lines: Arc::from([hbs_runs::reviewed_input::ReviewedLine {
            file: hbs_runs::RunInputFile {
                path: s.path.as_path().into(),
                digest: fixtures::request().file.digest,
            },
            line: std::num::NonZeroU32::new(4).unwrap(),
            text: "  fixture line".into(),
            impact: hbs_runs::reviewed_input::RunImpact::IncreasedSetpoint,
        }]),
    };
    s.svc.runs().update(cx, |r, cx| r.note_reviewed(change, cx));
    s.confirm();
    draw(&mut s.v);
    assert_eq!(
        s.v.update(|_, cx| s.view.read(cx).frame().confirm),
        Some(ConfirmState::Working(hbs_view_run::WorkStep::Review))
    );
    assert_eq!(
        s.v.update(|_, cx| station.read(cx).snapshot().session.clone()),
        SessionState::Idle
    );
    assert!(!hbs_testkit::peer::journal_path(&program).exists());
    s.v.simulate_keystrokes("escape");
    draw(&mut s.v);
    assert_eq!(
        s.v.update(|_, cx| s.view.read(cx).frame().confirm),
        Some(ConfirmState::Run)
    );
    assert!(s.v.update(|_, cx| s.svc.runs().read(cx).snapshot().last.is_none()));
    s.v.update(|w, cx| s.view.update(cx, |v, cx| v.confirm(w, cx)))
        .unwrap();
    draw(&mut s.v);
    assert_eq!(
        s.v.update(|_, cx| s.view.read(cx).frame().confirm),
        Some(ConfirmState::Working(hbs_view_run::WorkStep::Review))
    );
    assert!(started.borrow().is_empty());
    s.v.simulate_keystrokes("tab enter");
    std::future::poll_fn(|ctx| {
        let mut latch = done.borrow_mut();
        if latch.0 {
            Poll::Ready(())
        } else {
            latch.1 = Some(ctx.waker().clone());
            Poll::Pending
        }
    })
    .await;
    assert_eq!(fs::read_to_string(&s.path).unwrap(), EDITED);
    assert_eq!(started.borrow().len(), 1);
    let run =
        s.v.update(|_, cx| s.svc.runs().read(cx).snapshot().last.clone().unwrap());
    assert_eq!(run.scope, RunScope::Test("First".into()));
    assert_eq!(run.input_digest, started.borrow()[0]);
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
    assert_eq!(
        journal
            .lines()
            .filter(|line| line.contains(hbs_station::ControlMethod::Start.as_str()))
            .count(),
        1
    );
    let journal_path = hbs_testkit::peer::journal_path(&program);
    fs::rename(&journal_path, temp.join("first.journal")).unwrap();
    done.borrow_mut().0 = false;
    let panel = s.v.update(|w, cx| {
        let a = cx.new(|cx| hbs_ui::UiAppearance::defaults(w, cx));
        a.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        create_run_panel(s.svc.clone(), a, 0, w, cx)
    });
    let engine_message = s.v.update(|_, cx| {
        let snapshot = s.svc.runs().read(cx).snapshot();
        let outcome = snapshot.current.as_ref().unwrap().outcome.as_ref().unwrap();
        let hbs_runs::EndCause::Refused(reason) = &outcome.cause else {
            panic!("expected recorded start refusal")
        };
        assert!(outcome.exit.is_none());
        let expected = "a".repeat(64);
        let actual = "5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc";
        format!(
            "입력 다이제스트 불일치 · * · {expected} / {actual} · 엔진 원문: {}",
            reason.message
        )
    });
    assert_eq!(
        s.v.update(|_, cx| panel.read(cx).frame().status.unwrap().to_string()),
        engine_message
    );
    s.v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
        .unwrap();
    std::future::poll_fn(|ctx| {
        let mut latch = done.borrow_mut();
        if latch.0 {
            Poll::Ready(())
        } else {
            latch.1 = Some(ctx.waker().clone());
            Poll::Pending
        }
    })
    .await;
    assert_eq!(started.borrow().len(), 2);
    let rerun_journal = fs::read_to_string(journal_path).unwrap();
    assert_eq!(rerun_journal, journal);
    assert_eq!(
        s.v.update(|_, cx| s.svc.runs().read(cx).snapshot().last.clone()),
        Some(run)
    );
    drop(keep);
    fs::remove_dir_all(temp).unwrap();
    fs::remove_dir_all(s.root).unwrap();
}

#[gpui::test]
fn a_missing_document_explains_the_unavailable_scope_and_its_confirm_action(
    cx: &mut TestAppContext,
) {
    let (mut visual, view, _) = crate::support::open(cx, |_, services, appearance, window, cx| {
        create_run_settings(None, services, appearance, 0, window, cx)
    });
    draw(&mut visual);
    let focus = visual.update(|_, cx| gpui::Focusable::focus_handle(view.read(cx), cx));
    visual.update(|w, cx| focus.focus(w, cx));
    visual.simulate_keystrokes("home down");
    draw(&mut visual);
    // FX-START (FR-UXB-25): the scopes are those of the chosen test files, not of an open
    // document; without a chosen file each says so, and so does the confirm button.
    assert!(
        visual
            .debug_bounds("text:쓸 수 없음(고른 테스트 파일 없음)")
            .is_some(),
        "{:?}",
        visual.update(|_, cx| view.read(cx).frame().confirm)
    );
    let frame = visual.update(|_, cx| view.read(cx).frame());
    assert!(frame.choices.unwrap().iter().all(|choice| matches!(&choice.availability, ActionState::Unavailable(why) if why.as_ref()=="고른 테스트 파일 없음")));
    assert_eq!(
        frame.confirm,
        Some(ConfirmState::Unavailable("고른 테스트 파일 없음".into()))
    );

    let closes = Rc::new(std::cell::Cell::new(0usize));
    let count = Rc::clone(&closes);
    let subscription = visual.update(|_, cx| {
        cx.subscribe(&view, move |_, _: &hbs_view_run::RunSettingsEvent, _| {
            count.set(count.get() + 1)
        })
    });
    visual.simulate_keystrokes("tab enter");
    draw(&mut visual);
    assert_eq!(closes.get(), 1);
    drop(subscription);
}

#[gpui::test]
fn paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress(
    cx: &mut TestAppContext,
) {
    let (mut v, p, s) = crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    for bench in [false, true] {
        let received = std::time::Instant::now();
        let mut observation = fixtures::paused_debug(bench);
        Arc::make_mut(observation.current.as_mut().unwrap()).debug_received = Some(received);
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, observation, cx))
        });
        draw(&mut v);
        let shown = v.update(|_, cx| p.read(cx).frame());
        let summary = v.debug_bounds("run-summary-column").unwrap();
        let tabs = v.debug_bounds("run-tabs-column").unwrap();
        assert!(summary.right() <= tabs.left() && tabs.top() == summary.top());
        let debug = shown.debug.as_ref().unwrap();
        assert!(
            v.debug_bounds("status:triangle-alert.svg:일시 정지 · 중단점")
                .is_some(),
            "the Run state must identify the observed halt as well as the toolbar"
        );
        assert_eq!(shown.frames.as_ref().unwrap().last().unwrap().step.line, 11);
        assert_eq!(
            (
                debug.observation.token,
                debug.observation.step.as_ref().unwrap().line
            ),
            (43, 11)
        );
        assert!(debug.position.contains("중단점") && debug.position.contains("11"));
        assert!(
            debug.timestamp.contains("130 ns")
                && debug.timestamp.contains(if bench {
                    "엔진 시계"
                } else {
                    "가상 시계"
                })
        );
        assert_eq!(debug.keep == ActionState::Enabled, bench);
        assert_eq!(debug.stop, ActionState::Enabled);
        assert_eq!(debug.actions[0], ActionState::Enabled);
        assert!(matches!(debug.actions[1], ActionState::Unavailable(_)));
        for a in &debug.actions[2..] {
            assert_eq!(*a, ActionState::Enabled);
        }
        assert_eq!(
            debug.bench_power.as_deref(),
            bench.then_some("벤치 일시 정지 중 · 장비 전원 공급 중")
        );
        if bench {
            assert_eq!(
                debug.remaining.as_deref(),
                Some("일시 정지 한계까지 약 2초 · 엔진 시계 기준")
            );
            for (elapsed, expected) in [
                (1, "일시 정지 한계까지 약 1초 · 엔진 시계 기준"),
                (2, "일시 정지 한계 도달 · 엔진 관찰 대기"),
            ] {
                v.update(|_, cx| {
                    p.update(cx, |v, cx| {
                        v.refresh_clock(received + Duration::from_secs(elapsed), cx)
                    })
                });
                let shown = v.update(|_, cx| p.read(cx).frame());
                let d = shown.debug.unwrap();
                assert_eq!(d.remaining.as_deref(), Some(expected));
                assert_eq!(d.observation, debug.observation);
                assert_eq!(d.keep, ActionState::Enabled);
                assert_eq!(d.stop, ActionState::Enabled);
            }
        } else {
            assert!(debug.remaining.is_none());
        }
    }
}

#[gpui::test]
fn run_settings_keeps_choices_and_footer_legible_at_ui14(cx: &mut TestAppContext) {
    let font = hbs_ui::metrics::FontSize::new(14).unwrap();
    let label_size = gpui::px(hbs_ui::metrics::UiMetrics::new(font, font).ui_font_size());
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let (mut v, view, _) = crate::support::open(cx, |id, s, appearance, w, cx| {
            appearance.update(cx, |a, cx| {
                a.set_fonts(font, font, cx);
                a.set_language(lang, cx);
            });
            create_run_settings(Some(id), s, appearance, 0, w, cx)
        });
        draw(&mut v);
        let choices = v.debug_bounds("run-settings-choices").unwrap();
        let title = v.update(|_, cx| view.read(cx).frame().confirm_label());
        for (id, words) in [
            ("run-confirm-label", title.as_str()),
            ("run-close-label", lang.label("Close", "닫기")),
        ] {
            let bounds = v.debug_bounds(id).unwrap();
            let width = v.update(|w, _| {
                w.text_system()
                    .shape_line(
                        words.to_owned().into(),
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
                bounds.size.width + gpui::px(1.) >= width && bounds.top() >= choices.bottom(),
                "{words}"
            );
        }
        assert!(choices.size.height >= gpui::px(100.));
    }
}

#[gpui::test]
fn mouse_target_buttons_and_option_activation_follow_the_drawn_choices(cx: &mut TestAppContext) {
    use gpui::Modifiers;
    let temp = hbs_testkit::scratch_dir("run-settings-mouse");
    let mut s = Settings::open(cx, &temp.join("missing.exe"));
    s.v.update(|_, cx| {
        s.svc.context().update(cx, |c, cx| {
            let settings = c.snapshot();
            c.set(settings.dut.clone(), settings.bench.clone(), None, cx)
        })
    });
    draw(&mut s.v);
    let mut press = |selector: &'static str| {
        let point = s.v.debug_bounds(selector).unwrap().center();
        s.v.simulate_click(point, Modifiers::none());
        draw(&mut s.v);
    };
    press("text:시뮬레이션");
    press("text:벤치");
    let frame = s.v.update(|_, cx| s.view.read(cx).frame());
    assert!(
        frame
            .message
            .as_deref()
            .is_some_and(|s| s.contains("연결된 벤치 없음"))
    );
    assert_eq!(
        s.v.update(|_, cx| s.svc.context().read(cx).snapshot().target),
        Some(Target::Simulation)
    );
    assert_eq!(frame.target, "시뮬레이션 실행");
    assert_eq!(frame.bench, "쓸 수 없음(연결된 벤치 없음)");
    let focus =
        s.v.update(|_, cx| gpui::Focusable::focus_handle(s.view.read(cx), cx));
    s.v.update(|w, cx| focus.focus(w, cx));
    s.v.simulate_keystrokes("home");
    for _ in 0..32 {
        draw(&mut s.v);
        if s.v.debug_bounds("run-debug-option").is_some() {
            break;
        }
        s.v.simulate_keystrokes("down");
    }
    let before = s.v.update(|_, cx| s.view.read(cx).frame().debug);
    let switch =
        s.v.debug_bounds(if before {
            "toggle:on:디버그 실행"
        } else {
            "toggle:off:디버그 실행"
        })
        .unwrap();
    s.v.simulate_click(switch.center(), Modifiers::none());
    draw(&mut s.v);
    assert_ne!(s.v.update(|_, cx| s.view.read(cx).frame().debug), before);
    fs::remove_dir_all(temp).unwrap();
    fs::remove_dir_all(s.root).unwrap();
}
