use super::*;
use crate::panel::editing::PreviewPhase;
use hbs_doc::RowId;
use hbs_project::slots::{SlotPreview, SlotPreviewStatus};

pub(super) fn source(document: &Entity<OpenDocument>, cx: &VisualTestContext) -> String {
    document.read_with(cx, |document, _| {
        document.snapshot().document.source().to_owned()
    })
}

pub(super) fn row_id(
    document: &Entity<OpenDocument>,
    index: usize,
    cx: &VisualTestContext,
) -> RowId {
    document.read_with(cx, |document, _| {
        document.snapshot().document.rows()[index].id
    })
}

pub(super) fn choose_item(
    view: &Entity<SlotPanel>,
    target: SelectionTarget,
    kind: SlotRowKind,
    param_index: Option<usize>,
    cx: &mut VisualTestContext,
) {
    let index = view.read_with(cx, |panel, _| {
        panel
            .visible()
            .unwrap()
            .index_of_item(target, kind, param_index)
            .unwrap()
    });
    view.update_in(cx, |panel, window, cx| {
        panel
            .list
            .update(cx, |list, cx| list.select(index, cx).unwrap());
        window.focus(&panel.list.read(cx).focus_handle(cx), cx);
    });
    cx.run_until_parked();
}

pub(super) fn set_value(view: &Entity<SlotPanel>, value: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |panel, window, cx| {
        panel
            .edit
            .value
            .update(cx, |input, cx| input.set_value(value, window, cx).unwrap());
    });
    cx.run_until_parked();
}

pub(super) fn set_key(view: &Entity<SlotPanel>, value: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |panel, window, cx| {
        panel
            .edit
            .key
            .update(cx, |input, cx| input.set_value(value, window, cx).unwrap());
    });
    cx.run_until_parked();
}

pub(super) fn set_command(view: &Entity<SlotPanel>, value: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |panel, window, cx| {
        panel
            .edit
            .combo
            .read(cx)
            .input()
            .update(cx, |input, cx| input.set_value(value, window, cx).unwrap());
    });
    cx.run_until_parked();
}

pub(super) fn ready(
    document: &Entity<OpenDocument>,
    view: &Entity<SlotPanel>,
    cx: &VisualTestContext,
) -> Arc<SlotPreview> {
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Ready
    );
    assert!(view.read_with(cx, |panel, cx| panel.can_apply(cx)));
    document.read_with(cx, |document, _| {
        match &document.slot_preview().unwrap().status {
            SlotPreviewStatus::Ready(preview) => preview.clone(),
            status => panic!("expected Ready preview, got {status:?}"),
        }
    })
}

pub(super) fn apply_with_key(view: &Entity<SlotPanel>, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("ctrl-enter");
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Applied
    );
    assert!(view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()));
}

pub(super) fn undo_with_key(
    document: &Entity<OpenDocument>,
    original: &str,
    cx: &mut VisualTestContext,
) {
    cx.simulate_keystrokes("ctrl-z");
    cx.run_until_parked();
    assert_eq!(source(document, cx), original);
    assert!(!document.read_with(cx, |document, _| document.snapshot().can_undo));
}

#[gpui::test]
fn alias_candidate_keyboard_selection_preserves_spelling_and_one_undo(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,300,original\n");
    let tree = Tree::new(&original);
    let (project, document, workspace) = opened(&tree, cx);
    let mut main = Command::new("FakeMain", Evidence::Confirmed);
    main.kind = Knowledge::known(CommandKind::Action);
    main.aliases = Knowledge::known(vec!["  fAkE별칭🧪  ".into()]);
    project.update(cx, |project, cx| {
        project.set_catalog(
            Some(Arc::new(Catalog::new(
                Versions {
                    runner: Knowledge::NotProvided,
                    catalog: Knowledge::NotProvided,
                    kb: Knowledge::NotProvided,
                },
                vec![main],
            ))),
            cx,
        )
    });
    let (view, cx) = panel(workspace, cx);
    // ComboBox opens on Changed only in an active window. This is the GPUI
    // test platform's window, not a native desktop window (T105 constraints).
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let row = row_id(&document, 0, cx);
    choose_item(&view, SelectionTarget::Row(row), SlotRowKind::Row, None, cx);
    cx.simulate_keystrokes("f2");
    cx.run_until_parked();
    set_command(&view, "별칭", cx);
    view.read_with(cx, |panel, cx| {
        let combo = panel.edit.combo.read(cx);
        assert!(combo.is_open());
        assert_eq!(combo.active_index(), None);
        let frame = combo.frame();
        assert_eq!(frame.rows.len(), 1);
        assert_eq!(frame.rows[0].candidate.label.as_ref(), "  fAkE별칭🧪  ");
        assert_eq!(
            frame.rows[0].candidate.detail.as_deref(),
            Some("명령 FakeMain · alias 1")
        );
        // hbs_catalog §3: Unicode scalar result becomes exact UTF-8 bytes.
        assert_eq!(frame.rows[0].candidate.matches, vec![6..12]);
    });
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    let preview = ready(&document, &view, cx);
    assert_eq!(preview.cells().len(), 1);
    assert_eq!(preview.cells()[0].column, Column::Command);
    assert_eq!(preview.cells()[0].before_value.as_deref(), Ok("A"));
    assert_eq!(
        preview.cells()[0].after_value.as_deref(),
        Ok("  fAkE별칭🧪  ")
    );
    assert_eq!(source(&document, cx), original);
    apply_with_key(&view, cx);
    document.read_with(cx, |document, _| {
        assert_eq!(
            document
                .snapshot()
                .document
                .row(row)
                .unwrap()
                .cell(Column::Command)
                .unwrap()
                .decoded(),
            Ok("  fAkE별칭🧪  ")
        );
    });
    undo_with_key(&document, &original, cx);
}

#[gpui::test]
fn missing_and_empty_knowledge_allow_literal_command_confirmation(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,300,original\n");
    let tree = Tree::new(&original);
    let (project, document, workspace) = opened(&tree, cx);
    project.update(cx, |project, cx| project.set_catalog(None, cx));
    let (view, cx) = panel(workspace, cx);
    let row = row_id(&document, 0, cx);
    for (empty, label) in [(false, "명령 지식 없음"), (true, "명령 지식에 명령이 없음")]
    {
        if empty {
            cx.update(|_, cx| {
                project.update(cx, |project, cx| {
                    project.set_catalog(
                        Some(Arc::new(Catalog::new(
                            Versions {
                                runner: Knowledge::NotProvided,
                                catalog: Knowledge::NotProvided,
                                kb: Knowledge::NotProvided,
                            },
                            Vec::new(),
                        ))),
                        cx,
                    )
                })
            });
            cx.run_until_parked();
        }
        choose_item(&view, SelectionTarget::Row(row), SlotRowKind::Row, None, cx);
        cx.simulate_keystrokes("f2");
        cx.run_until_parked();
        let literal = "  공급되지 않은 명령, \"값\"  ";
        set_command(&view, literal, cx);
        assert_eq!(
            view.read_with(cx, |panel, _| panel.edit.candidate_status.clone())
                .as_deref(),
            Some(label)
        );
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        let preview = ready(&document, &view, cx);
        assert_eq!(preview.cells()[0].after_value.as_deref(), Ok(literal));
        assert_eq!(source(&document, cx), original);
        // T105 decision 10: absent knowledge retains changed cells and the
        // model's uncertainty; it never invents a successful plan outcome.
        assert!(view.read_with(cx, |panel, _| {
            panel
                .editing_frame()
                .status
                .unwrap()
                .contains("계획(Studio 계산)")
        }));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()));
    }
}

#[gpui::test]
fn time_and_description_preserve_literal_text_through_preview_apply_and_undo(
    cx: &mut TestAppContext,
) {
    let original = format!("{HEADER}1,1,A,,300,original\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let row = row_id(&document, 0, cx);
    for (key, column, literal) in [
        ("shift-f2", Column::WindowTime, "  숫자 아님, \"한글\"  "),
        ("ctrl-f2", Column::Description, "  설명, \"한글🧪\"  "),
    ] {
        choose_item(&view, SelectionTarget::Row(row), SlotRowKind::Row, None, cx);
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        set_value(&view, literal, cx);
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        let preview = ready(&document, &view, cx);
        // T105 decision 4: no trimming, numeric validation, or quote repair.
        assert_eq!(preview.cells().len(), 1);
        assert_eq!(preview.cells()[0].column, column);
        assert_eq!(preview.cells()[0].after_value.as_deref(), Ok(literal));
        assert_eq!(source(&document, cx), original);
        apply_with_key(&view, cx);
        document.read_with(cx, |document, _| {
            assert_eq!(
                document
                    .snapshot()
                    .document
                    .row(row)
                    .unwrap()
                    .cell(column)
                    .unwrap()
                    .decoded(),
                Ok(literal)
            );
        });
        undo_with_key(&document, &original, cx);
    }
}

#[gpui::test]
fn params_pair_value_key_insertion_append_and_removal_are_explicit_previews(
    cx: &mut TestAppContext,
) {
    let original = format!("{HEADER}1,1,A,empty=;zero=0;flag=false,300,original\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let row = row_id(&document, 0, cx);
    choose_item(&view, SelectionTarget::Row(row), SlotRowKind::Row, None, cx);
    cx.simulate_keystrokes("alt-p");
    cx.run_until_parked();
    view.read_with(cx, |panel, _| {
        let visible = panel.visible().unwrap();
        assert_eq!(
            visible
                .rows
                .iter()
                .filter(|row| row.kind == SlotRowKind::Param)
                .count(),
            3
        );
        let values: Vec<_> = visible
            .rows
            .iter()
            .filter(|row| row.kind == SlotRowKind::Param)
            .map(|row| row.params.as_deref().unwrap())
            .collect();
        // 문서 02 §2 L44, AC-2.2: three distinct states, not defaults.
        assert_eq!(values, ["", "0", "false"]);
    });
    for (index, key, value, new_key, expected) in [
        (0, "f2", "한글", None, "empty=한글;zero=0;flag=false"),
        (
            1,
            "shift-f2",
            "renamed",
            None,
            "empty=;renamed=0;flag=false",
        ),
        (
            1,
            "insert",
            "",
            Some("added"),
            "empty=;added=;zero=0;flag=false",
        ),
        (
            2,
            "ctrl-insert",
            "false",
            Some("tail"),
            "empty=;zero=0;flag=false;tail=false",
        ),
        (0, "delete", "", None, "zero=0;flag=false"),
    ] {
        choose_item(
            &view,
            SelectionTarget::Row(row),
            SlotRowKind::Param,
            Some(index),
            cx,
        );
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        if key != "delete" {
            if let Some(new_key) = new_key {
                set_key(&view, new_key, cx);
            }
            set_value(&view, value, cx);
            cx.simulate_keystrokes("enter");
            cx.run_until_parked();
        }
        let preview = ready(&document, &view, cx);
        assert_eq!(preview.cells().len(), 1);
        assert_eq!(preview.cells()[0].column, Column::Params);
        assert_eq!(
            preview.cells()[0].before_value.as_deref(),
            Ok("empty=;zero=0;flag=false")
        );
        assert_eq!(preview.cells()[0].after_value.as_deref(), Ok(expected));
        assert_eq!(source(&document, cx), original);
        apply_with_key(&view, cx);
        document.read_with(cx, |document, _| {
            assert_eq!(
                document
                    .snapshot()
                    .document
                    .row(row)
                    .unwrap()
                    .cell(Column::Params)
                    .unwrap()
                    .decoded(),
                Ok(expected)
            );
        });
        undo_with_key(&document, &original, cx);
    }
}

#[gpui::test]
fn unresolved_params_keep_raw_reason_and_send_no_pair_command(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,good=value;broken,300,original\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let row = row_id(&document, 0, cx);
    choose_item(&view, SelectionTarget::Row(row), SlotRowKind::Row, None, cx);
    cx.simulate_keystrokes("alt-p");
    cx.run_until_parked();
    view.read_with(cx, |panel, _| {
        let visible = panel.visible().unwrap();
        assert!(
            !visible
                .rows
                .iter()
                .any(|row| matches!(row.kind, SlotRowKind::Param | SlotRowKind::ParamEnd))
        );
        let parent = &visible.rows[visible.index_of(SelectionTarget::Row(row)).unwrap()];
        assert!(parent.annotation.contains("Params 쌍 형식 미확정"));
        assert!(parent.annotation.contains("good=value;broken"));
    });
    for key in ["insert", "ctrl-insert", "delete"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert!(!view.read_with(cx, |panel, _| panel.has_draft()));
        assert!(document.read_with(cx, |document, _| document.slot_preview().is_none()));
        assert!(view.read_with(cx, |panel, _| {
            panel
                .edit
                .status
                .as_ref()
                .unwrap()
                .contains("Params 쌍 형식 미확정")
        }));
        assert_eq!(source(&document, cx), original);
    }
}

#[gpui::test]
fn representative_window_previews_only_changed_rows_and_recomputes_plan(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,100,first\n1,1,A,,300,second\n1,1,E,,1000,third\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let ids = [
        row_id(&document, 0, cx),
        row_id(&document, 1, cx),
        row_id(&document, 2, cx),
    ];
    choose_item(
        &view,
        SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }),
        SlotRowKind::Slot,
        None,
        cx,
    );
    cx.simulate_keystrokes("f2");
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.edit.value.read(cx).value().to_owned()),
        ""
    );
    set_value(&view, "300", cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let preview = ready(&document, &view, cx);
    // 문서 03 §1 L20, L22: the already-300 row is excluded; shared
    // observation remains the plan result rather than the typed value W.
    assert_eq!(
        preview
            .cells()
            .iter()
            .map(|cell| cell.row)
            .collect::<Vec<_>>(),
        [ids[0], ids[2]]
    );
    assert_eq!(
        preview
            .cells()
            .iter()
            .map(|cell| cell.before_value.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["100", "1000"]
    );
    assert!(
        preview
            .cells()
            .iter()
            .all(|cell| cell.column == Column::WindowTime
                && cell.after_value.as_deref() == Ok("300"))
    );
    assert_eq!(source(&document, cx), original);
    apply_with_key(&view, cx);
    document.read_with(cx, |document, _| {
        assert!(
            document.snapshot().document.rows().iter().all(|row| row
                .cell(Column::WindowTime)
                .unwrap()
                .decoded()
                == Ok("300"))
        );
    });
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.state(), SlotState::Current);
        assert!(
            panel
                .prepared()
                .unwrap()
                .rows
                .iter()
                .any(|row| row.kind == SlotRowKind::Slot
                    && row.annotation.contains("계획 공유 관측 300 ms"))
        );
    });
    undo_with_key(&document, &original, cx);
}

#[gpui::test]
fn legacy_timeout_row_and_slot_time_fail_with_cause_without_changing_source(
    cx: &mut TestAppContext,
) {
    let original = "TC#,Sequence,Command,Params,Timeout,Description\n1,1,A,,100,legacy\n";
    let tree = Tree::new(original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let row = row_id(&document, 0, cx);
    for (target, kind, key) in [
        (SelectionTarget::Row(row), SlotRowKind::Row, "shift-f2"),
        (
            SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }),
            SlotRowKind::Slot,
            "f2",
        ),
    ] {
        choose_item(&view, target, kind, None, cx);
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        set_value(&view, "300", cx);
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(
            view.read_with(cx, |panel, _| panel.preview_phase()),
            PreviewPhase::Failed
        );
        assert!(!view.read_with(cx, |panel, cx| panel.can_apply(cx)));
        assert!(view.read_with(cx, |panel, _| {
            panel
                .edit
                .status
                .as_ref()
                .unwrap()
                .contains("legacy Timeout")
        }));
        cx.simulate_keystrokes("ctrl-enter");
        cx.run_until_parked();
        // 문서 02 §1 L28 / T105 decision 7: never redirect to Timeout.
        assert_eq!(source(&document, cx), original);
        assert_eq!(
            fs::read_to_string(tree.root.join("fake.csv")).unwrap(),
            original
        );
        assert!(!document.read_with(cx, |document, _| document.snapshot().can_undo));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}
