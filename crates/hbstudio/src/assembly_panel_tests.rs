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
                .is_none()
        );
    });
    assert_eq!(test.queries.calls().len(), 3);
}

#[test]
fn registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run() {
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
    assert_text(&paint, "사용 불가(실행 서비스가 열리지 않음)");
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
        assert!(workspace.project().unwrap().read(cx).run().is_none());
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
