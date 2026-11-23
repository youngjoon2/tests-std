use hbs_ui::icons::Icon;
use hbs_view_results::{RESULT_NOTICES, STAGE};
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
#[test]
fn incomplete_and_inconsistent_data_have_the_named_words_and_icons() {
    let ux = include_str!("../../../../docs/spec/ux.md");
    assert_eq!(STAGE, "시뮬레이션 실행");
    assert_eq!(
        RESULT_NOTICES,
        [
            ("기록 미완", Icon::Warning),
            ("첨부가 기록과 맞지 않음", Icon::Warning)
        ]
    );
    for (word, _) in RESULT_NOTICES {
        assert!(ux.contains(word));
    }
}
