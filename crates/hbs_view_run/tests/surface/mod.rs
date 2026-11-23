use gpui::TestAppContext;
use hbs_view_run::{
    BENCH_UNAVAILABLE, OUTCOME_UNKNOWN, STAGE, create_run_panel, create_run_settings,
};
#[gpui::test]
fn panel_and_settings_show_the_simulation_stage_and_share_the_supplied_models(
    cx: &mut TestAppContext,
) {
    let (mut visual, panel, services) =
        crate::support::open(cx, |_, services, appearance, w, cx| {
            create_run_panel(services, appearance, 0, w, cx)
        });
    visual.update(|_, cx| {
        let view = panel.read(cx);
        assert_eq!(view.services().station(), services.station());
        assert_eq!(view.services().runs(), services.runs());
        assert_eq!(view.frame().stage, "시뮬레이션 실행");
    });
    let (mut visual, settings, services) =
        crate::support::open(cx, |id, services, appearance, w, cx| {
            create_run_settings(Some(id), services, appearance, 0, w, cx)
        });
    visual.update(|_, cx| {
        let v = settings.read(cx);
        assert_eq!(v.services().context(), services.context());
        assert!(v.document().is_some());
        assert_eq!(v.frame().target, "시뮬레이션 실행");
        assert_eq!(
            v.frame().bench,
            "쓸 수 없음(이 실행 화면은 시뮬레이션만 지원함)"
        );
    });
}
#[test]
fn the_stage_and_unknown_outcome_words_follow_the_ux_contract() {
    let ux = include_str!("../../../../docs/spec/ux.md");
    assert_eq!(STAGE, "시뮬레이션 실행");
    assert_eq!(OUTCOME_UNKNOWN, "결과 불명");
    assert_eq!(
        hbs_view_run::OUTCOME_UNKNOWN_ICON,
        hbs_ui::icons::Icon::Warning
    );
    assert!(
        ux.lines()
            .any(|line| line.contains("결과 불명") && line.contains("Warning"))
    );
    assert!(ux.contains(OUTCOME_UNKNOWN) && ux.contains(STAGE));
    assert!(BENCH_UNAVAILABLE.starts_with("쓸 수 없음("));
}
