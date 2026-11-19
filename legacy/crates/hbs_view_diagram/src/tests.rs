#![allow(clippy::unwrap_used, clippy::expect_used)] // Headless contract assertions.
use super::*;
use gpui::{Entity, Focusable, Render, TestAppContext, VisualTestContext, prelude::*, px, size};
use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Evidence, EvidenceKind, Knowledge, Versions,
    WaitBehavior,
};
use hbs_doc::{Column, Document, Edit};
use hbs_plan::calculate_analysis;
use hbs_project::{
    selection::{Presence, SelectionTarget},
    service::{DocumentCommand, OpenDocument, Project},
    workspace::Workspace,
};
use hbs_ui::{FocusRegion, UiAppearance, install_text_input_keymap};
use std::{
    cell::RefCell,
    fs,
    future::Future,
    path::PathBuf,
    pin::pin,
    rc::Rc,
    sync::Arc,
    task::{Poll, Waker},
};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
fn id(value: &str) -> ContractId {
    ContractId::new(value).unwrap()
}
fn catalog() -> Catalog {
    let mut commands = Vec::new();
    for (name, kind, evidence) in [
        ("A", Some(CommandKind::Action), None),
        (
            "E",
            Some(CommandKind::Expect),
            Some(EvidenceKind::ReceptionWindow),
        ),
        (
            "S",
            Some(CommandKind::Expect),
            Some(EvidenceKind::StateCapture),
        ),
        (
            "D",
            Some(CommandKind::Expect),
            Some(EvidenceKind::StoredResult),
        ),
        ("W", Some(CommandKind::Wait), None),
        ("C", Some(CommandKind::Action), None),
        ("N", Some(CommandKind::Expect), None),
        (
            "O",
            Some(CommandKind::Expect),
            Some(EvidenceKind::Other("FAKE-OTHER".into())),
        ),
        ("U", None, None),
    ] {
        let mut command = Command::new(name, Evidence::unverified(id("HC-159")));
        if let Some(kind) = kind {
            command.kind = Knowledge::unverified(kind, id("HC-154"));
        }
        if let Some(evidence) = evidence {
            command.evidence_kind = Knowledge::unverified(evidence, id("HC-190"));
        }
        if name == "C" {
            command.wait_behavior = Knowledge::unverified(
                WaitBehavior::Conditional {
                    timeout_param: "limit".into(),
                },
                id("HC-213"),
            );
        }
        commands.push(command);
    }
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    )
}
fn prepared(rows: &str) -> PreparedDiagram {
    prepare_analysis(&calculate_analysis(
        &Document::from_text(&format!("{HEADER}{rows}")),
        Some(&catalog()),
    ))
}
fn slots(data: &PreparedDiagram) -> Vec<&DiagramRow> {
    data.rows
        .iter()
        .filter(|row| row.kind == DiagramRowKind::Slot)
        .map(AsRef::as_ref)
        .collect()
}
fn lines(data: &PreparedDiagram) -> Vec<&DiagramRow> {
    data.rows
        .iter()
        .filter(|row| matches!(row.target, SelectionTarget::Row(_)))
        .map(AsRef::as_ref)
        .collect()
}

#[test]
fn numeric_slot_order_nonadjacent_actions_and_both_gap_scopes() {
    let data = prepared(
        "2,3,A,,300,three\n1,2,A,,1,two\n2,1,A,,20,first\n2,3,A,,100,four\n3,,A,,1,tc gap\n,,A,,1,global gap\n",
    );
    // 문서 03 §1 L8–9, HC-149; brief decision 3.
    let keys: Vec<_> = slots(&data).iter().map(|row| row.target).collect();
    assert_eq!(
        keys,
        vec![
            SelectionTarget::Slot(hbs_doc::SlotKey { tc: 1, sequence: 2 }),
            SelectionTarget::Slot(hbs_doc::SlotKey { tc: 2, sequence: 1 }),
            SelectionTarget::Slot(hbs_doc::SlotKey { tc: 2, sequence: 3 })
        ]
    );
    assert!(data.incomplete_order);
    assert!(
        data.rows
            .iter()
            .any(|row| row.target == SelectionTarget::TestCase(3)
                && row.annotation.contains("순서가 불완전함"))
    );
    let unplaced: Vec<_> = data
        .rows
        .iter()
        .filter(|row| row.kind == DiagramRowKind::Unplaced)
        .collect();
    assert_eq!(unplaced.len(), 2);
    assert!(unplaced[0].annotation.contains("Sequence"));
    assert!(unplaced[1].annotation.contains("TC#"));
    assert!(lines(&data).iter().all(|row| row.ordinal.is_none()));
    let data = prepared("2,3,A,,300,first\n1,1,A,,1,middle\n2,3,A,,100,last\n");
    assert_eq!(
        lines(&data)
            .iter()
            .map(|row| (row.title.as_ref(), row.ordinal))
            .collect::<Vec<_>>(),
        vec![
            ("1 → 줄 3", Some(1)),
            ("1 → 줄 2", Some(1)),
            ("2 → 줄 4", Some(2))
        ]
    );
}

#[test]
fn unplaced_scope_reasons_name_the_affected_test_cases() {
    for (unplaced, scope) in [("x,1,A,,1,\n", "전체 TC 범위"), ("1,x,A,,1,\n", "TC 1")] {
        let data = prepared(&format!("1,1,A,,300,\n{unplaced}"));
        let slot = slots(&data)[0];
        assert!(slot.annotation.contains(&format!(
            "공유 관측: 미확정 — 자리 못 정한 행의 영향({scope}); 미배치 행 참조"
        )));
        assert!(!slot.annotation.contains("AllTestCases"));
        assert!(!slot.annotation.contains("TestCase("));
    }
}

#[test]
fn ambiguous_command_candidates_keep_catalog_positions_in_readable_text() {
    let catalog = Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![
            Command::new("FAKE-DUPLICATE", Evidence::unverified(id("HC-159"))),
            Command::new("FAKE-OTHER", Evidence::unverified(id("HC-159"))),
            Command::new("FAKE-DUPLICATE", Evidence::unverified(id("HC-159"))),
        ],
    );
    let document = Document::from_text(&format!("{HEADER}1,1,FAKE-DUPLICATE,,300,\n"));
    let data = prepare_analysis(&calculate_analysis(&document, Some(&catalog)));
    let row = lines(&data)[0];
    assert_eq!(row.kind, DiagramRowKind::Undetermined);
    assert!(row.details.iter().any(|text| text.as_ref()
        == "분류: 미확정 — 줄 2: 명령 후보가 여럿: 명령 지식 항목 번호(0부터) 0, 2"));
    assert!(!row.annotation.contains("[0, 2]"));
}

#[test]
fn relation_order_reason_names_the_test_case_and_slot() {
    let text = labels::issues(
        &[hbs_plan::Issue {
            row: None,
            reason: hbs_plan::Reason::RelationSlotOrderUnspecified(hbs_plan::SlotKey {
                tc: 2,
                sequence: 3,
            }),
        }],
        &std::collections::HashMap::new(),
    );
    assert_eq!(text, "슬롯 내부 관계 순서 미확정: TC 2 / 슬롯 3");
}

#[test]
fn detailed_classifications_use_korean_display_labels() {
    let data = prepared("1,1,A,,300,\n1,1,E,,300,\n1,2,W,waitTime=100,0,\n");
    let rows = lines(&data);
    assert_eq!(rows.len(), 3);
    for (row, expected) in rows.iter().zip([
        "분류: 동작(Action)",
        "분류: 기대 결과 확인(Expect)",
        "분류: 대기(Wait)",
    ]) {
        assert!(row.details.iter().any(|text| text.as_ref() == expected));
    }
}

#[test]
fn four_observation_rules_tied_winners_and_unknowns() {
    let data = prepared(
        "1,1,A,,100,\n1,1,A,,300,\n1,1,A,,300,\n1,1,E,,1000,\n1,2,E,,20,\n1,2,E,,40,\n1,3,A,,0,\n1,3,E,,900,\n1,4,A,,0,\n1,5,U,,80,\n",
    );
    let slots = slots(&data);
    // 문서 03 §1 L14–20: 300 maximum (ties), Expect-only 40, minimum 5,
    // and no extra shared wait. Unknown classification never creates zero.
    assert!(slots[0].annotation.contains("계획 공유 관측 300 ms"));
    assert!(slots[0].annotation.contains("Action 최댓값 · 결정 줄 3, 4"));
    assert!(slots[1].annotation.contains("계획 공유 관측 40 ms"));
    assert!(slots[1].annotation.contains("Expect-only 최장"));
    assert!(slots[2].annotation.contains("계획 공유 관측 5 ms"));
    assert!(
        slots[3]
            .annotation
            .contains("추가 공유 대기 없음(inline 동작은 수행)")
    );
    assert!(!slots[3].annotation.contains("0 ms"));
    assert!(slots[4].annotation.contains("미확정"));
    assert!(slots[4].annotation.contains("분류 제공 안 됨"));
}

#[test]
fn direct_wait_blocks_conditional_dashes_and_invalid_inputs_remain_separate() {
    let data = prepared(
        "1,1,W,waitTime=50,100,\n1,2,W,waitTime=100,0,\n1,3,W,waitTime=,0,\n1,4,W,waitTime=bad,0,\n1,5,W,waitTime=0,0,\n1,6,W,waitTime=-1,0,\n1,7,C,limit=250,0,\n1,8,C,limit=,0,\n1,9,W,,60,\n",
    );
    let rows = lines(&data);
    // 문서 03 §3 L43–49 and hbs_plan.md §6.1: independent facts, no sum.
    assert_eq!(
        rows[0].graphics,
        vec![Graphic::DirectWait {
            millis: 50,
            source: hbs_plan::DirectWaitSource::ExplicitParam
        }]
    );
    assert!(slots(&data)[0].annotation.contains("계획 공유 관측 100 ms"));
    assert_eq!(
        rows[1].graphics,
        vec![Graphic::DirectWait {
            millis: 100,
            source: hbs_plan::DirectWaitSource::ExplicitParam
        }]
    );
    // 문서 03 §3 L46–47: a zero shared cycle does not erase the direct wait.
    let zero_cycle_slot = slots(&data)[1];
    assert_eq!(
        zero_cycle_slot.target,
        SelectionTarget::Slot(hbs_doc::SlotKey { tc: 1, sequence: 2 })
    );
    assert!(!zero_cycle_slot.annotation.contains("0 ms"));
    assert!(zero_cycle_slot.annotation.contains("추가 공유 대기 없음"));
    for row in &rows[2..6] {
        assert!(row.graphics.is_empty());
        assert!(row.annotation.contains("미확정"));
    }
    assert!(rows[2].annotation.contains("비어 있음"));
    assert!(rows[3].annotation.contains("숫자 표기"));
    assert!(rows[4].annotation.contains("양수가 아님"));
    assert_eq!(
        rows[6].graphics,
        vec![Graphic::ConditionalWait { maximum: 250 }]
    );
    assert!(rows[6].annotation.contains("더 짧을 수 있음"));
    assert!(rows[7].annotation.contains("최대값이 비어 있음"));
    assert_eq!(
        rows[8].graphics,
        vec![Graphic::DirectWait {
            millis: 60,
            source: hbs_plan::DirectWaitSource::WindowTime
        }]
    );
    assert_eq!(data.unknown_waits, 7);
}

#[test]
fn three_evidence_shapes_have_no_judgment_or_invented_capture_timestamp() {
    let data = prepared(
        "1,1,A,,300,\n1,1,E,,1000,\n1,1,S,,1000,\n1,1,D,,1000,\n1,2,N,,20,\n1,3,O,,20,\n1,4,U,,20,\n1,5,A,,bad,\n1,5,E,,20,\n",
    );
    let rows = lines(&data);
    // 문서 03 §4 L55–59 / HC-063,064,205,206.
    assert_eq!(
        rows[1].graphics,
        vec![Graphic::Reception { start: 0, end: 300 }]
    );
    assert_eq!(rows[2].graphics, vec![Graphic::NearEnd { window_end: 300 }]);
    assert_eq!(rows[3].graphics, vec![Graphic::StoredConnection]);
    assert!(rows[3].annotation.contains("시각 없음"));
    for row in &rows[1..4] {
        assert!(row.annotation.contains("판정 시점 미정"));
    }
    for row in &rows[4..] {
        assert!(row.graphics.is_empty());
    }
    assert!(rows[4].annotation.contains("증거 종류 제공 안 됨"));
    assert!(rows[5].annotation.contains("FAKE-OTHER"));
    assert!(rows[8].annotation.contains("관측 창 미확정"));
    for row in &data.rows {
        assert!(!row.annotation.contains("PASS"));
        assert!(!row.annotation.contains("FAIL"));
        assert!(!row.annotation.contains("확인됨"));
        for graphic in &row.graphics {
            if graphic.label().contains(" ms") {
                assert!(graphic.label().contains("계획"));
            }
        }
    }
}

#[test]
fn absent_and_empty_catalogs_are_distinct_and_names_are_never_guessed() {
    let doc = Document::from_text(&format!("{HEADER}1,1,WaitForCanSleep,timeout=100,300,\n"));
    let absent = prepare_analysis(&calculate_analysis(&doc, None));
    let empty = Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![],
    );
    let empty = prepare_analysis(&calculate_analysis(&doc, Some(&empty)));
    assert_eq!(
        absent.catalog_status.as_deref(),
        Some("명령 지식 없음: 분류·창·증거를 정할 수 없음")
    );
    assert_eq!(
        empty.catalog_status.as_deref(),
        Some("명령 지식에 조회할 명령이 없음")
    );
    for data in [&absent, &empty] {
        assert_eq!(lines(data)[0].kind, DiagramRowKind::Undetermined);
        assert!(lines(data)[0].graphics.is_empty());
    }
}

#[test]
fn exact_decoded_cells_raw_source_and_detailed_provenance_are_retained() {
    let data = prepared("1,1,\"  A  \",,300,\"  한글, 인용 \"\"값\"\"  \"\n1,2,E,,300,\n");
    let rows = lines(&data);
    // Brief decision 11, 문서 02 §5 L80: decoded text retains spaces and quotes.
    assert_eq!(rows[0].command.as_deref(), Some("  A  "));
    assert_eq!(
        rows[0].description.as_deref(),
        Some("  한글, 인용 \"값\"  ")
    );
    assert!(rows[0].annotation.contains("둘레 공백"));
    let details = (0..rows[1].detail_count())
        .map(|i| rows[1].detail(i).unwrap().as_ref())
        .collect::<Vec<_>>()
        .join("\n");
    for required in [
        "분류",
        "WindowTime",
        "대기 성격",
        "증거 종류",
        "규칙:",
        "HC-154",
        "HC-190",
        "HC-205",
        "연동 미검증",
        "원문:",
        "공유 관측",
    ] {
        assert!(details.contains(required), "{required}");
    }
}

fn specimen(
    analysis: Arc<hbs_plan::Analysis>,
    cx: &mut TestAppContext,
) -> (Entity<DiagramPanel>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_diagram_keymap(cx);
        install_text_input_keymap(cx).unwrap();
    });
    let (view, cx) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let region = FocusRegion::new(0, cx);
        let panel = DiagramPanel::from_analysis(
            analysis,
            "가짜 명령 지식 — 개발용 견본",
            appearance,
            region,
            window,
            cx,
        );
        window.focus(&panel.focus_handle(cx), cx);
        panel
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.run_until_parked();
    (view, cx)
}

#[gpui::test]
fn ten_thousand_rows_construct_only_visible_range_at_start_middle_and_end(cx: &mut TestAppContext) {
    let mut source = HEADER.to_owned();
    for index in 1..=10_000 {
        source.push_str(&format!("1,{index},A,,300,가짜 행\n"));
    }
    let analysis = Arc::new(calculate_analysis(
        &Document::from_text(&source),
        Some(&catalog()),
    ));
    let (view, cx) = specimen(analysis, cx);
    for index in [0, 10_000, 20_000] {
        view.update(cx, |panel, cx| {
            panel
                .list
                .update(cx, |list, cx| list.select(index, cx).unwrap())
        });
        cx.run_until_parked();
        view.read_with(cx, |panel, cx| {
            let frame = panel.list.read(cx).frame();
            assert_eq!(panel.prepared().unwrap().rows.len(), 20_001);
            assert!(frame.constructed > 0 && frame.constructed < 40, "{frame:?}");
            assert!(frame.constructed <= frame.painted.len() + 4);
            assert!(frame.painted.iter().any(|(painted, _)| *painted == index));
            assert!(panel.frame().rows.len() < 40);
        });
    }
}

#[gpui::test]
fn keys_jump_headings_and_details_use_region_focus_without_reserved_keys(cx: &mut TestAppContext) {
    let analysis = Arc::new(calculate_analysis(
        &Document::from_text(&format!("{HEADER}1,1,A,,300,\n1,2,E,,20,\n2,1,A,,0,\n")),
        Some(&catalog()),
    ));
    let (view, cx) = specimen(analysis, cx);
    cx.simulate_keystrokes("home alt-down");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(1)
    );
    cx.simulate_keystrokes("alt-down");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(3)
    );
    cx.simulate_keystrokes("alt-pagedown");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(5)
    );
    cx.simulate_keystrokes("alt-pageup alt-down alt-enter escape");
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .list
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        )
    });
    cx.simulate_keystrokes("tab enter");
    assert!(
        cx.debug_bounds("diagram-facts").is_some(),
        "Enter on the button must open facts, not choose a row"
    );
    cx.simulate_keystrokes("escape");
    for key in KEYMAP {
        assert!(!["f5", "f6", "f9", "f10", "f11"].contains(&key));
        assert!(!key.starts_with("ctrl-alt"));
    }
    assert_eq!(DIAGRAM_CONTEXT, "HbsDiagram");
}

struct Tree {
    root: PathBuf,
}
impl Tree {
    fn new(source: &str) -> Self {
        // Atomic create_dir + collision retry prevents reusing an earlier test's
        // directory. Only the freshly created folder is ever removed (TS-12).
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let mut suffix = 0u64;
        loop {
            let root = base.join(format!("t066-diagram-{}-{suffix}", std::process::id()));
            match fs::create_dir(&root) {
                Ok(()) => {
                    fs::write(root.join("fake.csv"), source).unwrap();
                    return Self { root };
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => suffix += 1,
                Err(error) => panic!("test folder: {error}"),
            }
        }
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }
}
fn completed<T>(future: impl Future<Output = T>) -> T {
    let waker = Waker::noop();
    match pin!(future)
        .as_mut()
        .poll(&mut std::task::Context::from_waker(waker))
    {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("test executor did not finish the requested operation"),
    }
}
fn opened(tree: &Tree, cx: &mut TestAppContext) -> (Entity<Project>, Entity<OpenDocument>) {
    let project = cx.new(|cx| Project::new(tree.root.clone(), cx));
    project.update(cx, |project, cx| {
        project.set_catalog(Some(Arc::new(catalog())), cx)
    });
    let task = project.update(cx, |project, cx| project.open("fake.csv".into(), cx));
    cx.run_until_parked();
    let document = completed(task).unwrap();
    (project, document)
}

#[gpui::test]
fn shared_row_slot_tc_selection_external_highlight_missing_and_document_release(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,\n1,2,E,,20,\n"));
    let (project, document) = opened(&tree, cx);
    cx.update(|cx| {
        install_diagram_keymap(cx);
        install_text_input_keymap(cx).unwrap();
    });
    let (view, cx) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let region = FocusRegion::new(0, cx);
        let panel = DiagramPanel::new(
            project.clone(),
            Some(document.clone()),
            appearance,
            region,
            window,
            cx,
        );
        window.focus(&panel.focus_handle(cx), cx);
        panel
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.run_until_parked();
    for (keys, index) in [("home enter", 0), ("down enter", 1), ("down enter", 2)] {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        view.read_with(cx, |panel, cx| {
            let selection = project.read(cx).selection().read(cx).selection().unwrap();
            assert_eq!(
                selection.target,
                panel.prepared().unwrap().rows[index].target
            );
            assert_eq!(selection.stamp, document.read(cx).snapshot().stamp);
            assert_eq!(selection.presence, Presence::Present);
            assert_eq!(panel.highlighted(), Some(index));
        });
    }
    let bounds = view.read_with(cx, |panel, _| {
        panel
            .frame()
            .rows
            .iter()
            .find(|paint| paint.index == 0)
            .unwrap()
            .bounds
    });
    cx.simulate_click(
        gpui::point(bounds.left() + px(4.), bounds.top() + px(4.)),
        gpui::Modifiers::none(),
    );
    cx.run_until_parked();
    assert_eq!(
        project.read_with(cx, |p, cx| p
            .selection()
            .read(cx)
            .selection()
            .unwrap()
            .target),
        SelectionTarget::TestCase(1)
    );
    cx.simulate_resize(size(px(1440.), px(280.)));
    let row = document.read_with(cx, |doc, _| doc.snapshot().document.rows()[1].id);
    cx.update(|_, cx| {
        let snapshot = document.read(cx).snapshot().clone();
        project
            .read(cx)
            .selection()
            .clone()
            .update(cx, |selection, cx| {
                selection.select(
                    snapshot.stamp.clone(),
                    snapshot.document.clone(),
                    SelectionTarget::Row(row),
                    cx,
                )
            });
    });
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |panel, _| panel.highlighted()), Some(4));
    view.read_with(cx, |panel, cx| {
        let frame = panel.list.read(cx).frame();
        let viewport = frame.viewport.unwrap();
        let selected = frame
            .painted
            .iter()
            .find(|(index, _)| *index == 4)
            .unwrap()
            .1;
        assert!(selected.top() >= viewport.top() && selected.bottom() <= viewport.bottom());
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.simulate_keystrokes("alt-enter");
    assert!(cx.debug_bounds("diagram-facts").is_some());
    let operation = document.read_with(cx, |doc, _| {
        doc.submit(DocumentCommand::Edit {
            base: Some(doc.snapshot().stamp.clone()),
            edits: vec![Edit::Replace {
                span: doc.snapshot().document.row(row).unwrap().span,
                text: String::new(),
            }],
        })
    });
    cx.run_until_parked();
    completed(operation).unwrap();
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .list
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        )
    });
    assert_eq!(view.read_with(cx, |panel, _| panel.highlighted()), None);
    assert_eq!(
        project.read_with(cx, |project, cx| project
            .selection()
            .read(cx)
            .selection()
            .unwrap()
            .presence),
        Presence::Missing
    );
    view.update_in(cx, |panel, window, cx| panel.set_document(None, window, cx));
    assert_eq!(
        view.read_with(cx, |panel, _| panel.state()),
        DiagramState::NoDocument
    );
}

#[gpui::test]
fn project_close_releases_document_and_reload_never_reuses_another_editors_cursor(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,\n"));
    let (project, document) = opened(&tree, cx);
    cx.update(|cx| {
        install_diagram_keymap(cx);
        install_text_input_keymap(cx).unwrap();
    });
    let (view, cx) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let region = FocusRegion::new(0, cx);
        let panel = DiagramPanel::new(
            project.clone(),
            Some(document.clone()),
            appearance,
            region,
            window,
            cx,
        );
        window.focus(&panel.focus_handle(cx), cx);
        panel
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.run_until_parked();
    cx.simulate_keystrokes("home down down alt-enter");
    // A local cursor without a shared selection still cannot cross Editor IDs.
    let reload = document.read_with(cx, |doc, _| doc.submit(DocumentCommand::Reload));
    cx.run_until_parked();
    completed(reload).unwrap();
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        None
    );
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .list
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        )
    });
    let weak = document.downgrade();
    project.update(cx, |project, cx| project.close(&document, cx));
    cx.update(|_, _| drop(document));
    cx.run_until_parked();
    assert!(weak.upgrade().is_none());
    assert_eq!(
        view.read_with(cx, |panel, _| panel.state()),
        DiagramState::NoDocument
    );
    assert!(view.read_with(cx, |panel, _| panel.prepared()).is_none());
}

#[gpui::test]
fn long_exact_description_has_a_tooltip_and_font_extremes_keep_rows_bounded(
    cx: &mut TestAppContext,
) {
    let description = format!("  한글, 인용 \"값\" {}  ", "아주 긴 설명 ".repeat(40));
    let source = format!(
        "{HEADER}1,1,A,,300,\"{}\"\n",
        description.replace('"', "\"\"")
    );
    let (view, cx) = specimen(
        Arc::new(calculate_analysis(
            &Document::from_text(&source),
            Some(&catalog()),
        )),
        cx,
    );
    let bounds = cx.debug_bounds("diagram-description-2").unwrap();
    cx.simulate_mouse_move(bounds.center(), None, gpui::Modifiers::none());
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("tooltip").is_some());
    assert!(view.read_with(cx, |panel, _| {
        panel
            .frame()
            .rows
            .iter()
            .any(|paint| paint.row.description.as_deref() == Some(description.as_str()))
    }));
    for (ui, content) in [
        (
            hbs_ui::metrics::FontSize::MIN,
            hbs_ui::metrics::FontSize::MAX,
        ),
        (
            hbs_ui::metrics::FontSize::MAX,
            hbs_ui::metrics::FontSize::MIN,
        ),
    ] {
        view.update(cx, |panel, cx| panel.set_test_fonts(ui, content, cx));
        cx.run_until_parked();
        let frame = view.read_with(cx, |panel, cx| panel.list.read(cx).frame());
        assert!(frame.viewport.unwrap().size.height > px(0.));
        assert!(frame.constructed <= frame.painted.len() + 4);
        for (_, bounds) in frame.painted {
            assert_eq!(bounds.size.height, px(ui.pixels() * 2.));
        }
    }
}

#[gpui::test]
fn first_result_edit_and_catalog_staleness_block_selection_until_new_display(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,원래 설명\n1,1,E,,1000,\n"));
    let (project, document) = opened(&tree, cx);
    cx.update(|cx| {
        install_diagram_keymap(cx);
        install_text_input_keymap(cx).unwrap();
    });
    let (view, cx) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let region = FocusRegion::new(0, cx);
        let panel = DiagramPanel::new(
            project.clone(),
            Some(document.clone()),
            appearance,
            region,
            window,
            cx,
        );
        // Brief decision 8: no display prepared yet is calculating, not empty.
        assert_eq!(panel.state(), DiagramState::Calculating);
        window.focus(&panel.focus_handle(cx), cx);
        panel
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.run_until_parked();
    cx.simulate_keystrokes("home enter");
    cx.run_until_parked();
    let original = project.read_with(cx, |p, cx| {
        p.selection().read(cx).selection().unwrap().target
    });
    let observed = Rc::new(RefCell::new(Vec::new()));
    let record = observed.clone();
    let weak = view.downgrade();
    let project_for_event = project.clone();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(
            &document,
            move |_, _: &hbs_project::service::DocumentEvent, cx| {
                weak.update_in(cx, |panel, window, cx| {
                    panel.refresh(window, cx);
                    let before = panel.state();
                    // DocumentEvent is delivered in the publication effect cycle, before
                    // the next background calculation can be applied. No sleep/barrier.
                    panel.choose_index(2, window, cx);
                    let target = project_for_event
                        .read(cx)
                        .selection()
                        .read(cx)
                        .selection()
                        .unwrap()
                        .target;
                    record.borrow_mut().push((before, target));
                })
                .unwrap();
            },
        )
    });
    let operation = document.read_with(cx, |doc, _| {
        doc.submit(DocumentCommand::Edit {
            base: Some(doc.snapshot().stamp.clone()),
            edits: vec![Edit::SetCell {
                row: doc.snapshot().document.rows()[0].id,
                column: Column::WindowTime,
                value: "450".into(),
            }],
        })
    });
    cx.run_until_parked();
    completed(operation).unwrap();
    // 문서 03 §1 L14: edited Action maximum becomes 450; old display forbidden.
    assert_eq!(*observed.borrow(), vec![(DiagramState::Stale, original)]);
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.state(), DiagramState::Current);
        assert!(
            slots(&panel.prepared().unwrap())[0]
                .annotation
                .contains("계획 공유 관측 450 ms")
        );
    });
    // New Arc is a different catalog generation, even with equal versions/data.
    cx.update(|window, cx| {
        project.update(cx, |project, cx| {
            project.set_catalog(Some(Arc::new(catalog())), cx)
        });
        view.update(cx, |panel, cx| {
            panel.refresh(window, cx);
            assert_eq!(panel.state(), DiagramState::Stale);
            panel.choose_index(2, window, cx);
            assert_eq!(
                project
                    .read(cx)
                    .selection()
                    .read(cx)
                    .selection()
                    .unwrap()
                    .target,
                original
            );
        });
    });
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, _| panel.state()),
        DiagramState::Current
    );
}

#[gpui::test]
fn actual_paint_records_shapes_axes_source_and_exact_text(cx: &mut TestAppContext) {
    let source = format!(
        "{HEADER}1,1,A,,100,\n1,1,A,,300,\n1,1,E,,1000,수신\n1,1,S,,1000,상태\n1,1,D,,1000,저장\n1,2,W,waitTime=50,100,직접\n1,3,C,limit=250,0,조건\n"
    );
    let (view, cx) = specimen(
        Arc::new(calculate_analysis(
            &Document::from_text(&source),
            Some(&catalog()),
        )),
        cx,
    );
    cx.run_until_parked();
    let frame = view.read_with(cx, |panel, _| panel.frame());
    assert!(!frame.rows.is_empty());
    let rows: Vec<_> = frame.rows.iter().map(|paint| &paint.row).collect();
    // 문서 03 §2 L27–36, §4 L55–59: paint's actual renderer consumes distinct
    // semantic geometry and explicitly labelled relative boundaries.
    for graphic in [
        Graphic::Reception { start: 0, end: 300 },
        Graphic::NearEnd { window_end: 300 },
        Graphic::StoredConnection,
        Graphic::DirectWait {
            millis: 50,
            source: hbs_plan::DirectWaitSource::ExplicitParam,
        },
        Graphic::ConditionalWait { maximum: 250 },
    ] {
        assert!(
            rows.iter().any(|row| row.graphics.contains(&graphic)),
            "{graphic:?}"
        );
    }
    for row in rows {
        if row.kind == DiagramRowKind::Action && row.graphics.is_empty() {
            assert!(row.axis.is_none());
            assert!(!row.annotation.contains("ms"));
        }
        if let Some((start, end)) = &row.axis {
            assert_eq!(start.as_ref(), "계획 0 ms");
            assert_eq!(end.as_ref(), "계획 300 ms");
        }
    }
    assert!(
        frame
            .status
            .iter()
            .any(|text| text.as_ref() == "계획(Studio 계산)")
    );
}

#[gpui::test]
fn workspace_switches_documents_and_projects_without_retaining_closed_documents(
    cx: &mut TestAppContext,
) {
    let first_tree = Tree::new(&format!("{HEADER}1,1,A,,300,first\n"));
    fs::write(
        first_tree.root.join("second.csv"),
        format!("{HEADER}2,1,A,,300,second\n"),
    )
    .unwrap();
    let second_tree = Tree::new(&format!("{HEADER}3,1,A,,300,third\n"));
    let (first_project, first_document) = opened(&first_tree, cx);
    let second_open = first_project.update(cx, |project, cx| project.open("second.csv".into(), cx));
    cx.run_until_parked();
    let second_document = completed(second_open).unwrap();
    let (second_project, third_document) = opened(&second_tree, cx);
    let workspace = cx.new(|_| Workspace::default());
    let (view, cx) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        DiagramPanel::for_workspace(workspace.clone(), appearance, window, cx)
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.run_until_parked();
    assert!(view.read_with(cx, |panel, _| {
        panel
            .frame()
            .status
            .iter()
            .any(|text| text.as_ref() == "보일 문서 없음")
    }));
    workspace.update(cx, |workspace, cx| {
        workspace.set_project(Some(first_project.clone()), cx);
        workspace
            .show_document(Some(first_document.clone()), cx)
            .unwrap();
    });
    cx.run_until_parked();
    for (document, expected_case) in [(&first_document, 1), (&second_document, 2)] {
        workspace.update(cx, |workspace, cx| {
            workspace.show_document(Some(document.clone()), cx).unwrap()
        });
        cx.run_until_parked();
        view.update_in(cx, |panel, window, cx| panel.choose_index(0, window, cx));
        view.read_with(cx, |panel, cx| {
            // T103 decision 6: visible document and the current project's shared selection.
            assert_eq!(panel.state(), DiagramState::Current);
            assert_eq!(
                panel.prepared().unwrap().rows[0].target,
                SelectionTarget::TestCase(expected_case)
            );
            let selection = first_project
                .read(cx)
                .selection()
                .read(cx)
                .selection()
                .unwrap();
            assert_eq!(selection.stamp, document.read(cx).snapshot().stamp);
            assert_eq!(selection.target, SelectionTarget::TestCase(expected_case));
        });
    }
    let closed = second_document.downgrade();
    first_project.update(cx, |project, cx| project.close(&second_document, cx));
    cx.run_until_parked();
    // Closing clears the panel even while another consumer still owns the entity.
    assert_eq!(
        view.read_with(cx, |panel, _| panel.state()),
        DiagramState::NoDocument
    );
    cx.update(|_, _| drop(second_document));
    cx.run_until_parked();
    assert!(closed.upgrade().is_none());
    workspace.update(cx, |workspace, cx| {
        workspace.set_project(Some(second_project.clone()), cx);
        workspace
            .show_document(Some(third_document.clone()), cx)
            .unwrap();
    });
    cx.run_until_parked();
    view.update_in(cx, |panel, window, cx| panel.choose_index(0, window, cx));
    cx.run_until_parked();
    second_project.read_with(cx, |project, cx| {
        let selection = project.selection().read(cx).selection().unwrap();
        assert_eq!(selection.stamp, third_document.read(cx).snapshot().stamp);
        assert_eq!(selection.target, SelectionTarget::TestCase(3));
    });
    first_project.update(cx, |project, cx| {
        project
            .selection()
            .update(cx, |selection, cx| selection.clear(cx));
    });
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |panel, _| panel.highlighted()), Some(0));
    workspace.update(cx, |workspace, cx| workspace.set_project(None, cx));
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, _| panel.state()),
        DiagramState::NoDocument
    );
    assert!(view.read_with(cx, |panel, _| panel.prepared()).is_none());
}

#[gpui::test]
fn stale_render_labels_distinguish_reload_even_when_revision_numbers_match(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,\n"));
    let (project, document) = opened(&tree, cx);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let region = FocusRegion::new(0, cx);
        DiagramPanel::new(
            project.clone(),
            Some(document.clone()),
            appearance,
            region,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    let observed = Rc::new(RefCell::new(Vec::new()));
    let record = observed.clone();
    let weak = view.downgrade();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(
            &document,
            move |_, _: &hbs_project::service::DocumentEvent, cx| {
                weak.update_in(cx, |panel, window, cx| {
                    panel.refresh(window, cx);
                    if panel.state() == DiagramState::Stale {
                        // The publication event runs before new derived/display results.
                        // Record the production render's header at that exact state.
                        drop(panel.render(window, cx));
                        record.borrow_mut().push(panel.frame().status);
                    }
                })
                .unwrap();
            },
        )
    });
    // Reload preserves r0 numerically, but must identify the previous Editor.
    let reload = document.read_with(cx, |document, _| document.submit(DocumentCommand::Reload));
    cx.run_until_parked();
    completed(reload).unwrap();
    let edit = document.read_with(cx, |document, _| {
        document.submit(DocumentCommand::Edit {
            base: Some(document.snapshot().stamp.clone()),
            edits: vec![Edit::SetCell {
                row: document.snapshot().document.rows()[0].id,
                column: Column::Description,
                value: "changed".into(),
            }],
        })
    });
    cx.run_until_parked();
    completed(edit).unwrap();
    // T103 decision 7; hbs_project §10.4 and hbs_doc §6.3.
    let observed = observed.borrow();
    assert_eq!(observed.len(), 2);
    assert!(
        observed[0]
            .iter()
            .any(|text| text.starts_with("낡음(다시 읽기 전, 기준 r0)"))
    );
    assert!(
        observed[1]
            .iter()
            .any(|text| text.starts_with("낡음(기준 r0)"))
    );
    for status in observed.iter().flatten() {
        assert!(!status.contains("Revision("));
        assert!(!status.contains("EditorId"));
    }
}

#[gpui::test]
fn scrollbars_page_keys_and_alt_case_keys_keep_separate_navigation(cx: &mut TestAppContext) {
    let mut source = HEADER.to_owned();
    for case in 1..=3 {
        for slot in 1..=40 {
            source.push_str(&format!("{case},{slot},A,,300,\n"));
        }
    }
    let (view, cx) = specimen(
        Arc::new(calculate_analysis(
            &Document::from_text(&source),
            Some(&catalog()),
        )),
        cx,
    );
    cx.simulate_resize(size(px(1440.), px(500.)));
    cx.run_until_parked();
    cx.simulate_keystrokes("home");
    let page = view.read_with(cx, |panel, cx| {
        let bar = panel.list.read(cx).scrollbar_frame().unwrap();
        // T071: a page is the visible height divided by the fixed 2rem row height.
        (bar.viewport / 32.).floor().max(1.) as usize
    });
    cx.simulate_keystrokes("pagedown");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(page)
    );
    cx.simulate_keystrokes("pageup");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(0)
    );
    cx.simulate_keystrokes("alt-pagedown");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(81)
    );
    cx.simulate_keystrokes("alt-pageup");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(0)
    );
    cx.simulate_keystrokes("down down alt-enter");
    cx.run_until_parked();
    let detail_page = view.read_with(cx, |panel, cx| {
        let list = panel.detail_list.read(cx);
        let bar = list.scrollbar_frame().unwrap();
        (bar.viewport / 32.).floor().max(1.) as usize
    });
    cx.simulate_keystrokes("home pagedown");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.detail_list.read(cx).selected()),
        Some(detail_page)
    );
    cx.simulate_keystrokes("pageup");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.detail_list.read(cx).selected()),
        Some(0)
    );
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(2)
    );
}
