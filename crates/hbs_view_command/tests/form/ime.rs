use super::*;
use gpui::{EntityInputHandler, Focusable, TestAppContext};

/// F6: catches writing IME preedit, losing the composition, or requiring a second widget.
#[gpui::test]
fn hangul_composition_stays_in_the_kit_then_confirmation_applies(cx: &mut TestAppContext) {
    let original = "test 한글\n  main.set voltage=\"old\" limit=2A\n";
    let mut harness = open(cx, original.as_bytes());
    let before = harness.snapshot();
    let mut value = form_at(
        given::form_suite_set(),
        &before.text,
        before.text.lines()[1].id,
        &[("voltage", "\"old\""), ("limit", "2A")],
    );
    if let PlanAnswer::Resolved(form) = &mut value {
        form.fields[0].value_type = hbs_schema::ValueType::Text;
    }
    publish(&mut harness, value);
    let input = harness.frame(|view, _| view.input(0)).unwrap();
    harness.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(Some(0..5), "\"한\"", Some(2..2), window, cx)
        })
    });
    assert!(
        harness
            .update(|view, window, cx| view.apply_field(0, window, cx))
            .is_err()
    );
    assert_eq!(harness.snapshot(), before);
    assert_eq!(
        harness
            .cx
            .update(|_, cx| input.read(cx).composition().map(str::to_owned)),
        Some("\"한\"".to_owned())
    );
    harness.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "\"한글\"", window, cx)
        })
    });
    harness.draw();
    assert_eq!(harness.snapshot(), before);
    assert_eq!(
        harness
            .frame(|view, cx| view.frame(cx).fields[0].preview.clone())
            .as_deref(),
        Some("\"한글\"")
    );
    harness
        .cx
        .update(|window, cx| input.focus_handle(cx).focus(window, cx));
    harness.cx.simulate_keystrokes("enter");
    harness.draw();
    assert_eq!(
        harness.snapshot().text.as_str(),
        "test 한글\n  main.set voltage=\"한글\" limit=2A\n"
    );
    let documents = harness.services.documents.clone();
    let id = harness.id;
    assert!(
        documents
            .update(&mut harness.cx, |documents, cx| documents.undo(id, cx))
            .is_ok()
    );
    assert_eq!(harness.snapshot().text.as_bytes(), original.as_bytes());
    harness.finish();
}
