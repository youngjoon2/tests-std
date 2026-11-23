use crate::support::Harness;
use gpui::TestAppContext;
use hbs_view_diagram::{DiagramServices, create_diagram};

#[gpui::test]
fn open_views_keep_the_supplied_handles_and_windowless_document_context(cx: &mut TestAppContext) {
    let mut h = Harness::open(
        cx,
        &["tests/suite.hbt", "tests/boot.hbt"],
        |id, services, appearance, window, cx| {
            create_diagram(
                id,
                DiagramServices::new(services.documents, services.navigator, services.analysis),
                appearance,
                0,
                window,
                cx,
            )
        },
    );
    let ids = h.ids.clone();
    assert_ne!(ids[0], ids[1]);
    let supplied = h.services.clone();
    h.update(|view, _, cx| {
        assert_eq!(view.services().documents(), supplied.documents);
        assert_eq!(view.services().analysis(), supplied.analysis);
        assert_eq!(view.services().navigator(), supplied.navigator);
        assert!(
            ids.iter()
                .all(|id| supplied.documents.read(cx).snapshot(*id).is_some())
        );
        assert_eq!(view.document(), ids[0]);
        let before = supplied.context.read(cx).snapshot().generation;
        supplied.context.update(cx, |model, cx| {
            model.set(None, None, Some(hbs_workspace::Target::Simulation), cx)
        });
        assert_eq!(supplied.context.read(cx).snapshot().generation, before + 1);
    });
}

mod canvas;
mod tables;
