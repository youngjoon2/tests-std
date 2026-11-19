//! Headless editing lifecycle checks; only the GPUI test platform receives input.
use super::*;
use crate::panel::editing::EditIntent;
use gpui::EntityInputHandler;
use hbs_project::{
    service::{DocumentSnapshot, Operation, OperationResult, ServiceError},
    slots::SlotPreviewStatus,
};

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn snapshot(document: &Entity<OpenDocument>, cx: &VisualTestContext) -> DocumentSnapshot {
    document.read_with(cx, |document, _| document.snapshot().clone())
}

fn description_draft(view: &Entity<SlotPanel>, value: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |panel, cx| {
            panel
                .list
                .update(cx, |list, cx| list.select(2, cx))
                .unwrap();
            panel.edit_selected(EditIntent::Description, window, cx);
            assert!(panel.has_draft());
            panel.edit.value.update(cx, |input, cx| {
                input.set_value(value, window, cx).unwrap();
            });
        });
    });
}

fn confirm(view: &Entity<SlotPanel>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |panel, cx| panel.confirm_edit(window, cx));
    });
}

fn external_description(
    document: &Entity<OpenDocument>,
    value: &str,
    cx: &VisualTestContext,
) -> Operation {
    document.read_with(cx, |document, _| {
        document.submit(DocumentCommand::Edit {
            base: Some(document.snapshot().stamp.clone()),
            edits: vec![Edit::SetCell {
                row: document.snapshot().document.rows()[0].id,
                column: Column::Description,
                value: value.to_owned(),
            }],
        })
    })
}

#[gpui::test]
fn close_query_tracks_draft_calculating_ready_submitted_and_actual_receipt(
    cx: &mut TestAppContext,
) {
    let source = format!("{HEADER}1,1,A,,300,base\n");
    let tree = Tree::new(&source);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    assert!(view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()));

    description_draft(&view, "수정", cx);
    assert_eq!(
        view.read_with(cx, |panel, _| panel.uncommitted_documents()),
        vec![document.clone()]
    );
    cx.update(|window, cx| {
        view.update(cx, |panel, cx| {
            panel.confirm_edit(window, cx);
            // Project interface §14.2: Calculating is published synchronously.
            assert_eq!(panel.preview_phase(), PreviewPhase::Calculating);
            assert!(!panel.has_draft());
            assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
            assert!(!panel.can_apply(cx));
            assert!(matches!(
                document.read(cx).slot_preview().unwrap().status,
                SlotPreviewStatus::Calculating
            ));
        });
    });
    settle(cx);
    view.read_with(cx, |panel, cx| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Ready);
        assert!(panel.can_apply(cx));
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
        let frame = panel.editing_frame();
        assert_eq!(frame.phase, PreviewPhase::Ready);
        assert!(frame.status.unwrap().contains("계획(Studio 계산)"));
        assert!(!frame.preview_rows.is_empty());
    });
    assert_eq!(snapshot(&document, cx).document.source(), source);
    cx.update(|window, cx| {
        view.update(cx, |panel, cx| {
            panel.apply_preview(window, cx);
            // Project interface §14.4: submitted is not successful publication.
            assert_eq!(panel.preview_phase(), PreviewPhase::Submitted);
            assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
            assert!(!panel.can_apply(cx));
            assert_eq!(document.read(cx).snapshot().document.source(), source);
        });
    });
    settle(cx);
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Applied);
        assert!(panel.uncommitted_documents().is_empty());
        assert!(
            panel
                .editing_frame()
                .status
                .unwrap()
                .contains("문서에 반영됨")
        );
    });
    assert_eq!(
        snapshot(&document, cx).document.source(),
        format!("{HEADER}1,1,A,,300,수정\n")
    );
    assert!(snapshot(&document, cx).dirty);
}

#[gpui::test]
fn changed_document_makes_preview_stale_and_apply_key_cannot_write_it(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,base\n"));
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    description_draft(&view, "preview", cx);
    confirm(&view, cx);
    settle(cx);
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Ready
    );
    let operation = external_description(&document, "outside", cx);
    settle(cx);
    completed(operation).unwrap();
    let current = snapshot(&document, cx);
    view.read_with(cx, |panel, cx| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Stale);
        assert!(!panel.can_apply(cx));
        let frame = panel.editing_frame();
        assert!(!frame.can_apply);
        assert!(frame.status.unwrap().contains("다시 계산해야 함"));
    });
    cx.simulate_keystrokes("ctrl-enter");
    settle(cx);
    assert_eq!(snapshot(&document, cx).stamp, current.stamp);
    assert_eq!(
        snapshot(&document, cx).document.source(),
        format!("{HEADER}1,1,A,,300,outside\n")
    );
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Stale
    );
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()));
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::None
    );
}

#[gpui::test]
fn queued_earlier_edit_produces_stale_receipt_without_automatic_resubmission(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,base\n"));
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    description_draft(&view, "preview", cx);
    confirm(&view, cx);
    settle(cx);
    let observed = Rc::new(RefCell::new(Vec::new()));
    let record = observed.clone();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(&document, move |_, event: &DocumentEvent, _| {
            record.borrow_mut().push(event.0.result.clone());
        })
    });
    cx.update(|window, cx| {
        let doc = document.read(cx);
        // Both requests see the published base, but the worker processes this
        // external edit first. Interface §14.4 must reject the queued preview.
        drop(doc.submit(DocumentCommand::Edit {
            base: Some(doc.snapshot().stamp.clone()),
            edits: vec![Edit::SetCell {
                row: doc.snapshot().document.rows()[0].id,
                column: Column::Description,
                value: "earlier queued edit".into(),
            }],
        }));
        view.update(cx, |panel, cx| {
            assert!(panel.can_apply(cx));
            panel.apply_preview(window, cx);
            assert_eq!(panel.preview_phase(), PreviewPhase::Submitted);
        });
    });
    settle(cx);
    assert_eq!(observed.borrow().len(), 2);
    assert!(matches!(
        &observed.borrow()[0],
        OperationResult::Edited(Ok(_))
    ));
    assert!(matches!(
        &observed.borrow()[1],
        OperationResult::Edited(Err(ServiceError::Stale { .. }))
    ));
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Failed);
        assert!(panel.uncommitted_documents().is_empty());
        assert!(
            panel
                .editing_frame()
                .status
                .unwrap()
                .contains("문서가 바뀌어 반영하지 못함")
        );
    });
    let unchanged = snapshot(&document, cx);
    cx.simulate_keystrokes("ctrl-enter");
    settle(cx);
    assert_eq!(
        observed.borrow().len(),
        2,
        "receipt failure must not cause another request"
    );
    assert_eq!(snapshot(&document, cx).stamp, unchanged.stamp);
    assert_eq!(
        unchanged.document.source(),
        format!("{HEADER}1,1,A,,300,earlier queued edit\n")
    );
}

#[gpui::test]
fn document_switch_discards_draft_but_retains_submitted_document_until_receipt(
    cx: &mut TestAppContext,
) {
    let source = format!("{HEADER}1,1,A,,300,base\n");
    let second_source = format!("{HEADER}2,1,A,,100,second\n");
    let tree = Tree::new(&source);
    fs::write(tree.root.join("second.csv"), &second_source).unwrap();
    let (project, document, workspace) = opened(&tree, cx);
    let opening = project.update(cx, |project, cx| project.open("second.csv".into(), cx));
    cx.run_until_parked();
    let second = completed(opening).unwrap();
    let (view, cx) = panel(workspace.clone(), cx);
    description_draft(&view, "unconfirmed", cx);
    cx.update(|_, cx| {
        workspace.update(cx, |workspace, cx| {
            workspace.show_document(Some(second.clone()), cx).unwrap();
        })
    });
    settle(cx);
    view.read_with(cx, |panel, _| {
        assert!(!panel.has_draft());
        assert!(panel.uncommitted_documents().is_empty());
        assert!(
            panel
                .editing_frame()
                .status
                .unwrap()
                .contains("보이는 문서가 바뀌어 확정 전 입력을 버렸습니다")
        );
    });
    assert_eq!(snapshot(&document, cx).document.source(), source);
    assert_eq!(snapshot(&second, cx).document.source(), second_source);

    description_draft(&view, "submitted", cx);
    confirm(&view, cx);
    settle(cx);
    cx.update(|window, cx| {
        view.update(cx, |panel, cx| {
            panel.apply_preview(window, cx);
            assert_eq!(panel.preview_phase(), PreviewPhase::Submitted);
        });
        workspace.update(cx, |workspace, cx| {
            workspace.show_document(Some(document.clone()), cx).unwrap();
        });
    });
    // Foreground workspace notification does not wait for the edit worker.
    cx.update(|window, cx| {
        view.update(cx, |panel, cx| {
            assert_eq!(panel.uncommitted_documents(), vec![second.clone()]);
            panel.discard_edit(window, cx);
            assert_eq!(panel.uncommitted_documents(), vec![second.clone()]);
        });
    });
    settle(cx);
    assert!(view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()));
    assert_eq!(snapshot(&document, cx).document.source(), source);
    assert_eq!(
        snapshot(&second, cx).document.source(),
        format!("{HEADER}2,1,A,,100,submitted\n")
    );
}

#[gpui::test]
fn ime_enter_does_not_request_preview_until_composition_is_committed(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,base\n"));
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    description_draft(&view, "", cx);
    settle(cx);
    let input = view.read_with(cx, |panel, _| panel.edit.value.clone());
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx);
        });
    });
    settle(cx);
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(
        input.read_with(cx, |input, _| input.composition().map(str::to_owned)),
        Some("한".into())
    );
    assert!(document.read_with(cx, |document, _| document.slot_preview().is_none()));
    assert!(view.read_with(cx, |panel, _| panel.has_draft()));
    assert_eq!(
        view.read_with(cx, |panel, _| panel.uncommitted_documents()),
        vec![document.clone()]
    );
    cx.update(|window, cx| input.update(cx, |input, cx| input.unmark_text(window, cx)));
    settle(cx);
    cx.simulate_keystrokes("enter");
    settle(cx);
    document.read_with(cx, |document, _| {
        let SlotPreviewStatus::Ready(preview) = &document.slot_preview().unwrap().status else {
            panic!("committed input must produce a ready preview");
        };
        assert_eq!(preview.cells()[0].after_value, Ok("한".into()));
    });
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Ready
    );
}

#[gpui::test]
fn draft_blocks_document_keys_and_escape_restores_undo_redo_save(cx: &mut TestAppContext) {
    let source = format!("{HEADER}1,1,A,,300,base\n");
    let tree = Tree::new(&source);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let operation = external_description(&document, "changed", cx);
    settle(cx);
    completed(operation).unwrap();
    let before = snapshot(&document, cx);
    assert!(before.can_undo && before.dirty);
    cx.simulate_keystrokes("home down down ctrl-f2");
    settle(cx);
    assert!(view.read_with(cx, |panel, _| panel.has_draft()));
    let events = Rc::new(RefCell::new(Vec::new()));
    let record = events.clone();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(&document, move |_, event: &DocumentEvent, _| {
            record.borrow_mut().push(event.0.result.clone());
        })
    });
    cx.simulate_keystrokes("ctrl-z ctrl-y ctrl-s");
    settle(cx);
    assert!(
        events.borrow().is_empty(),
        "draft document shortcuts must not enqueue commands"
    );
    assert_eq!(snapshot(&document, cx).stamp, before.stamp);
    assert_eq!(
        fs::read_to_string(tree.root.join("fake.csv")).unwrap(),
        source
    );
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!view.read_with(cx, |panel, _| panel.has_draft()));
    assert!(view.read_with(cx, |panel, _| panel.uncommitted_documents().is_empty()));
    cx.simulate_keystrokes("ctrl-z");
    settle(cx);
    assert_eq!(snapshot(&document, cx).document.source(), source);
    cx.simulate_keystrokes("ctrl-y");
    settle(cx);
    assert_eq!(
        snapshot(&document, cx).document.source(),
        format!("{HEADER}1,1,A,,300,changed\n")
    );
    cx.simulate_keystrokes("ctrl-s");
    settle(cx);
    assert!(!snapshot(&document, cx).dirty);
    assert_eq!(
        fs::read_to_string(tree.root.join("fake.csv")).unwrap(),
        format!("{HEADER}1,1,A,,300,changed\n")
    );
}

#[gpui::test]
fn two_confirmations_before_execution_show_only_the_latest_preview(cx: &mut TestAppContext) {
    let source = format!("{HEADER}1,1,A,,300,base\n");
    let tree = Tree::new(&source);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.update(|window, cx| {
        view.update(cx, |panel, cx| {
            panel
                .list
                .update(cx, |list, cx| list.select(2, cx))
                .unwrap();
            let mut requests = Vec::new();
            for text in ["earlier", "latest"] {
                panel.edit_selected(EditIntent::Description, window, cx);
                panel
                    .edit
                    .value
                    .update(cx, |input, cx| input.set_value(text, window, cx).unwrap());
                panel.confirm_edit(window, cx);
                requests.push(document.read(cx).slot_preview().unwrap().id.clone());
                assert_eq!(panel.preview_phase(), PreviewPhase::Calculating);
            }
            assert_ne!(requests[0], requests[1]);
        });
    });
    settle(cx);
    document.read_with(cx, |document, _| {
        let SlotPreviewStatus::Ready(preview) = &document.slot_preview().unwrap().status else {
            panic!("latest request must complete");
        };
        assert_eq!(preview.cells().len(), 1);
        assert_eq!(preview.cells()[0].after_value, Ok("latest".into()));
        assert_eq!(document.snapshot().document.source(), source);
    });
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Ready);
        let rows = panel.editing_frame().preview_rows;
        assert!(rows.iter().any(|(_, text)| text.contains("latest")));
        assert!(!rows.iter().any(|(_, text)| text.contains("earlier")));
    });
}

#[gpui::test]
fn same_value_preview_and_apply_do_not_create_an_undo_step(cx: &mut TestAppContext) {
    let source = format!("{HEADER}1,1,A,,300,base\n");
    let tree = Tree::new(&source);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let before = snapshot(&document, cx);
    description_draft(&view, "base", cx);
    confirm(&view, cx);
    settle(cx);
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Ready);
        assert!(
            panel
                .editing_frame()
                .status
                .unwrap()
                .contains("바뀌는 것 없음")
        );
    });
    cx.simulate_keystrokes("ctrl-enter");
    settle(cx);
    let after = snapshot(&document, cx);
    assert_eq!(after.stamp, before.stamp);
    assert_eq!(after.document.source(), source);
    assert!(!after.can_undo && !after.can_redo && !after.dirty);
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Applied);
        assert!(panel.uncommitted_documents().is_empty());
        assert!(
            panel
                .editing_frame()
                .status
                .unwrap()
                .contains("바뀌는 것 없음")
        );
    });
}

#[gpui::test]
fn one_escape_discards_command_draft_even_with_open_candidate_popup(cx: &mut TestAppContext) {
    let source = format!("{HEADER}1,1,A,,300,base\n");
    let tree = Tree::new(&source);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("home down down f2");
    settle(cx);
    cx.update(|_, cx| {
        let combo = view.read(cx).edit.combo.clone();
        combo.update(cx, |combo, cx| combo.open(cx));
    });
    settle(cx);
    view.read_with(cx, |panel, cx| {
        assert!(panel.has_draft());
        assert!(panel.edit.combo.read(cx).is_open());
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
    });
    // T105 cancels at the underlying public TextInput Cancelled event. The
    // ComboBox's ordinary popup-only Escape must not require a second key here.
    cx.simulate_keystrokes("escape");
    settle(cx);
    view.read_with(cx, |panel, cx| {
        assert!(!panel.has_draft());
        assert!(!panel.edit.combo.read(cx).is_open());
        assert_eq!(panel.preview_phase(), PreviewPhase::None);
        assert!(panel.uncommitted_documents().is_empty());
        assert!(panel.editing_frame().input.is_none());
    });
    assert!(document.read_with(cx, |document, _| document.slot_preview().is_none()));
    assert_eq!(snapshot(&document, cx).document.source(), source);
}

#[gpui::test]
fn clicking_a_pair_keeps_its_local_cursor_after_shared_row_selection(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,first=100;second=false,300,base\n"));
    let (project, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("home down down alt-p");
    settle(cx);
    let (pair_index, bounds) = view.read_with(cx, |panel, _| {
        let visible = panel.visible().unwrap();
        let index = visible
            .rows
            .iter()
            .position(|row| row.kind == SlotRowKind::Param && row.param_index == Some(1))
            .unwrap();
        let bounds = panel
            .frame()
            .rows
            .iter()
            .find(|row| row.index == index)
            .unwrap()
            .bounds;
        (index, bounds)
    });
    let row = snapshot(&document, cx).document.rows()[0].id;
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    settle(cx);
    assert_eq!(target(&project, cx), SelectionTarget::Row(row));
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(pair_index)
    );
    // The shared row identity must not snap the local cursor back to the parent
    // data row before the next key chooses which value to edit.
    cx.simulate_keystrokes("f2");
    settle(cx);
    view.read_with(cx, |panel, cx| {
        assert!(panel.has_draft());
        assert_eq!(panel.edit.value.read(cx).value(), "false");
        assert!(panel.editing_frame().input.unwrap().contains("Params 값"));
    });
    cx.update(|window, cx| {
        let input = view.read(cx).edit.value.clone();
        input.update(cx, |input, cx| input.set_value("0", window, cx).unwrap());
    });
    cx.simulate_keystrokes("enter");
    settle(cx);
    document.read_with(cx, |document, _| {
        let SlotPreviewStatus::Ready(preview) = &document.slot_preview().unwrap().status else {
            panic!("selected pair value must produce a preview");
        };
        assert_eq!(preview.cells().len(), 1);
        assert_eq!(preview.cells()[0].column, Column::Params);
        assert_eq!(
            preview.cells()[0].after_value,
            Ok("first=100;second=0".into())
        );
    });
}

#[gpui::test]
fn edit_error_receipt_displays_its_cause_and_never_resubmits(cx: &mut TestAppContext) {
    let source = format!("{HEADER}1,1,A,key=base,300,base\n");
    let tree = Tree::new(&source);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    description_draft(&view, "pending", cx);
    confirm(&view, cx);
    settle(cx);
    let before = snapshot(&document, cx);
    let id = document.read_with(cx, |document, _| {
        assert!(matches!(
            document.slot_preview().unwrap().status,
            SlotPreviewStatus::Ready(_)
        ));
        document.slot_preview().unwrap().id.clone()
    });
    let events = Rc::new(RefCell::new(Vec::new()));
    let record = events.clone();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(&document, move |_, event: &DocumentEvent, _| {
            record.borrow_mut().push(event.0.result.clone());
        })
    });
    // The real queue-staleness path is covered above. Here the typed worker
    // error enters the same receipt translator and completion handler directly;
    // no successful preview is secretly submitted just to manufacture an error.
    let result = crate::panel::editing::receipt_message(
        Ok(Arc::new(hbs_project::service::OperationReceipt {
            source: before.stamp.clone(),
            current: before.stamp.clone(),
            result: OperationResult::Edited(Err(ServiceError::Edit(
                hbs_doc::EditError::ParamIndex {
                    row: before.document.rows()[0].id,
                    index: 9,
                },
            ))),
        })),
        &before.document,
    );
    assert!(result.is_err());
    cx.update(|window, cx| {
        view.update(cx, |panel, cx| {
            panel.finish_apply(document.clone(), id, result, window, cx);
        });
    });
    settle(cx);
    view.read_with(cx, |panel, cx| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Failed);
        assert!(!panel.can_apply(cx));
        assert!(panel.uncommitted_documents().is_empty());
        assert!(
            panel
                .editing_frame()
                .status
                .unwrap()
                .contains("줄 2 · Params 쌍 번호가 범위 밖임(0부터): 9")
        );
    });
    cx.simulate_keystrokes("ctrl-enter");
    settle(cx);
    assert!(events.borrow().is_empty());
    assert_eq!(snapshot(&document, cx).stamp, before.stamp);
    assert_eq!(snapshot(&document, cx).document.source(), source);
}
