//! Tests of the harness itself, so an explorer test that fails points at the explorer.

use super::*;
use hbs_view_explorer::{ExplorerRow, ExplorerRowKind, ExplorerSource, ExplorerState};
use hbs_workspace::fixtures::snapshot_small;
use hbs_workspace::{NavRequest, NavTarget, NavigatorEvent};

const DOC: &str = include_str!("../../../../docs/interfaces/hbs_view_explorer.md");

#[gpui::test]
fn the_harness_opens_an_explorer_over_the_entities_it_holds(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    // The explorer was built over the harness's project: a new project has no folder.
    assert_eq!(h.frame().state, ExplorerState::NoFolder);
    let project = h.project.clone();
    let state = h.cx.update(|_, cx| project.read(cx).state());
    assert_eq!(*state, ProjectState::NoFolder);
    let documents = h.documents.clone();
    assert!(h.cx.update(|_, cx| documents.read(cx).ids().is_empty()));
    // The two setters reach the explorer.
    h.set_state(ProjectState::Ready(snapshot_small()));
    h.set_filter("smoke");
    let frame = h.frame();
    assert_eq!(frame.state, ExplorerState::Ready);
    assert_eq!(frame.filter.as_ref(), "smoke");
}

#[gpui::test]
fn focus_helpers_move_focus_to_the_tree_and_to_the_field(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let tree = h.tree_focus();
    let filter = h.filter_focus();
    assert_ne!(tree, filter);
    assert!(!h.is_focused(&tree) && !h.is_focused(&filter));
    h.focus(&tree);
    assert!(h.is_focused(&tree) && !h.is_focused(&filter));
    h.focus(&filter);
    assert!(h.is_focused(&filter) && !h.is_focused(&tree));
    // A key nobody takes propagates to the end.
    assert!(h.key("f3"));
}

#[gpui::test]
fn the_recorder_receives_the_events_an_entity_emits_after_it_was_made(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let navigator = h.navigator.clone();
    let request = |name: &str| NavRequest {
        path: Arc::from(Path::new(WIDE_ROOT).join(name)),
        target: NavTarget::Start,
    };
    let go = |h: &mut ExplorerHarness, request: NavRequest| {
        let navigator = navigator.clone();
        h.cx.update(|_, cx| navigator.update(cx, |navigator, cx| navigator.go_to(request, cx)));
    };
    go(&mut h, request("before"));
    let events = h.record::<Navigator, NavigatorEvent>(&navigator);
    go(&mut h, request("a"));
    go(&mut h, request("b"));
    assert_eq!(
        events.take(),
        [
            NavigatorEvent::Requested(request("a")),
            NavigatorEvent::Requested(request("b"))
        ]
    );
    assert!(events.take().is_empty());
}

#[gpui::test]
fn open_folder_passes_the_projects_answer_on(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    // A relative path is refused and changes nothing, whatever the project's stage: what
    // the helper returns is the project's own answer.
    assert!(h.open_folder(Path::new("tests")).is_err());
    let project = h.project.clone();
    let state = h.cx.update(|_, cx| project.read(cx).state());
    assert_eq!(*state, ProjectState::NoFolder);
    assert_eq!(h.frame().state, ExplorerState::NoFolder);
}

#[test]
fn write_project_writes_the_fixture_files_and_the_empty_folder() {
    let scratch = Scratch::new("explorer-support");
    write_project(&scratch);
    for (path, bytes) in PROJECT_FILES {
        let file = path
            .split('/')
            .fold(scratch.root().to_path_buf(), |file, segment| {
                file.join(segment)
            });
        assert_eq!(fs::read(&file).unwrap(), bytes, "{path}");
    }
    for folder in PROJECT_EMPTY_FOLDERS {
        let entries = fs::read_dir(scratch.root().join(folder)).unwrap().count();
        assert_eq!(entries, 0, "{folder}");
    }
    let root = scratch.root().to_path_buf();
    scratch.finish();
    assert!(!root.exists());
}

#[test]
fn wide_snapshot_is_accepted_in_the_contract_order_with_the_asked_size() {
    let snapshot = wide_snapshot(3, 4, 7, ScanState::Complete);
    assert_eq!(snapshot.generation(), 7);
    assert_eq!(snapshot.scan(), ScanState::Complete);
    let entries = snapshot.entries();
    assert_eq!(entries.len(), 3 * 5);
    assert_eq!(entries[0].path.as_ref(), Path::new("d00000"));
    assert_eq!(entries[0].kind, EntryKind::Folder);
    assert_eq!(entries[1].path.as_ref(), Path::new(r"d00000\f00000.hbt"));
    assert_eq!((entries[1].depth, entries[1].kind), (1, EntryKind::File));
    assert_eq!(entries[5].path.as_ref(), Path::new("d00001"));
    assert_eq!(snapshot.files().len(), 3 * 4);
    // The product bound is reached without the disk.
    let product = wide_snapshot(100, 499, 1, ScanState::Complete);
    assert_eq!(product.entries().len(), ScanLimits::PRODUCT.entries);
}

#[gpui::test]
fn the_tree_harness_paints_a_given_source(cx: &mut TestAppContext) {
    let mut h = TreeHarness::new(cx);
    assert!(h.frame().empty);
    let rows: Arc<[ExplorerRow]> = Arc::from(vec![ExplorerRow {
        entry: Some(0),
        test: None,
        depth: 0,
        label: "drafts".into(),
        kind: ExplorerRowKind::Folder { expanded: false },
        detail_style: hbs_ui::tree::TreeDetailStyle::Note,
        note: None,
        icon: None,
    }]);
    h.set_source(Rc::new(ExplorerSource::new(Some(1), rows)));
    let frame = h.frame();
    assert!(!frame.empty);
    assert_eq!(frame.rows.len(), 1);
    assert_eq!(frame.rows[0].expanded, Some(false));
}

#[test]
fn the_document_readers_find_sections_tables_and_code_spans() {
    let strings = section(DOC, "### 49.4.1 문구의 표");
    assert!(strings.starts_with("### 49.4.1 문구의 표"));
    // The section ends before the next heading of its level or higher.
    assert!(!strings.contains("### 49.4.2"));
    let whole = section(DOC, "## 49.4 문구, 메모, 아이콘");
    assert!(whole.contains("### 49.4.2") && !whole.contains("## 49.5"));
    let (header, rows) = spec_table(DOC, "### 49.4.1 문구의 표");
    assert_eq!(header, ["상수", "글", "쓰는 곳", "근거"]);
    assert!(rows.len() > 10);
    assert_eq!(code_spans("`a`, `b c` and `"), ["a", "b c"]);
    assert_eq!(code_spans("` · `"), [" · "]);
    // A `|` inside a code span does not split a cell.
    assert_eq!(cells("| `a|b` | c |"), ["`a|b`", "c"]);
}
