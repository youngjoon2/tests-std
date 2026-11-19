// Headless GPUI events only. No OS input, screenshots, or native windows.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use gpui::{
    Context, Entity, FocusHandle, Render, TestAppContext, VisualTestContext, prelude::*, px, size,
};
use gpui::{EntityInputHandler, Focusable};
use hbs_doc::{Document, Edit, Editor, Span};
use hbs_project::{
    revision::{DocumentId, EditorId, RevisionStamp},
    selection::SelectionTarget,
};
use hbs_project::{
    service::{DocumentCommand, DocumentEvent, OpenDocument, OperationResult},
    workspace::FolderStatus,
};
use hbs_ui::{FocusRegion, UiAppearance, focus_scope};
use std::sync::Arc;
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn stamp() -> RevisionStamp {
    RevisionStamp::new(
        DocumentId::new(),
        EditorId::new(),
        Editor::new(Document::from_text("")).revision(),
    )
}

#[test]
fn tc_counts_follow_first_occurrence_and_include_nonadjacent_rows() {
    // Decision 4 / HC-149: TC 2 first; Sequence 3 has two separated rows.
    let doc = Document::from_text(&format!(
        "{HEADER}2,3,Fake,,,a\n1,1,Fake,,,b\n2,3,Fake,,,c\n2,1,Fake,,,d\n01,1,Fake,,,bad\n"
    ));
    let index = data::prepare_tc(stamp(), &doc);
    assert_eq!(index.rows.len(), 5);
    assert_eq!(index.rows[0].label.as_ref(), "TC 2 · 슬롯 2개");
    assert_eq!(index.rows[1].label.as_ref(), "Sequence 3 · 행 2개");
    assert_eq!(index.rows[3].target, SelectionTarget::TestCase(1));
    assert_eq!(index.unindexed, 1);
    assert!(
        data::prepare_tc(stamp(), &Document::from_text("# no TC\n"))
            .rows
            .is_empty()
    );
}

#[test]
fn literal_search_covers_physical_lines_and_unicode_scalar_offsets() {
    // Decision 5: leading BOM and endings excluded. '한' starts at scalar 3
    // in '# 😀한한'; two hits, no case folding or normalization.
    let doc = Document::from_text(&format!(
        "\u{feff}{HEADER}# 😀한한\n1,1,Fake,,,한\nbroken 한\n1,2,Fake,\"한\n한\"\n"
    ));
    let r = data::search(stamp(), &doc, "한".into());
    assert_eq!(r.rows.len(), 5);
    assert_eq!(r.rows[0].first_scalar, 3);
    assert_eq!(r.rows[0].matches, 2);
    assert_eq!(r.rows[0].row, None);
    assert!(r.rows[4].row.is_some());
    assert_eq!(
        data::search(stamp(), &doc, "😀".into()).rows[0].first_scalar,
        2
    );
    assert_eq!(
        data::search(stamp(), &doc, "Command".into()).rows[0].kind,
        "헤더"
    );
    for query in ["", "\u{feff}", "\n", "\r", "fake"] {
        assert!(
            data::search(stamp(), &doc, query.into()).rows.is_empty(),
            "{query:?}"
        );
    }
}

#[test]
fn search_limits_are_explicit_and_long_line_excerpts_are_bounded() {
    // Decision 5/ST-3: independently counted 4097 matching physical lines.
    let doc = Document::from_text(&"# x\n".repeat(4097));
    let r = data::search(stamp(), &doc, "x".into());
    assert_eq!(r.rows.len(), 4096);
    assert!(r.truncated);
    let doc = Document::from_text(&format!("# {}한{}", "a".repeat(50_000), "b".repeat(50_000)));
    let r = data::search(stamp(), &doc, "한".into());
    assert_eq!(r.rows[0].excerpt.chars().count(), 120);
    assert!(r.rows[0].truncated_before && r.rows[0].truncated_after);
    assert_eq!(r.rows[0].first_scalar, 50_002);
    assert_eq!(r.rows[0].highlights, vec![24..27]);
}

struct Tree(PathBuf);
impl Tree {
    fn new(text: &str) -> Self {
        static SERIAL: AtomicUsize = AtomicUsize::new(0);
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = loop {
            let path = target.join(format!(
                "t065-explorer-{time}-{}",
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("fixture: {e}"),
            }
        };
        fs::write(root.join("가짜 하나.csv"), text).unwrap();
        fs::write(root.join("B.CSV"), HEADER).unwrap();
        fs::write(root.join("ignored.txt"), "fake").unwrap();
        fs::create_dir(root.join("A 하위")).unwrap();
        fs::write(root.join("A 하위/안.csv"), HEADER).unwrap();
        fs::create_dir(root.join("빈 폴더")).unwrap();
        Self(root)
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

struct Root {
    view: Entity<ExplorerView>,
    focus: FocusHandle,
    region: FocusRegion,
    appearance: Entity<UiAppearance>,
}
impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        focus_scope("test-root", &self.focus, style)
            .size_full()
            .child(
                self.region
                    .element("explorer-region", style, self.view.clone())
                    .size_full(),
            )
    }
}
struct Fixture {
    view: Entity<ExplorerView>,
    root: Entity<Root>,
    workspace: Entity<Workspace>,
    cx: VisualTestContext,
    tree: Tree,
}
impl Fixture {
    fn new(text: &str) -> Self {
        let tree = Tree::new(text);
        let mut app = TestAppContext::single();
        app.update(|cx| {
            install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let workspace = app.update(|cx| cx.new(|_| Workspace::default()));
        let model = workspace.clone();
        let window = app.open_window(size(px(600.), px(800.)), move |w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            Root {
                view: create(model, appearance.clone(), w, cx),
                focus: cx.focus_handle(),
                region: FocusRegion::new(0, cx),
                appearance,
            }
        });
        let root = window.root(&mut app).unwrap();
        let view = root.read_with(&app, |r, _| r.view.clone());
        let cx = VisualTestContext::from_window(window.into(), &app);
        Self {
            view,
            root,
            workspace,
            cx,
            tree,
        }
    }
    fn folder(&mut self, path: PathBuf) {
        self.workspace
            .update(&mut self.cx, |w, cx| w.prepare_folder(path, cx))
            .detach();
        self.draw();
    }
    fn open(&mut self) {
        self.workspace
            .update(&mut self.cx, |w, cx| {
                w.open_path(self.tree.0.join("가짜 하나.csv"), cx)
            })
            .detach();
        self.draw();
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|w, cx| w.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }
    fn document(&self) -> Entity<OpenDocument> {
        self.workspace
            .read_with(&self.cx, |w, _| w.visible().unwrap().clone())
    }
    fn edit(&mut self, text: &str) {
        let doc = self.document();
        drop(doc.read_with(&self.cx, |d, _| {
            d.submit(DocumentCommand::Edit {
                base: None,
                edits: vec![Edit::Replace {
                    span: Span {
                        start: 0,
                        end: d.snapshot().document.source().len(),
                    },
                    text: text.into(),
                }],
            })
        }));
        self.draw();
    }
    fn input(&mut self, index: usize, value: &str) {
        self.update(|v, w, cx| {
            v.inputs[index]
                .update(cx, |i, cx| i.set_value(value, w, cx))
                .unwrap()
        });
    }
    fn select(&mut self, page: usize, index: usize) {
        self.update(|v, w, cx| {
            v.choose_page(page, w, cx);
            v.lists[page]
                .update(cx, |l, cx| l.select(index, cx))
                .unwrap();
            w.focus(&v.lists[page].read(cx).focus_handle(cx), cx);
        });
    }
    fn update(
        &mut self,
        f: impl FnOnce(&mut ExplorerView, &mut Window, &mut Context<ExplorerView>),
    ) {
        self.cx
            .update(|w, cx| self.view.update(cx, |v, cx| f(v, w, cx)));
        self.draw();
    }
}

#[test]
fn factory_shares_appearance_and_repaints_rows_and_input() {
    use hbs_ui::{metrics::FontSize, theme::ThemeMode};
    let mut f = Fixture::new(HEADER);
    f.open();
    f.select(1, 0);
    let appearance = f.root.read_with(&f.cx, |r, _| r.appearance.clone());
    assert_eq!(
        f.view.read_with(&f.cx, |v, _| v.appearance.clone()),
        appearance,
        "T103 decision 3: create must retain the window's appearance entity"
    );
    f.cx.update(|_, cx| {
        appearance.update(cx, |a, cx| {
            a.set_mode(ThemeMode::Dark, cx);
            a.set_fonts(FontSize::new(20).unwrap(), FontSize::new(19).unwrap(), cx);
        });
    });
    f.draw();
    f.view.read_with(&f.cx, |v, cx| {
        // T103 acceptance 2: list paint follows the shared UI font size.
        assert_eq!(
            v.lists[1].read(cx).frame().painted[0].1.size.height,
            px(40.)
        );
        assert_eq!(v.appearance.read(cx).mode(), ThemeMode::Dark);
    });
    f.update(|v, w, cx| v.choose_page(3, w, cx));
    assert_eq!(
        f.view
            .read_with(&f.cx, |v, cx| v.inputs[0].read(cx).frame().font_size),
        px(20.)
    );
}

#[test]
fn file_first_root_dirty_switch_cancel_confirmation_and_close_release_entities() {
    let mut f = Fixture::new(&format!("{HEADER}1,1,Fake,,,before\n"));
    f.open(); // Decision 2: T064 first-file project gets exactly one root read.
    assert_eq!(f.view.read_with(&f.cx, |v, _| v.read_count), 1);
    let original = f
        .workspace
        .read_with(&f.cx, |w, _| w.project().unwrap().entity_id());
    f.edit(&format!("{HEADER}1,1,Fake,,,edited\n"));
    f.folder(f.tree.0.clone()); // Same path refreshes even when dirty.
    assert_eq!(
        f.workspace
            .read_with(&f.cx, |w, _| w.project().unwrap().entity_id()),
        original
    );
    let next = Tree::new(HEADER);
    f.folder(next.0.clone());
    assert!(f.workspace.read_with(&f.cx, |w, _| matches!(&w.folder_change().unwrap().status, FolderStatus::Confirmation(d) if d.len() == 1)));
    f.update(|v, w, cx| v.cancel_confirmation(w, cx));
    assert_eq!(
        f.workspace
            .read_with(&f.cx, |w, _| w.project().unwrap().entity_id()),
        original
    );
    let weak = f.document().downgrade();
    f.folder(next.0.clone());
    f.update(|v, w, cx| v.confirm(w, cx));
    assert!(f.workspace.read_with(&f.cx, |w, _| w.visible().is_none()));
    assert!(
        weak.upgrade().is_none(),
        "closed project must release document entities"
    );
    f.open(); // Outside-root file remains in opened documents.
    assert_eq!(f.view.read_with(&f.cx, |v, _| v.documents.len()), 1);
    f.edit("# edited again\n");
    f.select(1, 0);
    f.update(|v, w, cx| v.close_selected(w, cx));
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.close_confirmation.is_some())
    );
    f.update(|v, w, cx| v.cancel_confirmation(w, cx));
    assert!(f.workspace.read_with(&f.cx, |w, _| w.visible().is_some()));
    f.update(|v, w, cx| v.close_selected(w, cx));
    let weak = f.document().downgrade();
    f.update(|v, w, cx| v.confirm(w, cx));
    assert!(weak.upgrade().is_none());
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.snapshot.is_none() && v.documents.is_empty())
    );
}

#[test]
fn closing_clean_document_keeps_reading_and_confirming_folder_requests() {
    for already_read in [false, true] {
        let mut f = Fixture::new(HEADER);
        f.open();
        if already_read {
            f.edit("# unsaved document keeps the folder confirmation open\n");
            f.workspace
                .update(&mut f.cx, |w, cx| w.open_path(f.tree.0.join("B.CSV"), cx))
                .detach();
            f.draw();
        }
        f.select(1, usize::from(already_read));
        let closed = f.document().downgrade();
        let next = Tree::new(HEADER);
        f.workspace
            .update(&mut f.cx, |w, cx| w.prepare_folder(next.0.clone(), cx))
            .detach();
        if already_read {
            f.draw();
        }
        // r3 F1(a), decision 1: closing a clean document never cancels a
        // folder read or its already displayed unsaved-document confirmation.
        f.cx.update(|w, cx| {
            assert!(
                matches!(
                    &f.workspace.read(cx).folder_change().unwrap().status,
                    FolderStatus::Confirmation(_) if already_read
                ) || matches!(
                    &f.workspace.read(cx).folder_change().unwrap().status,
                    FolderStatus::Reading if !already_read
                )
            );
            f.view.update(cx, |v, cx| v.close_selected(w, cx));
            assert!(f.workspace.read(cx).folder_change().is_some());
        });
        f.draw();
        assert!(closed.upgrade().is_none());
        if already_read {
            assert!(f.workspace.read_with(&f.cx, |w, _| matches!(
                &w.folder_change().unwrap().status,
                FolderStatus::Confirmation(_)
            )));
            f.update(|v, w, cx| v.confirm(w, cx));
        }
        assert_eq!(
            f.workspace.read_with(&f.cx, |w, cx| w
                .project()
                .unwrap()
                .read(cx)
                .root()
                .to_path_buf()),
            next.0
        );
        assert!(f.workspace.read_with(&f.cx, |w, _| w.visible().is_none()));
    }
}

#[test]
fn cancelling_document_confirmation_keeps_folder_read_request() {
    let mut f = Fixture::new(HEADER);
    f.open();
    f.edit("# unsaved\n");
    f.select(1, 0);
    f.update(|v, w, cx| v.close_selected(w, cx));
    let next = Tree::new(HEADER);
    // r3 F1(a): cancel only the displayed document confirmation while the
    // folder read is queued, before the deterministic executor can finish it.
    f.cx.update(|w, cx| {
        f.workspace
            .update(cx, |workspace, cx| {
                workspace.prepare_folder(next.0.clone(), cx)
            })
            .detach();
        f.view.update(cx, |v, cx| v.cancel_confirmation(w, cx));
        assert!(matches!(
            &f.workspace.read(cx).folder_change().unwrap().status,
            FolderStatus::Reading
        ));
    });
    f.draw();
    assert!(f.workspace.read_with(&f.cx, |w, _| w.visible().is_some()));
    assert!(f.workspace.read_with(&f.cx, |w, _| matches!(
        &w.folder_change().unwrap().status,
        FolderStatus::Confirmation(_)
    )));
    assert_eq!(
        f.view
            .read_with(&f.cx, |v, _| v.confirmation_label.clone())
            .as_deref(),
        Some("바꾸기(저장하지 않은 편집을 잃음)")
    );
    f.update(|v, w, cx| v.confirm(w, cx));
    assert_eq!(
        f.workspace.read_with(&f.cx, |w, cx| w
            .project()
            .unwrap()
            .read(cx)
            .root()
            .to_path_buf()),
        next.0
    );
}

#[test]
fn folder_and_document_confirmations_remain_independent_in_both_orders() {
    for folder_first in [false, true] {
        for close_document in [false, true] {
            let mut f = Fixture::new(HEADER);
            f.open();
            f.edit("# unsaved\n");
            f.select(1, 0);
            let next = Tree::new(HEADER);
            if folder_first {
                f.folder(next.0.clone());
            }
            f.update(|v, w, cx| v.close_selected(w, cx));
            if !folder_first {
                f.folder(next.0.clone());
            }
            // r3 F1(b): both requests survive either start order. The visible
            // document confirmation contains only its own name and says why
            // the folder confirmation is waiting.
            f.view.read_with(&f.cx, |v, _| {
                assert!(v.close_confirmation.is_some());
                assert_eq!(
                    v.confirmation_label.as_deref(),
                    Some("닫기(저장하지 않은 편집을 잃음)")
                );
                assert_eq!(v.confirmation_names.len(), 1);
                assert_eq!(
                    v.folder_notice.as_deref(),
                    Some("문서 닫기 확인을 마친 뒤 폴더 바꾸기를 확인하세요")
                );
            });
            f.update(|v, w, cx| {
                if close_document {
                    v.confirm(w, cx);
                } else {
                    v.cancel_confirmation(w, cx);
                }
            });
            f.workspace.read_with(&f.cx, |w, cx| {
                assert_eq!(w.project().unwrap().read(cx).root(), f.tree.0);
                assert_eq!(w.visible().is_none(), close_document);
                assert!(matches!(
                    &w.folder_change().unwrap().status,
                    FolderStatus::Confirmation(_)
                ));
            });
            assert_eq!(
                f.view
                    .read_with(&f.cx, |v, _| v.confirmation_label.clone())
                    .as_deref(),
                Some("바꾸기(저장하지 않은 편집을 잃음)")
            );
            f.update(|v, w, cx| v.confirm(w, cx));
            assert_eq!(
                f.workspace.read_with(&f.cx, |w, cx| {
                    w.project().unwrap().read(cx).root().to_path_buf()
                }),
                next.0
            );
        }
    }
}

fn assert_close_is_rejected_during_save(confirm: bool) {
    let mut f = Fixture::new(HEADER);
    f.open();
    if confirm {
        f.edit("# unsaved\n");
    }
    f.select(1, 0);
    if confirm {
        f.update(|v, w, cx| v.close_selected(w, cx));
        assert!(
            f.view
                .read_with(&f.cx, |v, _| v.close_confirmation.is_some())
        );
    }
    let doc = f.document();
    let attempts = Rc::new(Cell::new(0));
    let seen = attempts.clone();
    f.update(|_, w, cx| {
        cx.subscribe_in(&doc, w, move |v, doc, event: &DocumentEvent, w, cx| {
            if !matches!(event.0.result, OperationResult::Saving) {
                return;
            }
            // r3 F2 / AC9 / decision 3: act on an actual saving snapshot,
            // not on a completed save or a fake row flag. No sleep or IO gate.
            assert!(doc.read(cx).snapshot().saving);
            seen.set(seen.get() + 1);
            if confirm {
                v.confirm(w, cx);
            } else {
                v.close_selected(w, cx);
            }
            let workspace = v.workspace.read(cx);
            assert_eq!(workspace.visible(), Some(doc));
            assert!(
                workspace
                    .project()
                    .unwrap()
                    .read(cx)
                    .documents()
                    .contains(doc)
            );
            assert_eq!(v.close_confirmation.is_some(), confirm);
            assert_eq!(
                v.notice.as_deref(),
                Some("저장 중인 문서는 닫을 수 없습니다")
            );
        })
        .detach();
    });
    drop(doc.read_with(&f.cx, |d, _| d.submit(DocumentCommand::Save)));
    f.draw();
    assert_eq!(attempts.get(), 1, "the close action must run while saving");
    assert_eq!(f.document(), doc);
    doc.read_with(&f.cx, |d, _| {
        assert!(!d.snapshot().saving);
        assert!(matches!(
            &d.last_operation().unwrap().result,
            OperationResult::Saved(Ok(_))
        ));
    });
}

#[test]
fn list_close_keeps_a_saving_document_open() {
    assert_close_is_rejected_during_save(false);
}

#[test]
fn confirmation_keeps_a_saving_document_open() {
    assert_close_is_rejected_during_save(true);
}

#[test]
fn tree_does_not_poll_and_lost_items_disappear_after_explicit_refresh() {
    let mut f = Fixture::new(HEADER);
    f.folder(f.tree.0.clone());
    f.select(0, 0);
    f.cx.simulate_keystrokes("right");
    f.draw();
    let count = f.view.read_with(&f.cx, |v, _| v.read_count);
    // Decision 2/PF-4: neither time nor activation asks for another directory.
    f.cx.executor()
        .advance_clock(std::time::Duration::from_secs(3600));
    f.cx.deactivate_window();
    f.cx.update(|w, _| w.activate_window());
    f.draw();
    assert_eq!(f.view.read_with(&f.cx, |v, _| v.read_count), count);
    fs::remove_file(f.tree.0.join("A 하위/안.csv")).unwrap();
    fs::remove_dir(f.tree.0.join("A 하위")).unwrap();
    f.update(|v, _, cx| v.refresh(cx));
    assert!(!f.view.read_with(&f.cx, |v, _| {
        v.tree_rows.iter().any(|r| r.path.starts_with("A 하위"))
    }));
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.expanded.contains(Path::new("A 하위")))
    );
}

#[test]
fn search_selection_and_latest_request_never_rebind_old_coordinates() {
    let mut f = Fixture::new(&format!("{HEADER}# 한\n1,1,Fake,,,한\n"));
    f.open();
    f.input(0, "한");
    f.select(3, 1);
    let selection = f.view.read_with(&f.cx, |v, cx| {
        v.selection
            .as_ref()
            .unwrap()
            .read(cx)
            .selection()
            .unwrap()
            .clone()
    });
    assert!(matches!(selection.target, SelectionTarget::Row(_)));
    f.select(3, 0);
    assert_eq!(
        f.view.read_with(&f.cx, |v, cx| v
            .selection
            .as_ref()
            .unwrap()
            .read(cx)
            .selection()
            .unwrap()
            .target),
        selection.target
    );
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.notice
            .as_ref()
            .unwrap()
            .contains("공유 선택 대상이 없습니다")
    }));
    let (old_token, old_result) = f.view.read_with(&f.cx, |v, _| {
        (v.search_token.clone(), v.search.clone().unwrap())
    });
    // Deterministic completion order without sleep: a completion for the old
    // query/revision is injected after the new request has been published.
    f.input(0, "Fake");
    f.update(|v, _, cx| v.publish_search(old_token.clone(), old_result.clone(), cx));
    assert_eq!(
        f.view
            .read_with(&f.cx, |v, _| v.search.as_ref().unwrap().query.clone()),
        "Fake"
    );
    f.edit(&format!("{HEADER}1,1,Other,,,new\n"));
    f.update(|v, _, cx| v.publish_search(old_token, old_result, cx));
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.search.as_ref().unwrap().rows.is_empty())
    );
}

#[test]
fn tc_and_slot_selection_follow_stamp_and_missing_has_no_highlight() {
    let mut f = Fixture::new(&format!(
        "{HEADER}2,3,Fake,,,a\n1,1,Fake,,,b\n2,3,Fake,,,c\n"
    ));
    f.open();
    f.select(2, 0);
    assert_eq!(
        f.view.read_with(&f.cx, |v, _| v.highlighted),
        Some(SelectionTarget::TestCase(2))
    );
    f.select(2, 1);
    assert_eq!(
        f.view.read_with(&f.cx, |v, _| v.highlighted),
        Some(SelectionTarget::Slot(hbs_doc::SlotKey {
            tc: 2,
            sequence: 3
        }))
    );
    f.edit(&format!("{HEADER}1,1,Fake,,,only\n"));
    assert_eq!(f.view.read_with(&f.cx, |v, _| v.highlighted), None);
    assert_eq!(
        f.view.read_with(&f.cx, |v, _| v.presence),
        Some(hbs_project::selection::Presence::Missing)
    );
    f.view.read_with(&f.cx, |v, _| {
        assert_eq!(
            v.tc.as_ref().unwrap().stamp,
            v.snapshot.as_ref().unwrap().stamp
        )
    });
    let fixture = Document::parse(hbs_project::fixtures::MIXED_TC).unwrap();
    let tc = data::prepare_tc(stamp(), &fixture);
    assert_eq!(tc.rows.len(), 2);
    assert_eq!(tc.unindexed, 1);
}

#[test]
fn navigation_shows_all_outcomes_and_requires_an_explicit_ambiguous_choice() {
    let mut f = Fixture::new(&format!(
        "{HEADER}1,1,Fake,,,one\n1,1,Fake,,,two\n1,2,Unique,,,three\n"
    ));
    f.open();
    f.input(1, "1");
    f.input(2, "2");
    f.input(3, "Unique");
    f.update(|v, _, cx| v.navigate(cx));
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.navigation_status.contains("정확"))
    );
    let before = f.view.read_with(&f.cx, |v, cx| {
        v.selection
            .as_ref()
            .unwrap()
            .read(cx)
            .selection()
            .unwrap()
            .target
    });
    f.input(2, "1");
    f.input(3, "Fake");
    f.update(|v, _, cx| v.navigate(cx));
    assert_eq!(f.view.read_with(&f.cx, |v, _| v.navigation.rows.len()), 2);
    assert_eq!(
        f.view.read_with(&f.cx, |v, cx| v
            .selection
            .as_ref()
            .unwrap()
            .read(cx)
            .selection()
            .unwrap()
            .target),
        before
    );
    f.select(4, 1);
    assert_ne!(
        f.view.read_with(&f.cx, |v, cx| v
            .selection
            .as_ref()
            .unwrap()
            .read(cx)
            .selection()
            .unwrap()
            .target),
        before
    );
    f.input(3, "");
    f.update(|v, _, cx| v.navigate(cx));
    f.view.read_with(&f.cx, |v, _| {
        assert!(v.navigation_status.contains("슬롯까지"));
        assert_eq!(
            v.navigation.request.as_ref(),
            "TC 1 · Sequence 1 · 명령 없음"
        );
    });
    f.input(1, "9");
    f.update(|v, _, cx| v.navigate(cx));
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.navigation_status.contains("없음"))
    );
    f.input(1, " 1");
    f.update(|v, _, cx| v.navigate(cx));
    f.view.read_with(&f.cx, |v, _| {
        assert_eq!(
            v.navigation.request.as_ref(),
            "TC  1 · Sequence 1 · 명령 없음"
        );
        assert_eq!(v.navigation.rows[0].label.as_ref(), "TC#: 둘레 공백");
    });
    f.input(1, "1");
    f.input(3, "Fake");
    f.update(|v, _, cx| v.navigate(cx));
    f.edit(&format!("{HEADER}1,2,Changed,,,new\n"));
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.navigation_status.contains("낡음"))
    );
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.navigation.rows.iter().all(|r| r.target.is_none())
    }));
}

#[test]
fn navigation_request_preserves_literals_and_marks_line_breaks_and_controls() {
    use hbs_project::selection::{NavigationSnapshot, OwnedReference};

    let mut f = Fixture::new(HEADER);
    f.open();
    let cases = [
        (
            OwnedReference {
                tc: r#" 01"\ "#.into(),
                sequence: r#"+2'\"#.into(),
                command: Some(r#" 한글"'\명령 "#.into()),
            },
            r#"TC  01"\  · Sequence +2'\ · Command  한글"'\명령 "#,
        ),
        (
            OwnedReference {
                tc: "1\n2\r\n3\r4".into(),
                sequence: "5\t6\0\u{1b}\u{7f}\u{85}".into(),
                command: Some("한\u{2028}글\u{2029}끝".into()),
            },
            concat!(
                "TC 1〈줄바꿈 LF〉2〈캐리지 리턴 CR〉〈줄바꿈 LF〉3〈캐리지 리턴 CR〉4",
                " · Sequence 5〈탭〉6〈제어 문자 U+0000〉〈제어 문자 U+001B〉",
                "〈제어 문자 U+007F〉〈제어 문자 U+0085〉",
                " · Command 한〈줄 구분 U+2028〉글〈문단 구분 U+2029〉끝",
            ),
        ),
        (
            OwnedReference {
                tc: "".into(),
                sequence: "".into(),
                command: None,
            },
            "TC  · Sequence  · 명령 없음",
        ),
    ];
    f.view.read_with(&f.cx, |v, _| {
        let snapshot = v.snapshot.as_ref().unwrap();
        for (reference, expected) in cases {
            // Exercise the display boundary directly: one-line inputs reject
            // line breaks, but navigation snapshots may carry external values.
            let navigation = NavigationSnapshot {
                stamp: snapshot.stamp.clone(),
                current_stamp: snapshot.stamp.clone(),
                reference: reference.clone(),
                pending: true,
                result: None,
            };
            let display = navigation::NavigationDisplay::prepare(Some(&navigation), Some(snapshot));
            assert_eq!(display.request.as_ref(), expected);
            assert_eq!(display.status.as_ref(), "조회 중 · 현재");
            assert_eq!(navigation.reference, reference);
        }
        assert_eq!(snapshot.document.source(), HEADER);
    });
}

#[test]
fn navigation_incomplete_labels_keep_original_quotes_and_visible_controls() {
    let text = format!("{HEADER} 1,1,Fake,,,\"원문 \"\"인용\"\"\\\t\0\"\n");
    let mut f = Fixture::new(&text);
    f.open();
    f.input(1, "1");
    f.input(2, "1");
    f.update(|v, _, cx| v.navigate(cx));
    f.view.read_with(&f.cx, |v, _| {
        assert_eq!(
            v.navigation.status.as_ref(),
            "조회 완료 · 현재 · 미확정 · 부분 관찰"
        );
        assert_eq!(
            v.navigation.rows.iter().map(|r| r.label.as_ref()).collect::<Vec<_>>(),
            [
                "부분 관찰(완전한 결과 아님) · 없음",
                "2줄 · TC#: 둘레 공백 · 원문:  1,1,Fake,,,\"원문 \"\"인용\"\"\\〈탭〉〈제어 문자 U+0000〉\"",
            ]
        );
        assert!(v.navigation.rows.iter().all(|r| r.target.is_none()));
        assert_eq!(v.snapshot.as_ref().unwrap().document.source(), text);
    });
}

#[test]
fn composing_keys_do_not_activate_the_explorer_and_tab_stays_in_region() {
    let mut f = Fixture::new(HEADER);
    f.open();
    f.update(|v, w, cx| {
        v.choose_page(3, w, cx);
        let input = v.inputs[0].clone();
        w.focus(&input.read(cx).focus_handle(cx), cx);
        input.update(cx, |i, cx| {
            i.replace_and_mark_text_in_range(None, "한", None, w, cx)
        });
    });
    let reads = f.view.read_with(&f.cx, |v, _| v.read_count);
    f.cx.simulate_keystrokes("enter escape right left ctrl-r");
    f.draw();
    assert_eq!(f.view.read_with(&f.cx, |v, _| v.read_count), reads);
    assert!(
        f.view
            .read_with(&f.cx, |v, cx| v.inputs[0].read(cx).value().is_empty())
    );
    f.cx.update(|w, cx| {
        let input = f.view.read(cx).inputs[0].clone();
        input.update(cx, |i, cx| i.unmark_text(w, cx));
    });
    f.draw();
    assert_eq!(
        f.view
            .read_with(&f.cx, |v, cx| v.inputs[0].read(cx).value().to_owned()),
        "한"
    );
    for _ in 0..18 {
        f.cx.simulate_keystrokes("tab");
    }
    f.draw();
    assert!(f.cx.update(|w, cx| {
        let v = f.view.read(cx);
        v.buttons.iter().any(|h| h.is_focused(w))
            || v.inputs[0].read(cx).focus_handle(cx).is_focused(w)
            || v.lists[3].read(cx).focus_handle(cx).is_focused(w)
    }));
}

#[test]
fn virtual_tree_and_fifty_thousand_line_search_only_construct_visible_rows() {
    use hbs_project::{DirectoryEntry, DirectoryListing, EntryKind, FileFacts};
    use std::collections::{HashMap, HashSet};
    let listing = Arc::new(DirectoryListing {
        path: PathBuf::from("fake-root"),
        truncated: true,
        entries: (0..4096)
            .map(|i| DirectoryEntry {
                name: format!("{i:04}.csv").into(),
                kind: EntryKind::File,
                facts: FileFacts {
                    size: 0,
                    created_ticks: 0,
                    modified_ticks: 0,
                    attributes: 0,
                },
            })
            .collect(),
    });
    let rows = Arc::new(data::flatten_tree(
        &HashMap::from([(PathBuf::new(), data::DirectoryState::Ready(listing))]),
        &HashSet::new(),
    ));
    let mut f = Fixture::new(&"# needle\n".repeat(50_000));
    f.update(|v, _, cx| {
        v.tree_rows = rows;
        v.lists[0].update(cx, |l, cx| l.set_count(v.tree_rows.len(), cx));
    });
    for index in [0, 2048, 4096] {
        f.select(0, index);
        f.view.read_with(&f.cx, |v, cx| {
            let frame = v.lists[0].read(cx).frame();
            assert!(frame.constructed > 0 && frame.constructed < 40, "{frame:?}");
            assert!(frame.constructed <= frame.painted.len() + 4);
        });
    }
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.tree_rows[4096].label.contains("4,096"))
    );
    f.open();
    f.input(0, "needle");
    assert_eq!(
        f.view
            .read_with(&f.cx, |v, _| v.search.as_ref().unwrap().rows.len()),
        4096
    );
    for index in [0, 2048, 4095] {
        f.select(3, index);
        f.view.read_with(&f.cx, |v, cx| {
            let frame = v.lists[3].read(cx).frame();
            assert!(frame.constructed > 0 && frame.constructed < 40, "{frame:?}");
            assert!(frame.constructed <= frame.painted.len() + 4);
        });
    }
}

#[test]
fn link_kinds_lossy_names_empty_and_failed_folders_are_explicit() {
    use hbs_project::{DirectoryEntry, DirectoryListing, EntryKind, FileFacts};
    use std::collections::{HashMap, HashSet};
    let entries = [
        EntryKind::SymbolicLink,
        EntryKind::Junction,
        EntryKind::ReparsePoint(123),
        EntryKind::Other,
    ]
    .map(|kind| DirectoryEntry {
        name: format!("{kind:?}").into(),
        kind,
        facts: FileFacts {
            size: 0,
            created_ticks: 0,
            modified_ticks: 0,
            attributes: 6,
        },
    });
    let listing = Arc::new(DirectoryListing {
        path: PathBuf::from("fake"),
        entries: entries.into(),
        truncated: false,
    });
    let rows = data::flatten_tree(
        &HashMap::from([(PathBuf::new(), data::DirectoryState::Ready(listing))]),
        &HashSet::new(),
    );
    assert_eq!(rows.len(), 4);
    assert!(
        rows.iter()
            .all(|r| r.label.contains("숨김") && r.label.contains("시스템"))
    );
    assert!(rows[1].label.contains("junction"));
    assert!(rows[2].label.contains("reparse"));
    let failed = data::flatten_tree(
        &HashMap::from([(
            PathBuf::new(),
            data::DirectoryState::Failed("명시 원인".into()),
        )]),
        &HashSet::new(),
    );
    assert_eq!(failed[0].label.as_ref(), "명시 원인");
    let empty = Arc::new(DirectoryListing {
        path: PathBuf::from("fake"),
        entries: Vec::new(),
        truncated: false,
    });
    assert_eq!(
        data::flatten_tree(
            &HashMap::from([(PathBuf::new(), data::DirectoryState::Ready(empty))]),
            &HashSet::new()
        )[0]
        .label
        .as_ref(),
        "빈 폴더"
    );
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let name = std::ffi::OsString::from_wide(&[0xD800]);
        let listing = Arc::new(DirectoryListing {
            path: PathBuf::from("fake"),
            entries: vec![DirectoryEntry {
                name: name.clone(),
                kind: EntryKind::File,
                facts: FileFacts {
                    size: 0,
                    created_ticks: 0,
                    modified_ticks: 0,
                    attributes: 0,
                },
            }],
            truncated: false,
        });
        let rows = data::flatten_tree(
            &HashMap::from([(PathBuf::new(), data::DirectoryState::Ready(listing))]),
            &HashSet::new(),
        );
        assert_eq!(rows[0].path, PathBuf::from(name));
        assert!(rows[0].label.contains("이름 표시 손실"));
    }
}

#[test]
fn cancelled_picker_changes_nothing_and_failed_file_open_keeps_visible_document() {
    let mut f = Fixture::new(HEADER);
    f.open();
    let original = f.document().entity_id();
    f.cx.update(|w, cx| prompt_open(f.workspace.clone(), w, cx));
    f.cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files && !options.multiple);
        None
    });
    f.draw();
    assert_eq!(f.document().entity_id(), original);
    fs::write(f.tree.0.join("bad.csv"), [255, 254]).unwrap();
    f.workspace
        .update(&mut f.cx, |w, cx| w.open_path(f.tree.0.join("bad.csv"), cx))
        .detach();
    f.draw();
    assert_eq!(f.document().entity_id(), original);
    assert!(f.workspace.read_with(&f.cx, |w, _| {
        w.open_error().unwrap().to_string().contains("InvalidUtf8")
    }));
}

#[test]
fn tree_keyboard_opens_root_relative_csv_and_keeps_folder_cursor_on_expand() {
    let mut f = Fixture::new(HEADER);
    f.folder(f.tree.0.clone());
    f.select(0, 0);
    f.cx.simulate_keystrokes("right");
    f.draw();
    assert_eq!(
        f.view
            .read_with(&f.cx, |v, cx| v.lists[0].read(cx).selected()),
        Some(0)
    );
    f.cx.simulate_keystrokes("left");
    f.draw();
    assert!(
        !f.view
            .read_with(&f.cx, |v, _| v.expanded.contains(Path::new("A 하위")))
    );
    f.select(0, 1);
    f.cx.simulate_keystrokes("enter");
    f.draw();
    assert_eq!(
        f.document().read_with(&f.cx, |d, _| d
            .snapshot()
            .disk
            .path()
            .file_name()
            .unwrap()
            .to_owned()),
        "B.CSV"
    );
    let id = f.document().entity_id();
    f.cx.simulate_keystrokes("enter");
    f.draw();
    assert_eq!(f.document().entity_id(), id);
}

#[test]
fn tree_pointer_opens_csv_without_a_second_activation_or_list_reentry() {
    let mut f = Fixture::new(HEADER);
    f.folder(f.tree.0.clone());
    let bounds = f.view.read_with(&f.cx, |v, cx| {
        v.lists[0]
            .read(cx)
            .frame()
            .painted
            .iter()
            .find(|(i, _)| *i == 1)
            .unwrap()
            .1
    });
    f.cx.simulate_click(bounds.center(), gpui::Modifiers::default());
    f.draw();
    assert_eq!(
        f.document().read_with(&f.cx, |d, _| d
            .snapshot()
            .disk
            .path()
            .file_name()
            .unwrap()
            .to_owned()),
        "B.CSV"
    );
    assert_eq!(
        f.workspace.read_with(&f.cx, |w, cx| w
            .project()
            .unwrap()
            .read(cx)
            .documents()
            .len()),
        1
    );
}

#[test]
fn folder_read_expand_refresh_failure_and_file_open_share_workspace() {
    let mut f = Fixture::new(&format!("{HEADER}1,1,Fake,,,한글\n"));
    f.folder(f.tree.0.clone());
    f.view.read_with(&f.cx, |v, _| {
        assert_eq!(v.tree_rows.len(), 4);
        assert_eq!(v.tree_rows[0].label.as_ref(), "A 하위 · 접힘");
        assert_eq!(v.tree_rows[1].label.as_ref(), "B.CSV");
    });
    f.update(|v, _, cx| {
        v.lists[0].update(cx, |l, cx| l.select(0, cx)).unwrap();
        v.expand(true, cx);
    });
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.tree_rows
            .iter()
            .any(|r| r.path == Path::new("A 하위/안.csv"))
    }));
    let reads = f.view.read_with(&f.cx, |v, _| v.read_count);
    f.update(|v, _, cx| {
        v.lists[0].update(cx, |l, cx| l.select(0, cx)).unwrap();
        v.expand(false, cx);
    });
    f.update(|v, _, cx| {
        v.lists[0].update(cx, |l, cx| l.select(0, cx)).unwrap();
        v.expand(true, cx);
    });
    assert_eq!(f.view.read_with(&f.cx, |v, _| v.read_count), reads);
    fs::write(f.tree.0.join("A 하위/새.csv"), HEADER).unwrap();
    f.update(|v, _, cx| v.refresh(cx));
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.tree_rows
            .iter()
            .any(|r| r.path == Path::new("A 하위/새.csv"))
    }));
    f.open();
    let original = f
        .workspace
        .read_with(&f.cx, |w, _| w.visible().unwrap().entity_id());
    f.folder(f.tree.0.join("missing"));
    assert_eq!(
        f.workspace
            .read_with(&f.cx, |w, _| w.visible().unwrap().entity_id()),
        original
    );
    assert!(f.view.read_with(&f.cx, |v, _| v.folder_notice.is_some()));
    f.open();
    assert_eq!(
        f.workspace
            .read_with(&f.cx, |w, _| w.visible().unwrap().entity_id()),
        original
    );
}
