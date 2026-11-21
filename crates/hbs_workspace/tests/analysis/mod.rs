//! The analysis of open documents (contract 27 row b, part 2 of the service: the text layer,
//! the key, the scheduling, fixes and completion; `hbs_workspace.md` 27.31 to 27.34 and the
//! case list of 27.36). Package S2-G8 writes the behaviour tests here. Until then the one test
//! sees the stage stub, which only the package that removes it may see (S2-CG decisions 9).

use gpui::TestAppContext;
use hbs_workspace::fixtures::ANALYSIS_TEXT;
use hbs_workspace::{AnalysisError, AnalysisEvent, DocumentEvent};

use crate::support::{EventLog, Recorder, Scratch, Services, product_place};

#[gpui::test]
fn the_analysis_is_not_in_this_stage(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-stub");
    let packs = product_place(&scratch);
    let path = scratch.write(&["tests", "전원 시험.hbt"], ANALYSIS_TEXT.as_bytes());
    let services = Services::new(&packs, cx);
    let documents = EventLog::new(&services.documents, cx);
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let opened = services
        .documents
        .update(cx, |documents, cx| documents.open(&path, cx));
    assert!(opened.is_ok());
    cx.run_until_parked();
    let Some(DocumentEvent::Opened { id, .. }) = documents.take().into_iter().next() else {
        panic!("the document opens");
    };
    let revision = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id))
        .map(|snapshot| snapshot.revision);
    let Some(revision) = revision else {
        panic!("the open document has a snapshot");
    };
    services.analysis.read_with(cx, |analysis, _| {
        assert_eq!(analysis.snapshot(id), None);
        assert_eq!(analysis.now(id), None);
        assert!(analysis.unsaved_inputs(id).is_empty());
    });
    let asked = services
        .analysis
        .update(cx, |analysis, cx| analysis.complete(id, revision, 0, cx));
    assert_eq!(asked, Err(AnalysisError::NotInThisStage));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::new());
    scratch.finish();
}
