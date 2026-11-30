//! Windowless contract-56 harness. Only public model and gpui test APIs are used.
mod tests;

use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Render, TestAppContext, VisualTestContext,
    Window, prelude::*, px, size,
};
use hbs_ui::{UiAppearance, focus_handle, focus_scope, install_text_input_keymap};
use hbs_workspace::{
    Analysis, DocumentEvent, DocumentId, DocumentSnapshot, Documents, Navigator, PackPlaceInputs,
    Project, Registries, ScanLimits, WorkspaceContext,
};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone)]
pub struct Services {
    pub documents: Entity<Documents>,
    pub navigator: Entity<Navigator>,
    pub analysis: Entity<Analysis>,
}
struct Host<V> {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    view: Entity<V>,
}
impl<V: Render> Render for Host<V> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        focus_scope(
            "test-host",
            &self.focus,
            self.appearance.read(cx).snapshot(),
        )
        .size_full()
        .child(self.view.clone())
    }
}
pub struct Harness<V: 'static> {
    pub cx: VisualTestContext,
    pub view: Entity<V>,
    pub services: Services,
    pub id: DocumentId,
    pub path: PathBuf,
    appearance: Entity<UiAppearance>,
    scratch: PathBuf,
}
impl<V: Render> Harness<V> {
    pub fn open(
        cx: &mut TestAppContext,
        bytes: &[u8],
        build: impl FnOnce(
            DocumentId,
            Services,
            Entity<UiAppearance>,
            &mut Window,
            &mut App,
        ) -> Entity<V>,
    ) -> Self {
        let scratch = hbs_testkit::scratch_dir("contract56");
        let path = scratch.join("example.hbt");
        if let Err(error) = fs::write(&path, bytes) {
            panic!("writing scratch document: {error}");
        }
        let documents = cx.new(Documents::new);
        let navigator = cx.new(Navigator::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let context = cx.new(WorkspaceContext::new);
        let places =
            PackPlaceInputs::new(Arc::from(scratch.join("absent-product-place").as_path()));
        let registries =
            cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
        let analysis = cx.new(|cx| {
            Analysis::new(
                documents.clone(),
                project.clone(),
                registries.clone(),
                context.clone(),
                cx,
            )
        });
        let opened = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&opened);
        let subscription = cx.update(|cx| {
            cx.subscribe(&documents, move |_, event: &DocumentEvent, _| {
                sink.borrow_mut().push(event.clone())
            })
        });
        let request = match documents.update(cx, |documents, cx| documents.open(&path, cx)) {
            Ok(request) => request,
            Err(error) => panic!("open refused: {error:?}"),
        };
        cx.run_until_parked();
        drop(subscription);
        let id = match opened.take().into_iter().find_map(|event| match event {
            DocumentEvent::Opened { request: r, id } if r == request => Some(id),
            DocumentEvent::OpenFailed {
                request: r, error, ..
            } if r == request => panic!("open failed: {error:?}"),
            _ => None,
        }) {
            Some(id) => id,
            None => panic!("open emitted no result"),
        };
        let services = Services {
            documents,
            navigator,
            analysis,
        };
        if let Err(error) = cx.update(install_text_input_keymap) {
            panic!("key protection: {error}");
        }
        let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
            let view = build(id, services.clone(), appearance.clone(), window, cx);
            Host {
                appearance,
                focus: focus_handle(-1, cx),
                view,
            }
        });
        let root = match window.root(cx) {
            Ok(root) => root,
            Err(error) => panic!("window root: {error}"),
        };
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        let (view, appearance) = cx.update(|_, cx| {
            let host = root.read(cx);
            (host.view.clone(), host.appearance.clone())
        });
        cx.update(|window, _| window.activate_window());
        let mut harness = Self {
            cx,
            view,
            services,
            id,
            path,
            appearance,
            scratch,
        };
        harness.draw();
        harness
    }
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }
    /// Sets the window's screen language (Korean when the harness opens) and draws.
    pub fn set_language(&mut self, language: hbs_ui::UiLanguage) {
        let appearance = self.appearance.clone();
        self.cx
            .update(|_, cx| appearance.update(cx, |a, cx| a.set_language(language, cx)));
        self.draw();
    }
    /// Sets the UI font size `base` (the content font stays at its default) and draws.
    pub fn set_fonts(&mut self, base: i32) {
        let appearance = self.appearance.clone();
        let font = match hbs_ui::metrics::FontSize::new(base) {
            Ok(font) => font,
            Err(error) => panic!("font size {base}: {error:?}"),
        };
        self.cx.update(|_, cx| {
            appearance.update(cx, |a, cx| {
                a.set_fonts(font, hbs_ui::metrics::FontSize::CONTENT_DEFAULT, cx)
            })
        });
        self.draw();
    }
    pub fn snapshot(&mut self) -> Arc<DocumentSnapshot> {
        match self
            .cx
            .update(|_, cx| self.services.documents.read(cx).snapshot(self.id))
        {
            Some(snapshot) => snapshot,
            None => panic!("document missing"),
        }
    }
    pub fn update<R>(
        &mut self,
        update: impl FnOnce(&mut V, &mut Window, &mut Context<V>) -> R,
    ) -> R {
        let view = self.view.clone();
        self.cx
            .update(|window, cx| view.update(cx, |view, cx| update(view, window, cx)))
    }
    pub fn frame<R>(&mut self, read: impl FnOnce(&V, &App) -> R) -> R {
        self.cx.update(|_, cx| read(self.view.read(cx), cx))
    }
    pub fn finish(self) {
        self.cx.run_until_parked();
        if let Err(error) = fs::remove_dir_all(&self.scratch) {
            panic!("scratch cleanup: {error}");
        }
    }
}
