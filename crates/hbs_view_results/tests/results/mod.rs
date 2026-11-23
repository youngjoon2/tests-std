#[gpui::test]
fn contract_results_render_the_same_unavailability_as_navigation(cx: &mut gpui::TestAppContext) {
    let (mut visual, view, _) = crate::support::open(cx);
    visual.update(|window, cx| {
        view.update(cx, |view, cx| {
            let why = view.go_to(0, window, cx).unwrap_err();
            assert_eq!(
                view.frame().message.as_deref(),
                Some(why.to_string().as_str())
            );
            assert!(view.frame().shown.is_none());
        })
    });
}
