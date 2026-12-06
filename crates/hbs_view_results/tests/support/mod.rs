use gpui::{
    AppContext, Context, Entity, Render, TestAppContext, VisualTestContext, Window, px, size,
};
use hbs_ui::UiAppearance;
use hbs_view_results::{ResultsServices, ResultsView, create_results};
use hbs_workspace::{Documents, Navigator};

pub fn open(cx: &mut TestAppContext) -> (VisualTestContext, Entity<ResultsView>, ResultsServices) {
    open_in(cx, hbs_ui::UiLanguage::Korean)
}
/// As [`open`], with the window in `language`.
pub fn open_in(
    cx: &mut TestAppContext,
    language: hbs_ui::UiLanguage,
) -> (VisualTestContext, Entity<ResultsView>, ResultsServices) {
    let (visual, view, services, _) = open_looking(cx, language);
    (visual, view, services)
}
/// As [`open_in`], with the window's look, whose language a test changes.
pub fn open_looking(
    cx: &mut TestAppContext,
    language: hbs_ui::UiLanguage,
) -> (
    VisualTestContext,
    Entity<ResultsView>,
    ResultsServices,
    Entity<UiAppearance>,
) {
    let services = ResultsServices::new(
        cx.new(hbs_runs::Runs::new),
        cx.new(Documents::new),
        cx.new(Navigator::new),
    );
    // The view's buttons wrap over the record (FX-RES added the results flow's and the walk's):
    // the window is tall enough for the rows the tests read under them.
    let window = cx.open_window(size(px(1000.), px(720.)), |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        appearance.update(cx, |a, cx| {
            let font = hbs_ui::metrics::FontSize::new(14).unwrap_or_else(|e| panic!("{e:?}"));
            a.set_fonts(font, font, cx);
            a.set_language(language, cx);
        });
        Host(
            create_results(services.clone(), appearance.clone(), 0, window, cx),
            appearance,
        )
    });
    let root = window.root(cx).unwrap_or_else(|e| panic!("{e}"));
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let (view, look) = visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        let host = root.read(cx);
        (host.0.clone(), host.1.clone())
    });
    (visual, view, services, look)
}
struct Host(Entity<ResultsView>, Entity<UiAppearance>);
impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        self.0.clone()
    }
}
