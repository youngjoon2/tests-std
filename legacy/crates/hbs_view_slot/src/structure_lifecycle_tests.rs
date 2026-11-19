use super::*;
use gpui::EntityInputHandler;
use hbs_project::slots::SlotPreviewStatus;

#[gpui::test]
fn header_only_new_case_requires_explicit_newline_and_retries_with_lf(cx: &mut TestAppContext) {
    let original = HEADER.trim_end_matches('\n');
    let tree = Tree::new(original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("alt-shift-n");
    cx.run_until_parked();
    set_key(&view, "9", cx);
    set_value(&view, "7", cx);
    confirm(cx);
    view.read_with(cx, |panel, cx| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Failed);
        assert!(panel.editing_frame().status.unwrap().contains("줄바꿈"));
        assert!(!panel.can_apply(cx));
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
    });
    assert_eq!(source(&document, cx), original);
    cx.simulate_keystrokes("alt-l");
    cx.run_until_parked();
    let preview = ready(&document, &view, cx);
    assert_eq!(preview.inserted().len(), 1);
    assert_eq!(preview.inserted()[0].source, "9,7,,,,\n");
    assert_preview_text(&view, "LF", cx);
    apply_with_key(&view, cx);
    assert_eq!(source(&document, cx), format!("{original}\n9,7,,,,\n"));
    undo_with_key(&document, original, cx);
    assert_eq!(
        fs::read_to_string(tree.root.join("fake.csv")).unwrap(),
        original
    );
}

#[gpui::test]
fn legacy_timeout_group_copy_is_an_explained_failure_without_writes(cx: &mut TestAppContext) {
    let original = "TC#,Sequence,Command,Params,Timeout,Description\n1,1,A,,100,legacy\n";
    let tree = Tree::new(original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    for (target, kind) in [
        (SelectionTarget::TestCase(1), SlotRowKind::TestCase),
        (
            SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }),
            SlotRowKind::Slot,
        ),
    ] {
        choose_item(&view, target, kind, None, cx);
        cx.simulate_keystrokes("alt-d");
        cx.run_until_parked();
        set_key(&view, "9", cx);
        set_value(&view, "7", cx);
        confirm(cx);
        view.read_with(cx, |panel, cx| {
            assert_eq!(panel.preview_phase(), PreviewPhase::Failed);
            assert!(!panel.can_apply(cx));
            let status = panel.editing_frame().status.unwrap();
            assert!(status.contains("legacy Timeout"));
            assert!(status.contains("복제"));
            assert!(status.contains("문서 02 §1 L28"));
        });
        cx.simulate_keystrokes("ctrl-enter");
        cx.run_until_parked();
        assert_eq!(source(&document, cx), original);
        assert!(!document.read_with(cx, |doc, _| doc.snapshot().can_undo));
        assert_eq!(
            fs::read_to_string(tree.root.join("fake.csv")).unwrap(),
            original
        );
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

#[gpui::test]
fn structure_draft_and_preview_are_in_close_query_through_receipt(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,100,base\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("home down down alt-i");
    cx.run_until_parked();
    view.read_with(cx, |panel, _| {
        assert!(panel.editing_frame().input.is_some());
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
    });
    view.update_in(cx, |panel, window, cx| {
        panel.confirm_edit(window, cx);
        assert_eq!(panel.preview_phase(), PreviewPhase::Calculating);
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
        assert!(matches!(
            document.read(cx).slot_preview().unwrap().status,
            SlotPreviewStatus::Calculating
        ));
        assert_eq!(document.read(cx).snapshot().document.source(), original);
    });
    cx.run_until_parked();
    // A blank command is submitted unchanged, never filled from the catalog.
    assert_eq!(
        ready(&document, &view, cx).inserted()[0].source,
        "1,1,,,,\n"
    );
    assert_eq!(
        view.read_with(cx, |panel, _| panel.uncommitted_documents()),
        vec![document.clone()]
    );
    view.update_in(cx, |panel, window, cx| {
        panel.apply_preview(window, cx);
        assert_eq!(panel.preview_phase(), PreviewPhase::Submitted);
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
        assert_eq!(document.read(cx).snapshot().document.source(), original);
    });
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Applied
    );
    assert!(view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()));
    undo_with_key(&document, &original, cx);

    for key in [
        "alt-i",
        "alt-shift-i",
        "alt-m",
        "alt-r",
        "alt-n",
        "alt-shift-n",
    ] {
        select_row(&view, &document, 0, cx);
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert!(view.read_with(cx, |panel, _| panel.has_draft()), "{key}");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(
            view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()),
            "{key}"
        );
        assert_eq!(source(&document, cx), original);
    }
}

#[gpui::test]
fn inserted_preview_ids_never_change_selection_or_cursor(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,100,base\n");
    let tree = Tree::new(&original);
    let (project, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    select_row(&view, &document, 0, cx);
    cx.simulate_keystrokes("alt-d");
    cx.run_until_parked();
    apply_with_key(&view, cx);
    undo_with_key(&document, &original, cx);
    let first = row_id(&document, 0, cx);
    select_row(&view, &document, 0, cx);
    cx.simulate_keystrokes("enter alt-d");
    cx.run_until_parked();
    let preview_id = ready(&document, &view, cx).inserted()[0].id;
    assert_eq!(target(&project, cx), SelectionTarget::Row(first));
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(2)
    );
    apply_with_key(&view, cx);
    let actual_id = row_id(&document, 1, cx);
    assert_ne!(
        preview_id, actual_id,
        "live allocator consumed an earlier insertion ID"
    );
    assert_eq!(target(&project, cx), SelectionTarget::Row(first));
    view.read_with(cx, |panel, cx| {
        assert_eq!(panel.list.read(cx).selected(), Some(2));
        assert!(
            panel
                .visible()
                .unwrap()
                .rows
                .iter()
                .any(|row| row.target == SelectionTarget::Row(actual_id))
        );
    });
    undo_with_key(&document, &original, cx);
}

#[gpui::test]
fn insert_command_uses_alias_spelling_and_composition_blocks_confirmation(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,100,base\n");
    let tree = Tree::new(&original);
    let (project, document, workspace) = opened(&tree, cx);
    let mut fake = Command::new("FakeMain", Evidence::Confirmed);
    fake.aliases = Knowledge::known(vec!["Fake별칭🧪".into()]);
    project.update(cx, |project, cx| {
        project.set_catalog(
            Some(Arc::new(Catalog::new(
                Versions {
                    runner: Knowledge::NotProvided,
                    catalog: Knowledge::NotProvided,
                    kb: Knowledge::NotProvided,
                },
                vec![fake],
            ))),
            cx,
        )
    });
    let (view, cx) = panel(workspace, cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.simulate_keystrokes("home down down alt-i");
    cx.run_until_parked();
    set_command(&view, "별칭", cx);
    view.read_with(cx, |panel, cx| {
        let combo = panel.edit.combo.read(cx);
        assert_eq!(combo.frame().rows[0].candidate.label.as_ref(), "Fake별칭🧪");
        assert_eq!(combo.frame().rows[0].candidate.matches, vec![4..10]);
    });
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert_eq!(
        ready(&document, &view, cx).inserted()[0].source,
        "1,1,Fake별칭🧪,,,\n"
    );
    cx.simulate_keystrokes("escape home down down alt-i");
    cx.run_until_parked();
    view.update_in(cx, |panel, window, cx| {
        panel.edit.combo.read(cx).input().update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "한", Some(0..1), window, cx);
        });
    });
    cx.simulate_keystrokes("enter ctrl-shift-enter");
    cx.run_until_parked();
    assert!(view.read_with(cx, |panel, _| panel.has_draft()));
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::None
    );
    assert_eq!(source(&document, cx), original);
}

#[gpui::test]
fn deletion_summary_is_visible_and_short_raw_row_is_explicitly_deletable(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,100,normal\n1,1,A,,100\n1,1,A,,odd,time\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("home alt-delete");
    cx.run_until_parked();
    let preview = ready(&document, &view, cx);
    assert_eq!(preview.removed().len(), 2);
    let frame = view.read_with(cx, |panel, _| panel.editing_frame());
    assert_eq!(
        frame.preview_summary.as_deref(),
        Some("지울 줄 2개 가운데 깨진 줄 1개 · 넣을 줄 0개 · 옮길 행 0개")
    );
    assert!(
        frame
            .preview_rows
            .iter()
            .any(|(_, text)| text.contains("깨진 줄")
                && text.contains("WindowTime 표기 미확정")
                && text.contains("1,1,A,,odd,time\n"))
    );
    assert!(
        frame
            .preview_rows
            .iter()
            .any(|(_, text)| text.contains("1,1,A,,100,normal\n") && !text.contains("깨진 줄"))
    );
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    choose_item(
        &view,
        SelectionTarget::Row(row_id(&document, 1, cx)),
        SlotRowKind::Unplaced,
        None,
        cx,
    );
    cx.simulate_keystrokes("alt-delete");
    cx.run_until_parked();
    assert_eq!(
        ready(&document, &view, cx).removed()[0].source,
        "1,1,A,,100\n"
    );
    assert_preview_text(&view, "오류 · 컬럼 수: 기대 6, 실제 5", cx);
    apply_with_key(&view, cx);
    assert_eq!(
        source(&document, cx),
        format!("{HEADER}1,1,A,,100,normal\n1,1,A,,odd,time\n")
    );
    undo_with_key(&document, &original, cx);
}

#[gpui::test]
fn move_outside_original_slot_is_rejected_and_stale_structure_cannot_apply(
    cx: &mut TestAppContext,
) {
    let original = format!("{HEADER}1,1,A,,100,source\n2,1,A,,100,other\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    select_row(&view, &document, 0, cx);
    cx.simulate_keystrokes("alt-m");
    cx.run_until_parked();
    select_row(&view, &document, 1, cx);
    cx.simulate_keystrokes("alt-b ctrl-shift-enter");
    cx.run_until_parked();
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Failed);
        assert!(
            panel
                .editing_frame()
                .status
                .unwrap()
                .contains("대상 슬롯 밖")
        );
    });
    assert_eq!(source(&document, cx), original);
    select_row(&view, &document, 0, cx);
    cx.simulate_keystrokes("alt-d");
    cx.run_until_parked();
    assert_eq!(ready(&document, &view, cx).inserted().len(), 1);
    let operation = document.read_with(cx, |document, _| {
        document.submit(DocumentCommand::Edit {
            base: Some(document.snapshot().stamp.clone()),
            edits: vec![Edit::SetCell {
                row: document.snapshot().document.rows()[0].id,
                column: Column::Description,
                value: "changed outside".into(),
            }],
        })
    });
    cx.run_until_parked();
    completed(operation).unwrap();
    let changed = source(&document, cx);
    view.read_with(cx, |panel, cx| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Stale);
        assert!(!panel.can_apply(cx));
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
    });
    cx.simulate_keystrokes("ctrl-enter escape");
    cx.run_until_parked();
    assert_eq!(source(&document, cx), changed);
    assert!(view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()));
}

#[gpui::test]
fn keyboard_only_insertion_reaches_every_field_and_structure_does_not_delete_a_param(
    cx: &mut TestAppContext,
) {
    let original = format!("{HEADER}1,1,A,k=v,100,base\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.simulate_keystrokes("home down down alt-i");
    cx.run_until_parked();
    for text in ["FakeNew", "key=false", "25"] {
        cx.simulate_input(text);
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
    }
    cx.simulate_input("키보드");
    confirm(cx);
    assert_eq!(
        ready(&document, &view, cx).inserted()[0].source,
        "1,1,FakeNew,key=false,25,키보드\n"
    );
    apply_with_key(&view, cx);
    undo_with_key(&document, &original, cx);
    cx.simulate_keystrokes("home down down alt-p");
    cx.run_until_parked();
    cx.simulate_keystrokes("down alt-delete");
    cx.run_until_parked();
    assert!(view.read_with(cx, |panel, _| {
        panel
            .editing_frame()
            .status
            .unwrap()
            .contains("데이터 행·슬롯·TC")
    }));
    assert_eq!(source(&document, cx), original);
    // The old Delete binding still requests removal of this Params pair only.
    cx.simulate_keystrokes("delete");
    cx.run_until_parked();
    let preview = ready(&document, &view, cx);
    assert!(preview.removed().is_empty());
    assert_eq!(preview.cells().len(), 1);
    assert_eq!(preview.cells()[0].column, Column::Params);
}
