use crate::support::Harness;
use gpui::TestAppContext;
use hbs_view_steps::{MoveDirection, StepsError, StepsServices, create_steps};

#[gpui::test]
fn skeleton_draws_its_error_and_does_not_edit(cx: &mut TestAppContext) {
    let mut harness = Harness::open(
        cx,
        b"test Example\n  wait 1 s\n",
        |id, services, appearance, window, cx| {
            create_steps(
                id,
                StepsServices::new(services.documents, services.navigator, services.analysis),
                appearance,
                0,
                window,
                cx,
            )
        },
    );
    let before = harness.snapshot();
    let line = before.text.lines()[1].id;
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).message.unwrap().to_string()),
        StepsError::NotInThisStage.to_string()
    );
    assert_eq!(
        harness.update(|view, window, cx| view.set_analysis(None, None, window, cx)),
        Err(StepsError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|view, window, cx| view.select_line(line, window, cx)),
        Err(StepsError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|view, window, cx| view.move_card(line, MoveDirection::Up, window, cx)),
        Err(StepsError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|view, window, cx| view.set_folded(line, true, window, cx)),
        Err(StepsError::NotInThisStage)
    );
    assert_eq!(harness.snapshot(), before);
    harness.finish();
}
