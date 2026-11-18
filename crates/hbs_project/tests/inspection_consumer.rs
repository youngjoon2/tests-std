//! The UI consumer fixture compiles using only the model's public boundary.
use hbs_project::{inspection::*, knowledge::LoadedKnowledge};
use std::{path::PathBuf, sync::Arc};

#[path = "../fixtures/inspection.rs"]
pub mod fixture;

#[test]
fn consumer_fixture_uses_only_model_types_and_preserves_the_response() {
    let _: Arc<dyn InspectionBackend> = Arc::new(fixture::Injected::default());
    let mut replies = fixture::Replies::default();
    let path = PathBuf::from("C:/fake-workspace/case.csv");
    let pending = replies.request(path.clone());
    replies.respond(fixture::MIXED);
    let response = futures::executor::block_on(pending);
    assert_eq!(response.request.path, path);
    assert_eq!(response.request.tool.as_str(), r#"{"fake_tool":"inspect"}"#);
    assert_eq!(response.response.unwrap().raw().as_bytes(), fixture::MIXED);
    let InspectOutcome::Inspection(result) = response.outcome else {
        panic!("expected a decoded inspection");
    };
    assert_eq!(result.truncation, InspectTruncation::Truncated);
    assert_eq!(result.errors.len(), 5);
    assert!(matches!(&result.errors[0], InspectDiagnostic::Text(text) if text == "fake text"));
    assert_eq!(result.errors[0], result.errors[4]);
    assert_eq!(replies.paths.len(), 1);
}
