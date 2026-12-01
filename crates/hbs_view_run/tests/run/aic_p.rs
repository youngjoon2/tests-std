//! Package AIC-P (contract 59, 3.3, 3.5; `plan.md` 「가용성 판단의 자리」): the run panel's
//! [시작] and [정지] judgments are functions the AI operations call, and the panel shows who
//! started a run in the words its host gives.
use gpui::TestAppContext;
use hbs_view_run::{ActionState, OperationStart, RunPanel, create_run_panel};
use std::sync::Arc;

/// The button and the function give the same reason, in the window's language and in both:
/// with no engine to launch, [시작]'s is the engine's, and the operation's start is refused with
/// it before anything is sent; with no run, [정지]'s is `정지할 실행 없음`. No row says who
/// started a run while there is none. Catches a second judgment that differs from the
/// button's, a start that goes past the judgment, and a row made without a run.
#[gpui::test]
fn the_start_and_stop_judgments_are_the_buttons(cx: &mut TestAppContext) {
    let (mut visual, panel, _) = crate::support::open(cx, |_, services, look, window, cx| {
        create_run_panel(services, look, 0, window, cx)
    });
    let shown = |panel: &gpui::Entity<RunPanel>, visual: &mut gpui::VisualTestContext| {
        visual.update(|_, cx| {
            let p = panel.read(cx);
            (p.frame(), p.start_reason(cx), p.stop_reason(cx))
        })
    };
    let (frame, start, stop) = shown(&panel, &mut visual);
    let start = start.unwrap_or_else(|| panic!("no engine is installed: the start is off"));
    assert_eq!(
        frame.start,
        Some(ActionState::Unavailable(Arc::from(start.korean.as_str())))
    );
    assert_ne!(start.english, start.korean);
    let stop = stop.unwrap_or_else(|| panic!("no run: the stop is off"));
    assert_eq!(stop.korean, "정지할 실행 없음");
    assert_eq!(stop.english, "no run to stop");
    assert_eq!(
        frame.stop,
        Some(ActionState::Unavailable(Arc::from("정지할 실행 없음")))
    );
    let fixture = hbs_testkit::scratch_dir("run-selected");
    let selected = fixture.join("selected.hbt");
    std::fs::write(&selected, b"EXAMPLE").unwrap();
    let started = visual.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.start_for_operation(
                OperationStart {
                    file: Arc::from(selected.as_path()),
                    selected: Arc::new(hbs_workspace::HeldPath::open(&selected, false).unwrap()),
                    scope: hbs_runs::RunScope::File,
                    debug: false,
                    who: hbs_runs::RunChoices::default(),
                    bench: false,
                    project: Some(Arc::from(fixture.as_path())),
                },
                cx,
            )
        })
    });
    std::fs::remove_dir_all(fixture).unwrap();
    let hbs_view_run::RunPanelError::Unavailable(refused) = started.unwrap_err();
    assert_eq!(refused, start);
    let words: hbs_view_run::StartedByWords =
        std::rc::Rc::new(|_, _| Some(("EXAMPLE".into(), hbs_ui::icons::Icon::Info)));
    visual.update(|_, cx| panel.update(cx, |p, cx| p.set_started_by_words(words, cx)));
    visual.run_until_parked();
    assert_eq!(
        visual.update(|_, cx| panel.read(cx).started_by_line()),
        None
    );
}
