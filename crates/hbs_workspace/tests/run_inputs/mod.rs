use crate::support::{EventLog, Scratch, Services};
use gpui::TestAppContext;
use hbs_workspace::{AnalysisError, DocumentEvent, RunInputsReason, RunInputsState, fixtures};
#[gpui::test]
fn stage_marker_never_supplies_inputs_or_claims_a_held_build(cx: &mut TestAppContext) {
    let scratch = Scratch::new("run-input-stage");
    let path = scratch.write(&["example.hbt"], b"test Example\n  wait 1 s\n");
    let services = Services::new(scratch.root(), cx);
    let opened = EventLog::new(&services.documents, cx);
    services
        .documents
        .update(cx, |d, cx| d.open(&path, cx))
        .unwrap();
    cx.run_until_parked();
    let id = opened
        .take()
        .into_iter()
        .find_map(|e| match e {
            DocumentEvent::Opened { id, .. } => Some(id),
            _ => None,
        })
        .unwrap();
    cx.update(|cx| {
        assert_eq!(
            services.analysis.read(cx).run_inputs(id),
            RunInputsState::Unavailable(RunInputsReason::Stage(AnalysisError::NotInThisStage))
        )
    });
    services.registries.update(cx, |r, cx| {
        assert_eq!(
            fixtures::hold_registry(r),
            Err(AnalysisError::NotInThisStage)
        );
        assert_eq!(
            fixtures::release_registry(r, cx),
            Err(AnalysisError::NotInThisStage)
        );
    });
    scratch.finish();
}
