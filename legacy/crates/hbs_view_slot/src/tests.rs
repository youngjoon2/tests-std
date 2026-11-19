//! Headless GPUI contract tests. Event/test-executor patterns follow this
//! repository's hbs_ui and hbs_view_diagram tests; no desktop APIs are used.
#![allow(clippy::unwrap_used, clippy::expect_used)] // Assertions must fail loudly.

use super::*;
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext, px, size};
use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_doc::{Column, Edit, SlotKey};
use hbs_project::{
    selection::{Presence, SelectionTarget},
    service::{DocumentCommand, DocumentEvent, OpenDocument, Project},
    workspace::Workspace,
};
use hbs_ui::{UiAppearance, install_text_input_keymap};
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

#[path = "editing_completion_tests.rs"]
mod completion;
#[path = "editing_cost_tests.rs"]
mod cost;
#[path = "editing_tests.rs"]
mod editing;
#[path = "editing_lifecycle_tests.rs"]
mod lifecycle;
#[path = "structure_tests.rs"]
mod structure;
#[path = "structure_cost_tests.rs"]
mod structure_cost;

fn catalog() -> Catalog {
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        [
            ("A", CommandKind::Action),
            ("E", CommandKind::Expect),
            ("W", CommandKind::Wait),
        ]
        .into_iter()
        .map(|(name, kind)| {
            // Fake catalog classification is supplied, never inferred from names.
            let mut command = Command::new(
                name,
                Evidence::unverified(ContractId::new("HC-159").unwrap()),
            );
            command.kind = Knowledge::unverified(kind, ContractId::new("HC-154").unwrap());
            command
        })
        .collect(),
    )
}

struct Tree {
    root: PathBuf,
}
impl Tree {
    fn new(source: &str) -> Self {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let mut serial = 0u64;
        loop {
            let root = base.join(format!("t077-slot-{}-{serial}", std::process::id()));
            match fs::create_dir(&root) {
                Ok(()) => {
                    fs::write(root.join("fake.csv"), source).unwrap();
                    return Self { root };
                }
                // TS-12: only a newly created folder belongs to this test.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => serial += 1,
                Err(error) => panic!("fixture directory: {error}"),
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
    match pin!(future)
        .as_mut()
        .poll(&mut std::task::Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("test executor did not finish the operation"),
    }
}

fn opened(
    tree: &Tree,
    cx: &mut TestAppContext,
) -> (Entity<Project>, Entity<OpenDocument>, Entity<Workspace>) {
    let project = cx.new(|cx| Project::new(tree.root.clone(), cx));
    project.update(cx, |project, cx| {
        project.set_catalog(Some(Arc::new(catalog())), cx)
    });
    let task = project.update(cx, |project, cx| project.open("fake.csv".into(), cx));
    cx.run_until_parked();
    let document = completed(task).unwrap();
    let workspace = cx.new(|_| Workspace::default());
    workspace.update(cx, |workspace, cx| {
        workspace.set_project(Some(project.clone()), cx);
        workspace.show_document(Some(document.clone()), cx).unwrap();
    });
    (project, document, workspace)
}

fn panel(
    workspace: Entity<Workspace>,
    cx: &mut TestAppContext,
) -> (Entity<SlotPanel>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_keymap(cx);
        // T077 decision 12 / T058: verifies every view binding has a context.
        install_text_input_keymap(cx).unwrap();
    });
    let (view, cx) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let panel = SlotPanel::new(workspace.clone(), appearance, window, cx);
        assert_eq!(
            panel.state(),
            if workspace.read(cx).visible().is_some() {
                SlotState::Calculating
            } else {
                SlotState::NoDocument
            }
        );
        window.focus(&panel.focus_handle(cx), cx);
        panel
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.run_until_parked();
    (view, cx)
}

fn target(project: &Entity<Project>, cx: &VisualTestContext) -> SelectionTarget {
    project.read_with(cx, |project, cx| {
        project.selection().read(cx).selection().unwrap().target
    })
}

#[gpui::test]
fn keyboard_and_pointer_choose_shared_row_slot_tc_and_jump_headings(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!(
        "{HEADER}1,1,A,,300,first\n1,2,E,,20,second\n2,1,A,,0,last\n"
    ));
    let (project, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let row = document.read_with(cx, |doc, _| doc.snapshot().document.rows()[0].id);
    // Document 03 §1 L8–9 and T077 decision 10: TC, slot, row are distinct targets.
    for (keys, expected, index) in [
        ("home enter", SelectionTarget::TestCase(1), 0),
        (
            "down enter",
            SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }),
            1,
        ),
        ("down enter", SelectionTarget::Row(row), 2),
    ] {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        assert_eq!(target(&project, cx), expected);
        project.read_with(cx, |project, cx| {
            let selected = project.selection().read(cx).selection().unwrap();
            assert_eq!(selected.stamp, document.read(cx).snapshot().stamp);
            assert_eq!(selected.presence, Presence::Present);
        });
        assert!(view.read_with(cx, |panel, _| {
            panel
                .frame()
                .rows
                .iter()
                .any(|paint| paint.index == index && paint.highlighted)
        }));
    }
    let bounds = view.read_with(cx, |panel, _| {
        panel
            .frame()
            .rows
            .iter()
            .find(|row| row.index == 0)
            .unwrap()
            .bounds
    });
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    assert_eq!(target(&project, cx), SelectionTarget::TestCase(1));

    for (keys, expected) in [
        ("home alt-down", 1),
        ("alt-down", 3),
        ("alt-up", 1),
        ("alt-pagedown", 5),
        ("alt-pageup", 0),
    ] {
        cx.simulate_keystrokes(keys);
        assert_eq!(
            view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
            Some(expected)
        );
    }
    for key in KEYMAP {
        assert!(!["f5", "f6", "f9", "f10", "f11"].contains(&key));
        assert!(!key.starts_with("ctrl-alt"));
    }
    // Decision 12: Tab stays inside the region; Enter on its button folds the
    // current card instead of dispatching the list's shared-selection action.
    cx.simulate_keystrokes("home alt-down tab enter");
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        7
    );
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .list
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
    });
}

#[gpui::test]
fn folded_external_row_is_revealed_without_expanding_and_missing_has_no_highlight(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,first\n1,2,E,,20,last\n"));
    let (project, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("home alt-down alt-enter");
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        4
    );
    let row = document.read_with(cx, |doc, _| doc.snapshot().document.rows()[0].id);
    cx.update(|_, cx| {
        let snapshot = document.read(cx).snapshot().clone();
        project
            .read(cx)
            .selection()
            .clone()
            .update(cx, |selection, cx| {
                selection.select(
                    snapshot.stamp,
                    snapshot.document,
                    SelectionTarget::Row(row),
                    cx,
                )
            });
    });
    cx.run_until_parked();
    view.read_with(cx, |panel, cx| {
        // Decision 10: a hidden selected row highlights its collapsed card.
        assert_eq!(panel.list.read(cx).count(), 4);
        assert_eq!(panel.list.read(cx).selected(), Some(1));
        assert!(
            panel
                .frame()
                .rows
                .iter()
                .any(|row| row.index == 1 && row.highlighted && row.collapsed)
        );
    });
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
    project.read_with(cx, |project, cx| {
        let selection = project.selection().read(cx).selection().unwrap();
        assert_eq!(selection.presence, Presence::Missing);
        assert_eq!(selection.target, SelectionTarget::Row(row));
    });
    assert!(view.read_with(cx, |panel, _| {
        panel.frame().rows.iter().all(|row| !row.highlighted)
    }));
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .list
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
    });
}

#[gpui::test]
fn collapse_keeps_the_slot_key_across_edit_and_reopens_only_its_rows(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!(
        "{HEADER}1,1,A,,100,one\n1,1,A,,300,two\n1,1,E,,1000,three\n1,2,W,waitTime=50,100,last\n"
    ));
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        7
    );
    cx.simulate_keystrokes("home alt-down");
    view.update_in(cx, |panel, window, cx| {
        panel.toggle_selected(window, cx);
        panel.toggle_selected(window, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        7
    );
    cx.simulate_keystrokes("home alt-down alt-enter");
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        4
    );
    let operation = document.read_with(cx, |doc, _| {
        doc.submit(DocumentCommand::Edit {
            base: Some(doc.snapshot().stamp.clone()),
            edits: vec![Edit::SetCell {
                row: doc.snapshot().document.rows()[1].id,
                column: Column::WindowTime,
                value: "450".into(),
            }],
        })
    });
    cx.run_until_parked();
    completed(operation).unwrap();
    view.read_with(cx, |panel, cx| {
        assert_eq!(panel.list.read(cx).count(), 4);
        // Document 03 §1 L14,L19–20: changed Action maximum is 450, not a sum.
        assert!(
            panel.frame().rows.iter().any(|row| row.index == 1
                && row.collapsed
                && row.row.annotation.contains("450 ms"))
        );
    });
    cx.simulate_keystrokes("home alt-down alt-enter");
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        7
    );
    assert!(view.read_with(cx, |panel, _| {
        panel.frame().rows.iter().all(|row| !row.collapsed)
    }));
}

#[gpui::test]
fn first_preparation_and_edit_catalog_staleness_never_send_old_selection(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!(
        "{HEADER}1,1,A,,300,original\n1,1,E,,1000,expect\n"
    ));
    let (project, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("home enter");
    cx.run_until_parked();
    let original = target(&project, cx);
    let observed = Rc::new(RefCell::new(Vec::new()));
    let record = observed.clone();
    let weak = view.downgrade();
    let project_for_event = project.clone();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(&document, move |_, _: &DocumentEvent, cx| {
            weak.update_in(cx, |panel, window, cx| {
                // Publication cycle happens before the next background result;
                // T061 §10.2, T077 decision 9. No timer/sleep is involved.
                panel.refresh(window, cx);
                let before = panel.state();
                panel.choose_index(2, window, cx);
                let selected = project_for_event
                    .read(cx)
                    .selection()
                    .read(cx)
                    .selection()
                    .unwrap()
                    .target;
                record.borrow_mut().push((before, selected));
            })
            .unwrap();
        })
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
    assert_eq!(*observed.borrow(), vec![(SlotState::Stale, original)]);
    view.read_with(cx, |panel, _| {
        assert_eq!(panel.state(), SlotState::Current);
        assert!(
            panel
                .frame()
                .rows
                .iter()
                .any(|row| row.row.annotation.contains("450 ms"))
        );
    });
    cx.update(|window, cx| {
        project.update(cx, |project, cx| {
            project.set_catalog(Some(Arc::new(catalog())), cx)
        });
        view.update(cx, |panel, cx| {
            panel.refresh(window, cx);
            assert_eq!(panel.state(), SlotState::Stale);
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
        SlotState::Current
    );
}

#[gpui::test]
fn workspace_switches_documents_and_close_releases_the_previous_entity(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,first\n"));
    fs::write(
        tree.root.join("second.csv"),
        format!("{HEADER}9,8,E,,20,second\n"),
    )
    .unwrap();
    let (project, first, workspace) = opened(&tree, cx);
    let second_task = project.update(cx, |project, cx| project.open("second.csv".into(), cx));
    cx.run_until_parked();
    let second = completed(second_task).unwrap();
    let (view, cx) = panel(workspace.clone(), cx);
    cx.update(|_, cx| {
        workspace.update(cx, |workspace, cx| {
            workspace.show_document(Some(second.clone()), cx).unwrap()
        })
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("home enter");
    cx.run_until_parked();
    assert_eq!(target(&project, cx), SelectionTarget::TestCase(9));
    let first_weak = first.downgrade();
    project.update(cx, |project, cx| project.close(&first, cx));
    cx.update(|_, _| drop(first));
    cx.run_until_parked();
    assert!(first_weak.upgrade().is_none());
    let second_weak = second.downgrade();
    // Release the caller before the Workspace/Project notification effects run.
    // A weak-document consumer must still clear its old display when upgrade fails.
    cx.update(|_, cx| {
        project.update(cx, |project, cx| project.close(&second, cx));
        drop(second);
    });
    cx.run_until_parked();
    assert!(second_weak.upgrade().is_none());
    assert_eq!(
        view.read_with(cx, |panel, _| panel.state()),
        SlotState::NoDocument
    );
    assert!(view.read_with(cx, |panel, _| {
        panel
            .frame()
            .status
            .iter()
            .any(|text| text.as_ref() == "보일 문서 없음")
    }));
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        0
    );
}

#[gpui::test]
fn ten_thousand_rows_bound_drawing_in_expanded_and_collapsed_projections(cx: &mut TestAppContext) {
    let mut source = HEADER.to_owned();
    for index in 1..=10_000 {
        source.push_str(&format!("1,{index},A,,300,fake\n"));
    }
    let tree = Tree::new(&source);
    let (_, _, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    // Decision 3: 1 TC + 10,000 slot heads + 10,000 physical data rows.
    for (folded, count) in [(false, 20_001), (true, 10_001)] {
        view.update_in(cx, |panel, window, cx| panel.fold_all(folded, window, cx));
        cx.run_until_parked();
        assert_eq!(
            view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
            count
        );
        for index in [0, count / 2, count - 1] {
            view.update(cx, |panel, cx| {
                panel
                    .list
                    .update(cx, |list, cx| list.select(index, cx).unwrap())
            });
            cx.run_until_parked();
            view.read_with(cx, |panel, cx| {
                let list = panel.list.read(cx);
                let frame = list.frame();
                // PF-2, T071: viewport work plus only representative measurements.
                assert!(frame.constructed > 0 && frame.constructed < 40, "{frame:?}");
                assert!(frame.constructed <= frame.painted.len() + 4);
                assert!(frame.painted.iter().any(|(painted, _)| *painted == index));
                assert!(panel.frame().rows.len() < 40);
                assert!(list.scrollbar_frame().is_some());
            });
        }
    }
}

#[gpui::test]
fn exact_cells_reach_paint_and_long_description_uses_the_kit_tooltip(cx: &mut TestAppContext) {
    let description = format!("  한글, 인용 \"값\" {}  ", "긴 설명 ".repeat(50));
    let source = format!(
        "{HEADER}1,1,A,\"missing;key=;zero=0;flag=false\",,\"{}\"\n",
        description.replace('"', "\"\"")
    );
    let tree = Tree::new(&source);
    let (_, _, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    view.read_with(cx, |panel, _| {
        let frame = panel.frame();
        let row = &frame
            .rows
            .iter()
            .find(|paint| paint.index == 2)
            .unwrap()
            .row;
        // Document 02 §1 L20, §2; decision 8: raw empty cell remains empty.
        assert_eq!(row.command.as_deref(), Some("A"));
        assert_eq!(
            row.params.as_deref(),
            Some("missing;key=;zero=0;flag=false")
        );
        assert_eq!(row.window_time.as_deref(), Some(""));
        assert_eq!(row.description.as_deref(), Some(description.as_str()));
        assert!(row.annotation.contains("빈 값: 0으로 읽음"));
        assert!(
            frame
                .status
                .iter()
                .any(|text| text.as_ref() == "계획(Studio 계산)")
        );
    });
    let bounds = cx.debug_bounds("slot-description-2").unwrap();
    cx.simulate_mouse_move(bounds.center(), None, gpui::Modifiers::none());
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("tooltip").is_some());
}

#[gpui::test]
fn missing_and_supplied_empty_catalog_have_distinct_painted_status(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,fake\n"));
    let (project, _, workspace) = opened(&tree, cx);
    project.update(cx, |project, cx| project.set_catalog(None, cx));
    cx.run_until_parked();
    let (view, cx) = panel(workspace, cx);
    assert!(view.read_with(cx, |panel, _| {
        panel
            .frame()
            .status
            .iter()
            .any(|text| text.as_ref() == "명령 지식 없음: 분류·창을 정할 수 없음")
    }));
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
    });
    cx.run_until_parked();
    view.read_with(cx, |panel, _| {
        // Decision 9: empty supplier data is not an unavailable supplier.
        assert_eq!(panel.state(), SlotState::Current);
        let status = panel.frame().status;
        assert!(
            status
                .iter()
                .any(|text| text.as_ref() == "명령 지식에 조회할 명령이 없음")
        );
        assert!(
            !status
                .iter()
                .any(|text| text.starts_with("명령 지식 없음:"))
        );
    });
}

#[gpui::test]
fn reload_does_not_rebind_a_local_row_cursor_to_a_new_editor(cx: &mut TestAppContext) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,fake\n"));
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("home down down");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(2)
    );
    let original = document.read_with(cx, |doc, _| doc.snapshot().stamp.clone());
    let operation = document.read_with(cx, |doc, _| doc.submit(DocumentCommand::Reload));
    cx.run_until_parked();
    completed(operation).unwrap();
    // Project interface §10.4/10.7: equal bytes and RowId are not Editor identity.
    assert_ne!(
        original.editor_id().clone(),
        document.read_with(cx, |doc, _| doc.snapshot().stamp.editor_id().clone())
    );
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
        );
    });
}

#[gpui::test]
fn local_card_cursor_survives_fold_without_revealing_unchanged_shared_selection(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(&format!("{HEADER}1,1,A,,300,first\n1,2,E,,20,second\n"));
    let (project, _, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    cx.simulate_keystrokes("home enter");
    cx.run_until_parked();
    assert_eq!(target(&project, cx), SelectionTarget::TestCase(1));
    cx.simulate_keystrokes("alt-down");
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).selected()),
        Some(1)
    );
    for count in [4, 5] {
        cx.simulate_keystrokes("alt-enter");
        cx.run_until_parked();
        view.read_with(cx, |panel, cx| {
            // Decisions 10–12: a local fold is not a new external selection.
            // The user can reverse it with the same key on the same card.
            assert_eq!(panel.list.read(cx).count(), count);
            assert_eq!(panel.list.read(cx).selected(), Some(1));
        });
        assert_eq!(target(&project, cx), SelectionTarget::TestCase(1));
    }
}
