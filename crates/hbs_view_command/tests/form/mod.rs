use crate::support::Harness;
use gpui::TestAppContext;
use hbs_view_command::{CommandError, CommandServices, create_command};
use hbs_workspace::Now;
use hbs_workspace::fixtures::projection::{
    form_reply, form_request, form_vendor_action, projected_analysis, projection_suite,
};

#[gpui::test]
fn skeleton_draws_its_error_and_does_not_edit(cx: &mut TestAppContext) {
    let mut harness = Harness::open(
        cx,
        b"test Example\n  wait 1 s\n",
        |_, services, appearance, window, cx| {
            create_command(
                CommandServices::new(services.documents, services.navigator, services.analysis),
                appearance,
                1,
                window,
                cx,
            )
        },
    );
    let before = harness.snapshot();
    let line = before.text.lines()[1].id;
    let analysis = projected_analysis(&before, projection_suite());
    let key = analysis.key;
    let request = form_request(1);
    let answer = form_reply(request, key, line, form_vendor_action());
    let now = Now {
        revision: key.revision,
        registry: key.registry,
        inputs: key.inputs,
        context: key.context,
    };
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).message.unwrap().to_string()),
        CommandError::NotInThisStage.to_string()
    );
    assert_eq!(
        harness.update(|view, _, cx| view.expect_form(request, key, line, cx)),
        Err(CommandError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|view, window, cx| view.set_form(answer, now, window, cx)),
        Err(CommandError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|view, window, cx| view.set_analysis(Some(analysis), Some(now), window, cx)),
        Err(CommandError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|view, window, cx| view.set_field(0, "12 V", window, cx)),
        Err(CommandError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|view, window, cx| view.apply_field(0, window, cx)),
        Err(CommandError::NotInThisStage)
    );
    assert!(harness.frame(|view, _| view.input(0)).is_none());
    assert_eq!(harness.snapshot(), before);
    harness.finish();
}
