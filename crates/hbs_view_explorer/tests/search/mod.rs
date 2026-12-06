//! Package UXR-NAV (contract change UXR-C2, ADR 0071 decision 3; `ux.md` 4.9 「「찾기」 패널」;
//! `hbs_view_explorer.md` 49.20): the 「찾기」 panel over a real `ProjectSearch` of a scratch
//! folder: the empty states, the head, the file and line rows, and the choice of a line.

use std::path::Path;
use std::sync::Arc;

use gpui::{
    AppContext, Context, Entity, FocusHandle, Render, TestAppContext, VisualTestContext, Window,
    prelude::*,
};
use hbs_ui::{UiAppearance, focus_scope, install_text_input_keymap};
use hbs_view_explorer::{
    SearchFrame, SearchServices, SearchTarget, SearchView, SearchViewEvent, create_search,
};
use hbs_workspace::{
    Documents, PackPlaceInputs, Project, ProjectSearch, Registries, ScanLimits, WorkspaceContext,
};

use crate::support::{Scratch, WINDOW};

struct Host {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    view: Entity<SearchView>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        focus_scope("harness", &self.focus, style)
            .size_full()
            .child(self.view.clone())
    }
}

struct Harness {
    cx: VisualTestContext,
    view: Entity<SearchView>,
    project: Entity<Project>,
}

impl Harness {
    fn new(cx: &mut TestAppContext, scratch: &Scratch) -> Harness {
        cx.update(|cx| install_text_input_keymap(cx).unwrap());
        let documents = cx.new(Documents::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let context = cx.new(WorkspaceContext::new);
        // No pack place: the text search reads no registry.
        let places = PackPlaceInputs::new(Arc::from(scratch.folder(&["no-packs"]).as_path()));
        let registries =
            cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
        let search = cx.new(|cx| {
            ProjectSearch::new(
                documents.clone(),
                project.clone(),
                registries.clone(),
                context.clone(),
                cx,
            )
        });
        let window = cx.open_window(WINDOW, |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
            cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
            let view = create_search(
                SearchServices { search },
                appearance.clone(),
                10,
                window,
                cx,
            );
            Host {
                appearance,
                focus: cx.focus_handle(),
                view,
            }
        });
        let host = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        let view = cx.update(|_, cx| host.read(cx).view.clone());
        cx.update(|window, _| window.activate_window());
        let mut harness = Harness { cx, view, project };
        harness.draw();
        harness
    }

    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    fn frame(&mut self) -> SearchFrame {
        let view = self.view.clone();
        self.cx.update(|_, cx| view.read(cx).frame(cx))
    }

    fn open_folder(&mut self, root: &Path) {
        let project = self.project.clone();
        let opened = self
            .cx
            .update(|_, cx| project.update(cx, |project, cx| project.open_folder(root, cx)));
        assert_eq!(opened, Ok(()));
        self.draw();
    }

    /// Types `query` into the field and asks for the search; does not let it run.
    fn find(&mut self, query: &str) {
        let view = self.view.clone();
        self.cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.set_query(query, window, cx);
                view.find(cx);
            })
        });
    }
}

/// Before any search the panel says `찾은 것 없음` with the way to search; while one runs it
/// says `찾는 중` with [멈춤]; its result is the head (`프로젝트 찾기 · "{검색어}"`, the counts,
/// `현재`), a file row (path, `디스크의 파일`, the count) and a line row (`{n}줄`, the line's text
/// without its indent); a query with no match is `일치 없음`. Choosing the line row is `Go` with
/// the file, the line and the text found. Catches an empty result shown as `일치 없음` before any
/// search, a running search with no state, a line row without its number, a choice that goes
/// nowhere.
#[gpui::test]
fn the_panel_shows_each_state_and_its_rows_go_to_their_line(cx: &mut TestAppContext) {
    let scratch = Scratch::new("search-panel");
    let root = scratch.folder(&["project"]);
    scratch.write(&["project", "a.hbt"], b"test A\n    wait 1 s  # .* here\n");
    let mut h = Harness::new(cx, &scratch);
    h.open_folder(&root);
    let start = h.frame();
    assert!(
        start
            .state
            .as_deref()
            .is_some_and(|state| state.starts_with("찾은 것 없음")),
        "{start:?}"
    );
    assert!(start.query_tools);
    assert!(start.rows.is_empty());

    h.find(".*");
    let running = h.frame();
    assert_eq!(running.state.as_deref(), Some("찾는 중"));
    assert!(running.running);
    h.draw();
    let found = h.frame();
    assert_eq!(
        found.head.as_deref(),
        Some("프로젝트 찾기 · \".*\" · 줄 1개 · 파일 1개 · 현재")
    );
    assert_eq!(found.state, None);
    assert_eq!(
        found.rows,
        [
            (0, "a.hbt".into(), Some("디스크의 파일 · 줄 1개".into())),
            (1, "wait 1 s  # .* here".into(), Some("2줄".into())),
        ]
    );
    let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = events.clone();
    let view = h.view.clone();
    let _subscription = h.cx.update(|_, cx| {
        cx.subscribe(&view, move |_, event: &SearchViewEvent, _| {
            sink.borrow_mut().push(event.clone());
        })
    });
    let ids = h.cx.update(|_, cx| h.view.read(cx).row_ids());
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.activate(&ids[1], cx)));
    assert_eq!(
        std::mem::take(&mut *events.borrow_mut()),
        [SearchViewEvent::Go(SearchTarget {
            path: Arc::from(root.join("a.hbt").as_path()),
            line: 2,
            text: Arc::from("    wait 1 s  # .* here"),
        })]
    );

    h.find("nothing like this");
    h.draw();
    assert_eq!(h.frame().state.as_deref(), Some("일치 없음"));
    drop(h);
    scratch.finish();
}
