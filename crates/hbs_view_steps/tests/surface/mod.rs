use crate::support::Harness;
use gpui::TestAppContext;
use hbs_view_steps::{StepsServices, create_steps};

#[gpui::test]
fn creation_preserves_the_document_and_each_service_handle(cx: &mut TestAppContext) {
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
    assert_eq!(harness.frame(|view, _| view.document()), harness.id);
    let supplied = harness.services.clone();
    harness.frame(|view, cx| {
        let services = view.services().clone();
        assert_eq!(services.documents(), supplied.documents);
        assert_eq!(services.navigator(), supplied.navigator);
        assert_eq!(services.analysis(), supplied.analysis);
        let first = view.frame(cx);
        let second = view.frame(cx);
        assert!(std::sync::Arc::ptr_eq(&first.cards, &second.cards));
    });
    harness.finish();
}
