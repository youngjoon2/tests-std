//! Windowless contract-57 harness. Opens the real example project's documents read-only.
use gpui::{
    App, AppContext, Context, Entity, Render, TestAppContext, VisualTestContext, Window, px, size,
};
use hbs_ui::UiAppearance;
use hbs_workspace::{
    Analysis, DocumentId, Documents, Navigator, PackPlaceInputs, Project, Registries, ScanLimits,
    WorkspaceContext,
};
use std::{path::Path, sync::Arc};

#[derive(Clone)]
pub struct Services {
    pub documents: Entity<Documents>,
    pub navigator: Entity<Navigator>,
    pub analysis: Entity<Analysis>,
    pub context: Entity<WorkspaceContext>,
}
pub struct Harness<V: 'static> {
    pub cx: VisualTestContext,
    pub view: Entity<V>,
    pub services: Services,
    pub ids: Vec<DocumentId>,
}
impl<V: Render> Harness<V> {
    pub fn open(
        cx: &mut TestAppContext,
        paths: &[&str],
        build: impl FnOnce(
            DocumentId,
            Services,
            Entity<UiAppearance>,
            &mut Window,
            &mut App,
        ) -> Entity<V>,
    ) -> Self {
        // Read the same example tree as contract 23's example-project fixture.
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = manifest
            .join("../../fixtures/s2/example")
            .canonicalize()
            .unwrap_or_else(|e| panic!("example project: {e}"));
        let packs = manifest
            .join("../../packs")
            .canonicalize()
            .unwrap_or_else(|e| panic!("product place: {e}"));
        let documents = cx.new(Documents::new);
        let navigator = cx.new(Navigator::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let context = cx.new(WorkspaceContext::new);
        let places = PackPlaceInputs::new(Arc::from(packs.as_path()));
        let registries =
            cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
        let analysis = cx.new(|cx| {
            Analysis::new(
                documents.clone(),
                project.clone(),
                registries,
                context.clone(),
                cx,
            )
        });
        assert_eq!(
            project.update(cx, |project, cx| project.open_folder(&root, cx)),
            Ok(())
        );
        cx.run_until_parked();
        let mut ids = Vec::new();
        for relative in paths {
            let path = root.join(relative);
            documents
                .update(cx, |docs, cx| docs.open(&path, cx))
                .unwrap_or_else(|e| panic!("open {relative}: {e:?}"));
            cx.run_until_parked();
            let id = cx
                .update(|cx| {
                    let docs = documents.read(cx);
                    docs.ids()
                        .into_iter()
                        .find(|id| docs.snapshot(*id).is_some_and(|s| s.path.as_ref() == path))
                })
                .unwrap_or_else(|| panic!("open gave no document: {relative}"));
            ids.push(id);
        }
        let services = Services {
            documents,
            navigator,
            analysis,
            context,
        };
        let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
            Host {
                view: build(ids[0], services.clone(), appearance, window, cx),
            }
        });
        let host = window.root(cx).unwrap_or_else(|e| panic!("test root: {e}"));
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        let view = cx.update(|_, cx| host.read(cx).view.clone());
        let mut harness = Self {
            cx,
            view,
            services,
            ids,
        };
        harness.draw();
        harness
    }
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }
    pub fn update<R>(
        &mut self,
        callback: impl FnOnce(&mut V, &mut Window, &mut Context<V>) -> R,
    ) -> R {
        let view = self.view.clone();
        self.cx
            .update(|window, cx| view.update(cx, |view, cx| callback(view, window, cx)))
    }
}
struct Host<V: 'static> {
    view: Entity<V>,
}
impl<V: Render> Render for Host<V> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        self.view.clone()
    }
}
