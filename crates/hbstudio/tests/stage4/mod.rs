use gpui::{AppContext, TestAppContext, VisualTestContext, px, size};
use hbs_station::{Station, fixtures::publish};
use hbs_ui::UiAppearance;
use hbs_view_dut::{DutServices, DutView};
use hbs_workspace::{Documents, PackPlaceInputs, Project, Registries, ScanLimits};
use std::{fs, path::Path, sync::Arc};

#[gpui::test]
fn dut_editor_compares_saved_values_and_rechecks_bench_authority_at_edit_and_save(
    cx: &mut TestAppContext,
) {
    const LEAF: &str = include_str!("../../../../fixtures/s4/bench/leaf.dut.toml");
    const PARENT: &str = include_str!("../../../../fixtures/s4/bench/parent.dut.toml");
    let root = hbs_testkit::scratch_dir("dut-form");
    fs::create_dir(root.join("product")).unwrap();
    let leaf = root.join("leaf.dut.toml");
    let original = format!("{LEAF}\n[role.supply]\ntype = 'supply'\nfeeds = 'main'\n");
    fs::write(&leaf, &original).unwrap();
    fs::write(root.join("parent.dut.toml"), PARENT).unwrap();
    let docs = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(docs.clone(), ScanLimits::PRODUCT, cx));
    let regs = cx.new(|cx| {
        Registries::new(
            PackPlaceInputs::new(Arc::<Path>::from(root.join("product"))),
            project.clone(),
            docs.clone(),
            cx,
        )
    });
    let station = cx.new(|cx| Station::new(None, cx));
    docs.update(cx, |d, cx| d.open(&leaf, cx)).unwrap();
    cx.run_until_parked();
    let id = docs.read_with(cx, |d, _| d.ids()[0]);
    let win = cx.open_window(size(px(830.), px(550.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        DutView::new(
            DutServices {
                documents: docs.clone(),
                registries: regs.clone(),
                station: station.clone(),
            },
            id,
            look,
            0,
            w,
            cx,
        )
    });
    let view = win.root(cx).unwrap();
    let mut v = VisualTestContext::from_window(win.into(), cx);
    v.run_until_parked();
    v.update(|w, cx| {
        w.draw(cx).clear(cx);
        let frame = view.read(cx).frame(cx);
        let index = |label: &str| {
            frame
                .rows
                .iter()
                .position(|r| r.label.as_deref() == Some(label))
                .unwrap_or_else(|| panic!("missing {label}: {frame:?}"))
        };
        assert!(
            frame.rows[index("rail.main.max")]
                .detail
                .as_deref()
                .unwrap()
                .contains("parent")
        );
        assert!(
            frame.rows[index("role.supply.feeds")]
                .detail
                .as_deref()
                .unwrap()
                .contains("main")
        );
        view.update(cx, |s, cx| {
            s.select(index("rail.main.max"), w, cx);
            s.apply("9 V", cx);
            s.select(index("limit.input.max"), w, cx);
            s.apply("12", cx);
            s.apply("12 A", cx);
            assert_eq!(
                docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
                original.as_bytes()
            );
            s.apply("4 V", cx);
        });
    });
    v.run_until_parked();
    let edited = original.replace("'5 V'", "'4 V'");
    v.update(|w, cx| {
        w.draw(cx).clear(cx);
        let frame = view.read(cx).frame(cx);
        let index = frame
            .rows
            .iter()
            .position(|r| r.label.as_deref() == Some("limit.input.max"))
            .unwrap();
        assert_eq!(
            frame.rows[index].detail.as_deref(),
            Some("저장된 값 5 V (현재 프로필) → 편집 중 4 V (현재 프로필)")
        );
        assert_eq!(fs::read(&leaf).unwrap(), original.as_bytes());
        assert_eq!(
            docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
            edited.as_bytes()
        );
        station.update(cx, |s, cx| {
            let mut snap = (*s.snapshot()).clone();
            snap.bench.connection = Some(4);
            snap.bench.observation = Some(Arc::new(hbs_station::BenchObservation {
                idle_time: None,
                session: 4,
                revision: Some(1),
                closed: false,
                state: hbs_station::Known::Known(hbs_station::BenchPhase::Armed),
                fingerprint: None,
                devices: vec![],
                channels: vec![],
                evidence: vec![],
                permit: None,
                detail: None,
            }));
            publish(s, snap, cx);
        });
        view.update(cx, |s, cx| {
            s.select(index, w, cx);
            s.apply("8 V", cx);
            assert!(s.save(cx).is_err());
        });
        assert_eq!(
            docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
            edited.as_bytes()
        );
        station.update(cx, |s, cx| {
            let mut snap = (*s.snapshot()).clone();
            snap.bench.connection = None;
            snap.bench.observation = None;
            publish(s, snap, cx);
        });
        view.update(cx, |s, cx| s.save(cx)).unwrap();
    });
    v.run_until_parked();
    assert_eq!(fs::read(&leaf).unwrap(), edited.as_bytes());
    assert_eq!(
        fs::read(root.join("parent.dut.toml")).unwrap(),
        PARENT.as_bytes()
    );
}

#[test]
fn the_welcome_project_refuses_an_existing_destination_without_changing_edited_files() {
    let root = hbs_testkit::scratch_dir("welcome-copy");
    let project = hbs_workspace::create_welcome_example(&root).unwrap();
    assert_eq!(project.root, root.join("hbstudio-example"));
    fs::write(&project.document, b"# edited by the user").unwrap();
    assert!(hbs_workspace::create_welcome_example(&root).is_err());
    // The refusal of a relative folder is worded in both languages (S7-LANG3).
    let Err(relative) = hbs_workspace::create_welcome_example(Path::new("relative")) else {
        panic!("a relative folder was accepted")
    };
    assert_eq!(
        [
            hbs_workspace::Language::English,
            hbs_workspace::Language::Korean
        ]
        .map(|lang| relative.text(lang).to_owned()),
        ["An absolute folder path is required", "절대 폴더 경로 필요"]
    );
    assert_eq!(fs::read(project.document).unwrap(), b"# edited by the user");
    // The four files of the example and its `.gitignore` (FR-FNB-26).
    assert_eq!(fs::read_dir(project.root).unwrap().count(), 5);
}

fn bench_state(
    id: u64,
    revision: u64,
    state: hbs_station::BenchPhase,
    closed: bool,
) -> hbs_station::BenchObservation {
    hbs_station::BenchObservation {
        session: id,
        revision: Some(revision),
        idle_time: None,
        closed,
        state: hbs_station::Known::Known(state),
        fingerprint: Some("a".repeat(64)),
        devices: vec![],
        channels: vec![],
        permit: None,
        evidence: vec![],
        detail: None,
    }
}
#[gpui::test]
fn both_windows_route_safety_once_and_connected_close_waits_for_host_confirmation(
    cx: &mut TestAppContext,
) {
    use crate::{
        start,
        support::{AppHarness, ScratchApp},
    };
    use hbs_station::{
        BenchPhase,
        fixtures::{BenchBarrier, BenchCall, attach_bench},
    };
    let scratch = ScratchApp::new("bench-close-ui");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| {
        attach_bench(s, 7, peer.clone(), cx);
        let mut snap = (*s.snapshot()).clone();
        snap.bench.connection = Some(7);
        snap.bench.observation = Some(Arc::new(bench_state(7, 1, BenchPhase::Armed, false)));
        publish(s, snap, cx);
    });
    h.settle();
    h.main_window().draw();
    h.main_window().key("ctrl-,");
    h.settings_window().draw();
    h.settings_window().key("ctrl-shift-f12");
    let Some(BenchCall::MakeSafe(c, reply)) = peer.next_call() else {
        panic!("settings search missed the safety key")
    };
    assert_eq!(c.session, 7);
    h.settle();
    let pending = "bench-status-무장됨 · 안전 상태로 · 요청됨 · 엔진 응답 대기";
    for mut window in [h.main_window(), h.settings_window()] {
        window.draw();
        assert!(
            window.cx.debug_bounds(pending).is_some(),
            "pending safety request not painted"
        );
    }

    let settings = h.read(|a, _| a.models().settings().clone());
    for (language, label) in [
        (
            hbs_workspace::Language::English,
            "bench-status-Armed · Make safe · Requested · Awaiting engine response",
        ),
        (hbs_workspace::Language::Korean, pending),
    ] {
        settings
            .update(&mut h.cx, |s, cx| {
                s.set(
                    hbs_workspace::SettingKey::Language,
                    hbs_workspace::SettingValue::Language(language),
                    cx,
                )
            })
            .unwrap();
        h.settle();
        for mut window in [h.main_window(), h.settings_window()] {
            window.draw();
            assert!(window.cx.debug_bounds(label).is_some(), "{label}");
        }
    }
    h.settings_window().key("ctrl-shift-f12");
    assert!(peer.next_call().is_none());
    assert!(
        reply
            .send(Ok(bench_state(7, 2, BenchPhase::SafeConfirmed, false)))
            .is_ok()
    );
    h.settle();
    start::request_close(&mut h);
    h.main_window().draw();
    h.main_window().key("ctrl-shift-f12");
    let Some(BenchCall::MakeSafe(c, reply)) = peer.next_call() else {
        panic!("close question swallowed the safety key")
    };
    assert_eq!(c.session, 7);
    h.main_window().key("escape");
    assert!(peer.next_call().is_none());
    assert!(
        reply
            .send(Ok(bench_state(7, 3, BenchPhase::SafeConfirmed, false)))
            .is_ok()
    );
    h.settle();
    start::request_close(&mut h);
    h.main_window().draw();
    h.main_window().key("left");
    h.main_window().key("enter");
    let Some(BenchCall::CloseBench(c, reply)) = peer.next_call() else {
        panic!("no close after confirmation")
    };
    assert_eq!(c.session, 7);
    assert!(peer.next_call().is_none());
    let mut bad = bench_state(7, 4, BenchPhase::SafeUnconfirmed, false);
    bad.detail = Some("EXAMPLE 확인 읽기 없음".into());
    assert!(reply.send(Ok(bad)).is_ok());
    h.settle();
    let review = h.read(|a, cx| {
        a.shell()
            .unwrap()
            .read(cx)
            .confirmation()
            .unwrap()
            .read(cx)
            .spec()
            .clone()
    });
    assert!(review.detail().unwrap().contains("EXAMPLE 확인 읽기 없음"));
    assert_eq!(review.choices()[review.initial()].as_ref(), "취소");
    h.main_window().key("escape");
    h.settle();
    assert!(h.read(|a, _| a.main_window()).is_some());
    start::request_close(&mut h);
    h.main_window().draw();
    h.main_window().key("left");
    h.main_window().key("enter");
    let Some(BenchCall::CloseBench(c, reply)) = peer.next_call() else {
        panic!("no explicit second close")
    };
    assert_eq!(c.session, 7);
    let mut confirmed = bench_state(7, 5, BenchPhase::SafeConfirmed, true);
    confirmed.channels.push(hbs_station::BenchChannel {
        device: "relay".into(),
        endpoint: "out".into(),
        channel: "A".into(),
        role: Some("switch".into()),
        outcome: Some(hbs_station::Known::Known(
            hbs_station::ChannelOutcome::Confirmed,
        )),
        detail: None,
    });
    assert!(reply.send(Ok(confirmed)).is_ok());
    h.settle();
    assert!(h.read(|a, _| a.main_window()).is_none());
    assert!(peer.next_call().is_none());
    drop(h);
    scratch.finish();
}

fn click_main(h: &mut crate::support::AppHarness, selector: &'static str) {
    let mut main = h.main_window();
    main.draw();
    let bounds = main
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    main.cx
        .simulate_click(bounds.center(), gpui::Modifiers::none());
    main.draw();
}
fn pick_file(h: &mut crate::support::AppHarness, selector: &'static str, file: &str) {
    click_main(h, selector);
    let shell = crate::scenario::shell(h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .expect("status bar did not open the file finder")
    });
    crate::start::type_query(&mut h.main_window(), &picker, file);
    h.main_window().key("enter");
    h.settle();
}
#[gpui::test]
fn status_pickers_inspect_saved_inputs_and_changing_live_wiring_requires_a_human(
    cx: &mut TestAppContext,
) {
    use crate::support::{AppHarness, ScratchApp};
    use hbs_station::{
        BenchPhase,
        fixtures::{BenchBarrier, BenchCall, attach_bench},
    };
    use hbs_workspace::Target;
    let scratch = ScratchApp::new("inspect-wiring");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    for (name, bytes) in [
        (
            "parent.dut.toml",
            include_bytes!("../../../../fixtures/s4/bench/parent.dut.toml").as_slice(),
        ),
        (
            "leaf.dut.toml",
            include_bytes!("../../../../fixtures/s4/bench/leaf.dut.toml").as_slice(),
        ),
        (
            "settings.bench.toml",
            include_bytes!("../../../../fixtures/s4/bench/settings.bench.toml").as_slice(),
        ),
    ] {
        scratch.write(&scratch.project_path(name), bytes);
    }
    let test = scratch.project_path("example.hbt");
    scratch.write(&test, b"test example\n  wait 2 ms\n");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let (station, context) = h.read(|a, _| {
        (
            a.models().station().unwrap().clone(),
            a.models().context().clone(),
        )
    });
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| attach_bench(s, 12, peer.clone(), cx));
    pick_file(&mut h, "status-pick-dut-label", "leaf.dut.toml");
    pick_file(&mut h, "status-pick-bench-label", "settings.bench.toml");
    let ctx = context.read_with(&h.cx, |s, _| s.snapshot());
    assert_eq!(
        ctx.dut.as_deref(),
        Some(scratch.project_path("leaf.dut.toml").as_path())
    );
    assert_eq!(
        ctx.bench.as_deref(),
        Some(scratch.project_path("settings.bench.toml").as_path())
    );
    assert_eq!(ctx.target, Some(Target::Bench));
    let run_document = crate::start::open(&mut h, &test);
    let analysis = h.read(|a, _| a.models().analysis().unwrap().clone());
    let shell = crate::scenario::shell(&h);
    h.main_window()
        .update(|w, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel("hbstudio.panel.bench", true, w, cx)
            })
        })
        .unwrap();
    click_main(&mut h, "bench-connect-label");
    let Some(BenchCall::Inspect(pins, answer)) = peer.next_call() else {
        panic!("expected an inspection before opening any device")
    };
    assert!(pins.bench.path.ends_with("settings.bench.toml"));
    assert!(pins.profile_chain[0].path.ends_with("leaf.dut.toml"));
    assert!(pins.profile_chain[1].path.ends_with("parent.dut.toml"));
    assert_eq!(pins.profile_chain.len(), 2);
    assert!(
        answer
            .send(Ok(bench_state(0, 1, BenchPhase::Disarmed, false)))
            .is_ok()
    );
    h.settle();
    assert!(peer.next_call().is_none());
    h.main_window().draw();
    h.main_window().key("enter");
    assert!(peer.next_call().is_none());
    click_main(&mut h, "bench-connect-label");
    let Some(BenchCall::Inspect(next, answer)) = peer.next_call() else {
        panic!("missing fresh inspection")
    };
    assert_eq!(next, pins);
    assert!(
        answer
            .send(Ok(bench_state(0, 1, BenchPhase::Disarmed, false)))
            .is_ok()
    );
    h.settle();
    h.main_window().draw();
    h.main_window().key("right");
    h.main_window().key("enter");
    let Some(BenchCall::Connect(open, answer)) = peer.next_call() else {
        panic!("human connection decision did not arrive")
    };
    assert_eq!(open, pins);
    assert!(
        answer
            .send(Ok(bench_state(41, 1, BenchPhase::Disarmed, false)))
            .is_ok()
    );
    h.settle();
    let inspection = station.read_with(&h.cx, |s, _| s.snapshot().bench.preflight.clone().unwrap());
    let prior = analysis.read_with(&h.cx, |a, _| a.snapshot(run_document).unwrap());
    let before = analysis.read_with(&h.cx, |a, _| a.now(run_document).unwrap());
    assert_eq!(
        hbs_workspace::freshness(&prior.key, &before)[2],
        hbs_workspace::Freshness::Current
    );
    pick_file(&mut h, "status-pick-dut-label", "parent.dut.toml");
    h.main_window().draw();
    h.main_window().key("enter");
    assert_eq!(
        context.read_with(&h.cx, |s, _| s.snapshot().dut.clone()),
        ctx.dut
    );
    pick_file(&mut h, "status-pick-dut-label", "parent.dut.toml");
    h.main_window().draw();
    h.main_window().key("right");
    h.main_window().key("enter");
    h.settle();
    assert_eq!(
        context
            .read_with(&h.cx, |s, _| s.snapshot().dut.clone())
            .as_deref(),
        Some(scratch.project_path("parent.dut.toml").as_path())
    );
    let after = station.read_with(&h.cx, |s, _| s.snapshot());
    assert_eq!(after.bench.connection, Some(41));
    assert!(after.bench.preflight_stale);
    assert!(Arc::ptr_eq(
        after.bench.preflight.as_ref().unwrap(),
        &inspection
    ));
    let now = analysis.read_with(&h.cx, |a, _| a.now(run_document).unwrap());
    assert_eq!(
        hbs_workspace::freshness(&prior.key, &now)[2],
        hbs_workspace::Freshness::Stale
    );
    assert!(h.read(|a, cx| {
        a.bench_panel()
            .unwrap()
            .read(cx)
            .status()
            .contains("사전 점검 · 낡음")
    }));
    assert!(after.bench.selection_changed);
    assert!(!hbs_view_bench::BenchAction::Arm.enabled(&after.bench));
    assert!(hbs_view_bench::BenchAction::MakeSafe.enabled(&after.bench));
    assert!(peer.next_call().is_none());
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let sink = calls.clone();
    let _guard = h.cx.update(|cx| {
        cx.subscribe(&shell, move |_, _: &hbs_shell::ContextChoice, _| {
            sink.set(sink.get() + 1)
        })
    });
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, hbs_runs::fixtures::running(), cx)
    });
    h.settle();
    let before = context.read_with(&h.cx, |s, _| s.snapshot().generation);
    for button in [
        "status-pick-dut-label",
        "status-pick-bench-label",
        "status-pick-target-label",
    ] {
        click_main(&mut h, button);
        assert_eq!(calls.get(), 0, "{button} emitted while running");
        assert!(shell.read_with(&h.cx, |s, _| s.finder().is_none()
            && s.confirmation().is_none()));
    }
    let mut main = h.main_window();
    main.draw();
    for tooltip in [
        "status-pick-dut-unavailable:쓸 수 없음(실행 중)",
        "status-pick-bench-unavailable:쓸 수 없음(실행 중)",
        "status-pick-target-unavailable:쓸 수 없음(실행 중)",
    ] {
        assert!(main.cx.debug_bounds(tooltip).is_some(), "{tooltip}");
    }
    let (labels, enabled) = shell.read_with(&h.cx, |s, _| s.frame().context_choices.unwrap());
    assert!(!enabled);
    for (label, field) in labels.iter().zip(["DUT", "벤치", "대상"]) {
        assert!(
            label.starts_with(field) && !label.contains("쓸 수 없음"),
            "{label}"
        );
    }
    assert_eq!(
        context.read_with(&h.cx, |s, _| s.snapshot().generation),
        before
    );
    drop(h);
    scratch.finish();
}
