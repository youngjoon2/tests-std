#[gpui::test]
fn contract_panel_reports_its_current_implementation_boundary(cx: &mut gpui::TestAppContext) {
    let (mut visual, panel, _) = crate::support::open(cx, |_, s, a, w, cx| {
        hbs_view_run::create_run_panel(s, a, 0, w, cx)
    });
    visual.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            let why = panel.stop(window, cx).unwrap_err();
            assert_eq!(
                panel.frame().message.as_deref(),
                Some(why.to_string().as_str())
            );
            assert!(panel.frame().phase.is_none());
        })
    });
}
