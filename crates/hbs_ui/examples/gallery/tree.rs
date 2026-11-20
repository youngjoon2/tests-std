//! Gallery page `트리` (S1-CG plan 1.4): a `Tree` of invented folders and files with
//! expand and collapse.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};
use hbs_ui::{
    UiAppearance,
    icons::Icon,
    tree::{Tree, TreeEvent, TreeRow, TreeSource},
};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

pub(crate) const TITLE: &str = "트리";

/// One node of the invented hierarchy.
struct Node {
    id: &'static str,
    parent: Option<&'static str>,
    label: &'static str,
    folder: bool,
    detail: Option<&'static str>,
}

const fn node(
    id: &'static str,
    parent: Option<&'static str>,
    label: &'static str,
    folder: bool,
    detail: Option<&'static str>,
) -> Node {
    Node {
        id,
        parent,
        label,
        folder,
        detail,
    }
}

/// The invented hierarchy. The page owns it and the expansion state; the tree only shows
/// the visible rows.
const NODES: [Node; 11] = [
    node("bench", None, "견본 벤치", true, None),
    node("bench/power", Some("bench"), "전원", true, None),
    node(
        "bench/power/voltage",
        Some("bench/power"),
        "전압 확인.hbt",
        false,
        Some("견본 12줄"),
    ),
    node(
        "bench/power/limit",
        Some("bench/power"),
        "전류 한계.hbt",
        false,
        None,
    ),
    node("bench/link", Some("bench"), "통신", true, None),
    node(
        "bench/link/serial",
        Some("bench/link"),
        "직렬 견본.hbt",
        false,
        None,
    ),
    node("bench/readme", Some("bench"), "읽어 보기.md", false, None),
    node("many", None, "많은 견본", true, Some("파일 2 000개")),
    node("profiles", None, "프로필", true, None),
    node(
        "profiles/board",
        Some("profiles"),
        "견본 보드.toml",
        false,
        None,
    ),
    node("notes", None, "메모.txt", false, None),
];
/// The folder whose files are generated, to show a long tree.
const GENERATED: &str = "many";
const GENERATED_FILES: usize = 2_000;

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| TreePage::new(appearance, tab_base, cx)).into()
}

/// The tree, the ids of the expanded folders, and the last thing the tree reported.
struct TreePage {
    appearance: Entity<UiAppearance>,
    tree: Entity<Tree>,
    expanded: HashSet<&'static str>,
    status: SharedString,
}

impl TreePage {
    fn new(appearance: Entity<UiAppearance>, tab_base: isize, cx: &mut Context<Self>) -> Self {
        let tree = cx.new(|cx| Tree::new("폴더 없음", appearance.clone(), tab_base, cx));
        cx.subscribe(&tree, |this, _, event: &TreeEvent, cx| {
            this.tree_event(event, cx)
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let mut page = Self {
            appearance,
            tree,
            expanded: HashSet::from(["bench", "bench/power"]),
            status: "아직 고르지 않음 · Enter, Space, 두 번 누르기로 열기".into(),
        };
        page.show(cx);
        page
    }

    /// Gives the tree the rows that are visible with the current expansion. The page has
    /// about two thousand rows and makes them here; an owner of many rows makes them on the
    /// background executor (`hbs_ui.md` 46.18).
    fn show(&mut self, cx: &mut Context<Self>) {
        let mut rows = Vec::new();
        visible(None, 0, &self.expanded, &mut rows);
        let source: Rc<dyn TreeSource> = Rc::new(PageRows::new(rows));
        self.tree.update(cx, |tree, cx| tree.set_source(source, cx));
        cx.notify();
    }

    fn tree_event(&mut self, event: &TreeEvent, cx: &mut Context<Self>) {
        match event {
            TreeEvent::Selected { id } => self.status = format!("선택: {id}").into(),
            TreeEvent::Activated { id } => self.status = format!("열기: {id}").into(),
            TreeEvent::ToggleRequested { id, expand } => {
                if let Some(node) = NODES.iter().find(|node| node.id == id.as_ref()) {
                    if *expand {
                        self.expanded.insert(node.id);
                    } else {
                        self.expanded.remove(node.id);
                    }
                    self.show(cx);
                }
            }
        }
        cx.notify();
    }
}

/// The page's visible rows with the two tables a tree source answers from: the row of each
/// id and the parent of each row, made once for each expansion.
struct PageRows {
    rows: Vec<TreeRow>,
    positions: HashMap<SharedString, usize>,
    parents: Vec<Option<usize>>,
}

impl PageRows {
    fn new(rows: Vec<TreeRow>) -> Self {
        let positions = rows
            .iter()
            .enumerate()
            .map(|(index, row)| (row.id.clone(), index))
            .collect();
        // The rows of the open folders above the current row, one per depth.
        let mut open: Vec<usize> = Vec::new();
        let parents = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                open.truncate(usize::from(row.depth));
                let parent = open.last().copied();
                open.push(index);
                parent
            })
            .collect();
        Self {
            rows,
            positions,
            parents,
        }
    }
}

impl TreeSource for PageRows {
    fn len(&self) -> usize {
        self.rows.len()
    }

    fn row(&self, index: usize) -> Option<TreeRow> {
        self.rows.get(index).cloned()
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.positions.get(id).copied()
    }

    fn parent(&self, index: usize) -> Option<usize> {
        self.parents.get(index).copied().flatten()
    }
}

/// Appends the visible children of `parent` at `depth`, in the order of [`NODES`].
fn visible(
    parent: Option<&str>,
    depth: u16,
    expanded: &HashSet<&'static str>,
    rows: &mut Vec<TreeRow>,
) {
    for node in &NODES {
        if node.parent != parent {
            continue;
        }
        let Node {
            id,
            label,
            folder,
            detail,
            ..
        } = *node;
        let open = folder.then(|| expanded.contains(id));
        rows.push(TreeRow {
            id: id.into(),
            depth,
            label: label.into(),
            detail: detail.map(SharedString::from),
            icon: Some(match open {
                Some(true) => Icon::FolderOpen,
                Some(false) => Icon::Folder,
                None => Icon::File,
            }),
            expanded: open,
        });
        if open != Some(true) {
            continue;
        }
        if id == GENERATED {
            rows.extend((0..GENERATED_FILES).map(|i| TreeRow {
                id: format!("{GENERATED}/{i}").into(),
                depth: depth + 1,
                label: format!("견본 파일 {i}.hbt").into(),
                detail: None,
                icon: Some(Icon::File),
                expanded: None,
            }));
        } else {
            visible(Some(id), depth + 1, expanded, rows);
        }
    }
}

impl Render for TreePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = self.appearance.read(cx).snapshot().metrics;
        div()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()))
            .size_full()
            .min_h_0()
            .child(div().flex_shrink_0().child(self.status.clone()))
            .child(div().flex_1().min_h_0().child(self.tree.clone()))
    }
}

#[cfg(test)]
// In-memory events and frames only; no native window is opened.
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;
    use gpui::{Focusable, TestAppContext, VisualTestContext, size};

    fn open(cx: &mut TestAppContext) -> (Entity<TreePage>, VisualTestContext) {
        cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            TreePage::new(appearance, 100, cx)
        });
        let page = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, cx| {
            window.activate_window();
            let focus = page.read(cx).tree.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
        });
        draw(&mut cx);
        (page, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    fn select(page: &Entity<TreePage>, id: &str, cx: &mut VisualTestContext) {
        cx.update(|_, cx| {
            let tree = page.read(cx).tree.clone();
            tree.update(cx, |tree, cx| tree.select(id, cx)).unwrap();
        });
        draw(cx);
    }

    fn painted(page: &Entity<TreePage>, cx: &mut VisualTestContext) -> usize {
        cx.update(|_, cx| page.read(cx).tree.read(cx).frame().rows.len())
    }

    fn status(page: &Entity<TreePage>, cx: &mut VisualTestContext) -> String {
        cx.update(|_, cx| page.read(cx).status.to_string())
    }

    #[gpui::test]
    fn the_page_expands_and_collapses_on_the_trees_requests(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        // bench, power, voltage, limit, link, readme, many, profiles, notes.
        assert_eq!(painted(&page, &mut cx), 9);
        select(&page, "bench/link", &mut cx);
        cx.simulate_keystrokes("right");
        draw(&mut cx);
        assert_eq!(painted(&page, &mut cx), 10, "the link folder opened");
        assert!(cx.update(|_, cx| page.read(cx).expanded.contains("bench/link")));
        cx.simulate_keystrokes("right");
        draw(&mut cx);
        assert_eq!(status(&page, &mut cx), "선택: bench/link/serial");
        cx.simulate_keystrokes("enter");
        draw(&mut cx);
        assert_eq!(status(&page, &mut cx), "열기: bench/link/serial");
        cx.simulate_keystrokes("left left");
        draw(&mut cx);
        assert_eq!(painted(&page, &mut cx), 9, "the link folder closed again");
        let selected = cx.update(|_, cx| page.read(cx).tree.read(cx).selected());
        assert_eq!(selected.as_deref(), Some("bench/link"));
    }

    #[gpui::test]
    fn the_generated_folder_stays_bounded_when_open(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        select(&page, "many", &mut cx);
        cx.simulate_keystrokes("space");
        draw(&mut cx);
        cx.simulate_keystrokes("end");
        draw(&mut cx);
        let frame = cx.update(|_, cx| page.read(cx).tree.read(cx).frame());
        assert!(frame.constructed <= frame.rows.len() + 4, "{frame:?}");
        assert!(frame.rows.iter().any(|row| row.selected));
        assert_eq!(status(&page, &mut cx), "선택: notes");
    }
}
