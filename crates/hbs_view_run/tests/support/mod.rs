use gpui::{
    App, AppContext, Context, Entity, Render, TestAppContext, VisualTestContext, Window, px, size,
};
use hbs_ui::UiAppearance;
use hbs_view_run::RunServices;
use hbs_workspace::{
    Analysis, DocumentId, Documents, Navigator, PackPlaceInputs, Project, Registries, ScanLimits,
    WorkspaceContext,
};
use std::{fs, sync::Arc};

pub fn open<V: Render>(
    cx: &mut TestAppContext,
    build: impl FnOnce(
        DocumentId,
        RunServices,
        Entity<UiAppearance>,
        &mut Window,
        &mut App,
    ) -> Entity<V>,
) -> (VisualTestContext, Entity<V>, RunServices) {
    let folder = hbs_testkit::scratch_dir("run-view");
    let path = folder.join("selected.hbt");
    fs::write(&path, b"test First\n  wait 2 ms\n").unwrap_or_else(|e| panic!("{e}"));
    let docs = cx.new(Documents::new);
    let nav = cx.new(Navigator::new);
    let project = cx.new(|cx| Project::new(docs.clone(), ScanLimits::PRODUCT, cx));
    let places = PackPlaceInputs::new(Arc::from(folder.join("absent-product-packs").as_path()));
    let regs = cx.new(|cx| Registries::new(places, project.clone(), docs.clone(), cx));
    let context = cx.new(WorkspaceContext::new);
    let analysis =
        cx.new(|cx| Analysis::new(docs.clone(), project.clone(), regs, context.clone(), cx));
    let station = cx.new(|cx| hbs_station::Station::new(None, cx));
    let runs = cx.new(hbs_runs::Runs::new);
    project
        .update(cx, |p, cx| p.open_folder(&folder, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    docs.update(cx, |d, cx| d.open(&path, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    cx.run_until_parked();
    let id = docs.read_with(cx, |d, _| d.ids()[0]);
    let services = RunServices::new(station, runs, docs, analysis, nav, context, project);
    let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        Host(build(id, services.clone(), appearance, window, cx))
    });
    let root = window.root(cx).unwrap_or_else(|e| panic!("{e}"));
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let view = visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        root.read(cx).0.clone()
    });
    (visual, view, services)
}
struct Host<V: 'static>(Entity<V>);
impl<V: Render> Render for Host<V> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        self.0.clone()
    }
}
