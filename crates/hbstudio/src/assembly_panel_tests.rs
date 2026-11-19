//! Exercise the production registry and observe text at GPUI's glyph boundary.
//! The shared recorder uses NoopTextSystem; it reads no desktop pixels or windows.
use super::*;
use hbs_project::{knowledge::CardState, selection::SelectionTarget};

const CSV: &str =
    "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeAssemblyOnly,,0,FAKE\n";

fn recorded_app() -> (TestAppContext, Arc<paint::TextPaint>) {
    let paint = Arc::new(paint::TextPaint::default());
    let cx =
        TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, paint.clone());
    (cx, paint)
}

fn assert_text(paint: &paint::TextPaint, expected: &str) {
    let lines = paint.painted();
    assert!(
        lines.iter().any(|line| line.contains(expected)),
        "missing painted text {expected:?}: {lines:?}"
    );
}

fn reveal_panels(test: &Test, cx: &mut TestAppContext) {
    let mut visual = VisualTestContext::from_window(test.main.into(), cx);
    visual.simulate_resize(size(px(3000.), px(1500.)));
    test.main
        .update(cx, |shell, window, cx| {
            window.activate_window();
            shell
                .set_preferred(
                    Region::Right,
                    hbs_shell::PreferredSize::WidthRem(50.),
                    window,
                    cx,
                )
                .unwrap();
            shell
                .set_preferred(
                    Region::Bottom,
                    hbs_shell::PreferredSize::HeightRem(24.),
                    window,
                    cx,
                )
                .unwrap();
        })
        .unwrap();
    test.draw(cx);
    test.main
        .read_with(cx, |shell, cx| {
            let frame = shell.frame();
            for (region, panel) in [(Region::Right, "command"), (Region::Bottom, "problems")] {
                assert!(frame.regions[region.index()].is_some());
                assert_eq!(frame.active_panels[region.index()].as_deref(), Some(panel));
            }
            let views = &cx.global::<Studio>().views;
            assert!(views.command.is_some());
            assert!(views.problems.is_some());
        })
        .unwrap();
    // The kit exposes a selector for this painted control. Panel/label IDs are
    // not selectors; their submitted text is checked through TextPaint below.
    assert!(visual.debug_bounds("inspect-label").is_some());
}

#[test]
fn missing_hilbench_path_starts_and_paints_both_registered_panels_without_queries() {
    let (mut cx, paint) = recorded_app();
    let tree = fixture::Sandbox::default();
    let missing = tree.0.join("FAKE-missing.exe");
    assert!(!missing.exists());
    let settings = format!(
        r#"{{"hilbench_path":"{}"}}"#,
        missing.to_str().unwrap().replace('\\', "\\\\")
    );
    let test = cx.foreground_executor().clone().block_test(Test::with_tree(
        &mut cx,
        tree,
        Some(&settings),
        false,
    ));
    reveal_panels(&test, &mut cx);
    assert!(test.queries.calls().is_empty());
    assert_text(&paint, "명령 설명");
    assert_text(&paint, "검사");
    assert_text(&paint, "보일 문서 없음");
    assert_eq!(cx.windows(), vec![test.main.into()]);
}

#[test]
fn registered_command_reads_the_studio_supply_and_injected_selected_command() {
    let (mut cx, paint) = recorded_app();
    let test = cx
        .foreground_executor()
        .clone()
        .block_test(Test::new(&mut cx, Some("{}"), false));
    let operation = cx.update(|cx| {
        cx.global::<Studio>()
            .settings
            .read(cx)
            .submit(SettingsCommand::Set(
                SettingKey::Hilbench,
                Some(hbs_project::settings::SettingValue::Path(
                    test.tree.0.join("FAKE-a.exe").to_str().unwrap().into(),
                )),
            ))
    });
    cx.foreground_executor().block_test(operation).unwrap();
    let path = test.tree.0.join("FAKE-command.csv");
    fs::write(&path, CSV).unwrap();
    let open = test
        .workspace
        .update(&mut cx, |workspace, cx| workspace.open_path(path, cx));
    cx.foreground_executor().block_test(open).unwrap();
    reveal_panels(&test, &mut cx);
    for query in KnowledgeQuery::ALL {
        assert_eq!(test.queries.calls().last().unwrap().1, query);
        if query == KnowledgeQuery::Catalog {
            let catalog = std::str::from_utf8(fixture::bytes(query, true))
                .unwrap()
                .replace("ExpectCanRx", "FakeAssemblyOnly");
            test.queries.respond(catalog.as_bytes());
        } else {
            test.queries.succeed(true);
        }
        test.draw(&mut cx);
    }
    cx.update(|cx| {
        let workspace = test.workspace.read(cx);
        let document = workspace.visible().unwrap().read(cx).snapshot().clone();
        let selection = workspace.project().unwrap().read(cx).selection().clone();
        selection.update(cx, |selection, cx| {
            selection.select(
                document.stamp,
                document.document.clone(),
                SelectionTarget::Row(document.document.rows()[0].id),
                cx,
            );
        });
    });
    test.draw(&mut cx);
    assert_text(&paint, "명령 이름: FakeAssemblyOnly");
    assert_text(&paint, "허용 Params 키: 빈 목록 (0개)");
    assert_text(&paint, "대역 fake-query-complete");
    assert_text(&paint, "연동 미검증");
    // No assembly code requests cards. The selected registered panel must have
    // issued its request on Studio's very entity, not a second supply/backend.
    cx.read(|cx| {
        let supply = cx.global::<Studio>()._knowledge.read(cx);
        assert_eq!(supply.card_snapshot().state, CardState::Failed);
        let result = supply.card_snapshot().result.as_ref().unwrap();
        assert_eq!(result.request.command.as_ref(), "FakeAssemblyOnly");
        assert!(Arc::ptr_eq(
            &result.request.knowledge,
            supply.snapshot().loaded.as_ref().unwrap()
        ));
        assert!(
            test.workspace
                .read(cx)
                .project()
                .unwrap()
                .read(cx)
                .run()
                .is_some()
        );
    });
    assert_eq!(test.queries.calls().len(), 3);
}

#[test]
fn registered_problems_paints_studio_revision_and_connection_reason_with_run() {
    let (mut cx, paint) = recorded_app();
    let test = cx
        .foreground_executor()
        .clone()
        .block_test(Test::new(&mut cx, Some("{}"), false));
    let path = test.tree.0.join("FAKE-problems.csv");
    fs::write(&path, CSV).unwrap();
    let open = test
        .workspace
        .update(&mut cx, |workspace, cx| workspace.open_path(path, cx));
    cx.foreground_executor().block_test(open).unwrap();
    reveal_panels(&test, &mut cx);
    assert_text(&paint, "Studio 검사");
    assert_text(&paint, "현재(기준 r0)");
    assert_text(&paint, "명시한 waitTime:");
    assert_text(&paint, "판정할 수 없음 1");
    assert_text(&paint, "사용 불가(연결): 연결 안 됨");
    assert_text(&paint, "상태 표시줄의 hilbench 항목에서 연결");
    assert_text(&paint, "결과 없음 · 연동 미검증");
    let mut visual = VisualTestContext::from_window(test.main.into(), &cx);
    cx.update(|cx| {
        let workspace = test.workspace.read(cx);
        let document = workspace.visible().unwrap().read(cx).snapshot().clone();
        let selection = workspace.project().unwrap().read(cx).selection().clone();
        selection.update(cx, |selection, cx| {
            selection.select(
                document.stamp,
                document.document.clone(),
                SelectionTarget::Row(document.document.rows()[0].id),
                cx,
            );
        });
    });
    test.draw(&mut cx);
    let edit = visual.debug_bounds("source-button-8").unwrap();
    visual.simulate_click(edit.center(), Modifiers::none());
    test.draw(&mut cx);
    assert!(visual.debug_bounds("source-input").is_some());
    visual.simulate_keystrokes("ctrl-a");
    visual.simulate_input("broken,FAKE,row");
    visual.simulate_keystrokes("enter");
    test.draw(&mut cx);
    assert_text(&paint, "현재(기준 r1)");
    cx.read(|cx| {
        let workspace = test.workspace.read(cx);
        assert!(workspace.project().unwrap().read(cx).run().is_some());
        assert!(
            workspace
                .visible()
                .unwrap()
                .read(cx)
                .snapshot()
                .document
                .source()
                .contains("broken,FAKE,row")
        );
    });
    assert!(test.queries.calls().is_empty());
}

#[test]
fn registered_connection_opens_one_run_without_queries_and_drives_inspection_availability() {
    use hbs_project::{
        connection::ConnectionStatus,
        inspection::{InspectionAvailability, InspectionUnavailable},
        settings::SettingValue,
    };
    use std::sync::atomic::{AtomicUsize, Ordering};

    let (mut cx, paint) = recorded_app();
    let tree = fixture::Sandbox::default();
    let project_root = tree.0.join("FAKE-project");
    fs::create_dir(&project_root).unwrap();
    let path = project_root.join("FAKE-inspect.csv");
    fs::write(&path, CSV).unwrap();
    let locations = SettingsLocations {
        settings_directory: Ok(tree.0.join("settings")),
        local_app_data: Ok(tree.0.join("FAKE-local")),
    };
    let queries = fixture::Queries::default();
    let backend = queries.clone();
    let peer = connection_fixture::Peer::default();
    let injected = peer.clone();
    let opens = Arc::new(AtomicUsize::new(0));
    let opened = opens.clone();
    let workspace = cx.new(|_| Workspace::default());
    let startup = cx.update(|cx| {
        initialize(
            cx,
            async move { locations },
            workspace.clone(),
            move |settings, workspace, cx| {
                KnowledgeSupply::with_backend(settings, workspace, Arc::new(backend), cx)
            },
            move |settings, workspace, knowledge, locations, cx| {
                ConnectionService::with_backend(
                    settings,
                    workspace,
                    knowledge,
                    locations,
                    Arc::new(move || {
                        opened.fetch_add(1, Ordering::SeqCst);
                        Box::new(injected.clone())
                    }),
                    cx,
                )
            },
            create_conversation,
            |_| {},
        )
    });
    let (main, _) = cx.foreground_executor().block_test(startup).unwrap();
    let test = Test {
        main,
        workspace,
        queries,
        quit: Rc::new(Cell::new(0)),
        tree,
    };
    assert_eq!(opens.load(Ordering::SeqCst), 0);
    let open = test
        .workspace
        .update(&mut cx, |workspace, cx| workspace.open_path(path, cx));
    cx.foreground_executor().block_test(open).unwrap();
    reveal_panels(&test, &mut cx);
    assert!(test.queries.calls().is_empty());
    assert_eq!(peer.connections(), 0);
    assert_eq!(opens.load(Ordering::SeqCst), 1);
    let connection = cx.read(|cx| cx.global::<Studio>()._connection.clone());
    let run = cx.read(|cx| {
        let project_run = test
            .workspace
            .read(cx)
            .project()
            .unwrap()
            .read(cx)
            .run()
            .unwrap();
        assert_eq!(Some(project_run), connection.read(cx).run());
        assert!(project_run.read(cx).storage_error().is_none());
        project_run.clone()
    });
    let document_id = cx.read(|cx| {
        test.workspace
            .read(cx)
            .visible()
            .unwrap()
            .read(cx)
            .snapshot()
            .stamp
            .document_id()
            .clone()
    });
    let inspections = run.update(&mut cx, |run, cx| run.inspections(cx));
    cx.read(|cx| {
        assert!(matches!(
            inspections
                .read(cx)
                .state(&document_id)
                .unwrap()
                .availability,
            InspectionAvailability::Unavailable(InspectionUnavailable::Connection(_))
        ));
        assert!(cx.global::<Studio>().views.connection.is_some());
    });
    assert_text(&paint, "hilbench");
    assert_text(&paint, "상태 표시줄의 hilbench 항목에서 연결");
    let settings = cx.read(|cx| cx.global::<Studio>().settings.clone());
    let setting = cx.read(|cx| {
        settings.read(cx).submit(SettingsCommand::Set(
            SettingKey::Hilbench,
            Some(SettingValue::Path(
                test.tree.0.join("FAKE-a.exe").to_str().unwrap().into(),
            )),
        ))
    });
    cx.foreground_executor().block_test(setting).unwrap();
    test.draw(&mut cx);
    for _ in 0..3 {
        test.queries.succeed(true);
        test.draw(&mut cx);
    }
    assert_eq!(test.queries.calls().len(), 3);
    assert_eq!(peer.connections(), 0);
    assert_text(&paint, "연결 안 됨");
    let mut visual = VisualTestContext::from_window(test.main.into(), &cx);
    let connect = visual.debug_bounds("connection-connect-label").unwrap();
    visual.simulate_click(connect.center(), Modifiers::none());
    test.draw(&mut cx);
    assert_eq!(peer.connections(), 1);
    assert_eq!(test.queries.calls().len(), 3);
    assert_text(&paint, "연결됨");
    assert_text(&paint, "대역 fake-query-complete");
    cx.read(|cx| {
        assert!(matches!(
            connection.read(cx).snapshot().status,
            ConnectionStatus::Connected
        ));
        assert!(matches!(
            inspections
                .read(cx)
                .state(&document_id)
                .unwrap()
                .availability,
            InspectionAvailability::Available
        ));
        let supply = cx.global::<Studio>()._knowledge.read(cx);
        assert!(Arc::ptr_eq(
            inspections.read(cx).knowledge().unwrap(),
            supply.snapshot().loaded.as_ref().unwrap(),
        ));
    });
    assert_text(&paint, "검사 요청 가능");
    // Hidden panels do not own the connection lifetime. Cooperative teardown
    // releases the state-directory lease before this target sandbox is removed.
    test.main
        .update(&mut cx, |shell, window, cx| {
            shell.set_open(Region::Bottom, false, window, cx);
        })
        .unwrap();
    test.draw(&mut cx);
    assert_eq!(peer.connections(), 1);
    test.workspace
        .update(&mut cx, |workspace, cx| workspace.set_project(None, cx));
    test.draw(&mut cx);
    let released_run = run.downgrade();
    cx.update(|cx| {
        assert!(connection.read(cx).run().is_none());
        // Drop retained test handles inside App::update so GPUI drains entity
        // releases before the test executor finishes cooperative task teardown.
        drop(inspections);
        drop(run);
    });
    cx.run_until_parked();
    assert!(released_run.upgrade().is_none());
}
