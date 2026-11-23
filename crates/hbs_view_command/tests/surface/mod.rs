use crate::support::Harness;
use gpui::TestAppContext;
use hbs_view_command::{CommandServices, create_command};

#[gpui::test]
fn creation_preserves_each_service_and_frame_storage_is_shared(cx: &mut TestAppContext) {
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
    let supplied = harness.services.clone();
    harness.frame(|view, cx| {
        let services = view.services().clone();
        assert_eq!(services.documents(), supplied.documents);
        assert_eq!(services.navigator(), supplied.navigator);
        assert_eq!(services.analysis(), supplied.analysis);
        let first = view.frame(cx);
        let second = view.frame(cx);
        assert!(std::sync::Arc::ptr_eq(&first.fields, &second.fields));
    });
    harness.finish();
}
