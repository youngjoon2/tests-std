use crate::support::{EventLog, Recorder, Scratch, Services};
use gpui::TestAppContext;
use hbs_workspace::{AnalysisError, AnalysisEvent, DocumentEvent};

#[gpui::test]
fn part4_stub_publishes_no_projection_and_refuses_forms_without_an_event(cx: &mut TestAppContext) {
    let scratch = Scratch::new("projection-stub");
    let path = scratch.write(&["example.hbt"], b"test Example\n  wait 1 s\n");
    let services = Services::new(scratch.root(), cx);
    let opened = EventLog::new(&services.documents, cx);
    services
        .documents
        .update(cx, |documents, cx| documents.open(&path, cx))
        .unwrap();
    cx.run_until_parked();
    let id = opened
        .take()
        .into_iter()
        .find_map(|event| match event {
            DocumentEvent::Opened { id, .. } => Some(id),
            _ => None,
        })
        .unwrap();
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id))
        .unwrap();
    let analysis = services
        .analysis
        .read_with(cx, |analysis, _| analysis.snapshot(id))
        .unwrap();
    assert!(analysis.projection.is_none());
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let result = services.analysis.update(cx, |analysis, cx| {
        analysis.form(id, snapshot.revision, snapshot.text.lines()[1].id, cx)
    });
    assert_eq!(result, Err(AnalysisError::NotInThisStage));
    cx.run_until_parked();
    assert!(events.take().is_empty());
    scratch.finish();
}
