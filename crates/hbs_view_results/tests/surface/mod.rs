#[gpui::test]
fn results_keep_their_runs_documents_and_navigation(cx: &mut gpui::TestAppContext) {
    let (mut visual, view, s) = crate::support::open(cx);
    visual.update(|_, cx| {
        let svc = view.read(cx).services();
        assert_eq!(svc.runs(), s.runs());
        assert_eq!(svc.documents(), s.documents());
        assert_eq!(svc.navigator(), s.navigator());
    });
}
