use gpui::TestAppContext;
use hbs_view_run::{create_run_panel, create_run_settings};
#[gpui::test]
fn panel_and_settings_share_the_supplied_models_and_no_run_shows_no_stage_word(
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
        // No run happened and no target is chosen: no stage word (FR-ALL-11).
        assert_eq!(view.frame().stage, "대상을 고르지 않음");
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
        assert_eq!(v.frame().bench, "쓸 수 없음(연결된 벤치 없음)");
    });
}
