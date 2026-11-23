use crate::support::Harness;
use gpui::TestAppContext;
use hbs_view_diagram::{DiagramError, DiagramServices, create_diagram};

#[gpui::test]
fn skeleton_renders_its_own_refusal_before_accepting_analysis(cx: &mut TestAppContext) {
    let mut h = Harness::open(cx, &["tests/suite.hbt"], |id, s, a, w, c| {
        create_diagram(
            id,
            DiagramServices::new(s.documents, s.navigator, s.analysis),
            a,
            0,
            w,
            c,
        )
    });
    let id = h.ids[0];
    h.update(|view, window, cx| {
        let frame = view.frame(cx);
        let reason = DiagramError::NotInThisStage;
        assert_eq!(
            frame.message.as_ref().map(|s| s.as_ref()),
            Some(reason.to_string().as_str())
        );
        assert!(frame.rows_built.is_none());
        assert!(frame.chain.is_none() && frame.timeline.is_none());
        let example = hbs_workspace::fixtures::projection::projection_suite();
        let snapshot = view
            .services()
            .documents()
            .read(cx)
            .snapshot(id)
            .unwrap_or_else(|| panic!("missing suite"));
        let given = hbs_workspace::fixtures::projection::projected_analysis(&snapshot, example);
        let key = given.key;
        let now = hbs_workspace::Now {
            revision: key.revision,
            registry: key.registry,
            inputs: key.inputs,
            context: key.context,
        };
        assert_eq!(
            view.set_analysis(Some(given), Some(now), window, cx),
            Err(reason)
        );
    });
}
