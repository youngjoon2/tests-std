use super::Harness;
use gpui::{AppContext, EntityInputHandler, TestAppContext};
use hbs_ui::{InputTextStyle, TextInput};

#[gpui::test]
fn harness_uses_real_document_bytes_and_the_kit_composition_path(cx: &mut TestAppContext) {
    let bytes = "\u{feff}test 한글\r\n  wait 1 s\r\n".as_bytes();
    let mut harness = Harness::open(cx, bytes, |_, _, appearance, window, cx| {
        cx.new(|cx| TextInput::new(appearance, InputTextStyle::Content, 0, window, cx))
    });
    let before = harness.snapshot();
    assert_eq!(before.text.as_bytes(), bytes);
    assert_eq!(std::fs::read(&harness.path).unwrap(), bytes);
    harness.update(|input, window, cx| {
        input.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx)
    });
    assert_eq!(harness.frame(|input, _| input.value().to_owned()), "");
    assert_eq!(
        harness.frame(|input, _| input.composition().map(str::to_owned)),
        Some("한".to_owned())
    );
    harness.update(|input, window, cx| input.replace_text_in_range(None, "한글", window, cx));
    harness.draw();
    assert_eq!(harness.frame(|input, _| input.value().to_owned()), "한글");
    assert_eq!(harness.snapshot(), before);
    harness.finish();
}
