use crate::support::Harness;
use gpui::TestAppContext;
use hbs_view_problems::{ProblemsError, ProblemsServices, create_problems};
use std::sync::Arc;

#[gpui::test]
fn skeleton_renders_its_own_refusal_before_accepting_analysis(cx: &mut TestAppContext) {
    let mut h = Harness::open(cx, &["tests/suite.hbt"], |_, s, a, w, c| {
        create_problems(
            ProblemsServices::new(s.documents, s.navigator, s.analysis),
            a,
            0,
            w,
            c,
        )
    });
    let id = h.ids[0];
    h.update(|view, window, cx| {
        let frame = view.frame(cx);
        let reason = ProblemsError::NotInThisStage;
        assert_eq!(
            frame.message.as_ref().map(|s| s.as_ref()),
            Some(reason.to_string().as_str())
        );
        assert!(frame.rows_built.is_none());
        assert!(frame.files.is_none());
        let mut given = (*hbs_workspace::fixtures::analysis_example().done).clone();
        given.key.document = id;
        given.findings = vec![given.findings[0].clone(); 10_000].into();
        let given = Arc::new(given);
        let key = given.key;
        let now = hbs_workspace::Now {
            revision: key.revision,
            registry: key.registry,
            inputs: key.inputs,
            context: key.context,
        };
        assert_eq!(
            view.set_analysis(id, Some(given), Some(now), window, cx),
            Err(reason)
        );
    });
}
