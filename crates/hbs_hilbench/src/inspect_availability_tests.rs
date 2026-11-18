//! Additive preflight tests; existing inspection/session tests remain unchanged.
#![allow(clippy::unwrap_used)]
use crate::{
    inspect_tests::{Fixture, bounded, count, drive, plan},
    *,
};
use serde_json::json;

fn same_rejection(session: &mut Session, path: std::path::PathBuf) {
    let before = session.inspect_availability(&path).unwrap_err();
    let actual = match session.inspect(path) {
        Err(error) => error,
        Ok(_) => panic!("rejected preflight unexpectedly sent a request"),
    };
    assert_eq!(
        format!("{:?}", before.reason),
        format!("{:?}", actual.reason)
    );
    assert_eq!(before.workspace, actual.workspace);
    assert_eq!(before.requested_path, actual.requested_path);
    assert_eq!(
        format!("{:?}", before.tool_list),
        format!("{:?}", actual.tool_list)
    );
    assert_eq!(before.contracts, actual.contracts);
}

#[test]
fn preflight_is_inert_before_and_after_prepare_and_shares_all_rejections() {
    if bounded::supervise("inspect-availability") {
        return;
    }
    let mut fixture = Fixture::start(plan());
    let path = fixture.path();
    let pid = fixture.session.pid();
    same_rejection(&mut fixture.session, path.clone());
    assert!(fixture.session.ready().is_none());
    fixture.prepare().unwrap();
    let ready = format!("{:?}", fixture.session.ready());
    for _ in 0..3 {
        fixture.session.inspect_availability(&path).unwrap();
    }
    for invalid in [
        std::path::PathBuf::new(),
        "relative.csv".into(),
        fixture.directory.clone(),
        fixture.directory.join("../outside.csv"),
        fixture.directory.join("NUL.csv"),
        fixture.directory.join("trailing ."),
    ] {
        same_rejection(&mut fixture.session, invalid);
    }
    assert_eq!(fixture.session.pid(), pid);
    assert_eq!(fixture.session.end_reason(), None);
    assert_eq!(format!("{:?}", fixture.session.ready()), ready);
    // Only this explicit inspection sends a call; preflight did not consume an id.
    let pending = fixture.session.inspect(path).unwrap();
    let response = bounded::block_on(drive(&mut fixture.events, pending)).0;
    assert!(matches!(response.outcome, InspectOutcome::Inspection(_)));
    let received = fixture.finish();
    assert_eq!(count(&received, "initialize"), 1);
    assert_eq!(count(&received, "tools/list"), 1);
    assert_eq!(count(&received, "tools/call"), 1);
}

#[test]
fn missing_tool_preflight_preserves_list_and_never_sends_or_closes() {
    if bounded::supervise("inspect-availability") {
        return;
    }
    let mut input = plan();
    input["list"] = json!(r#"{"tools":[],"opaque":"fake list"}"#);
    let mut fixture = Fixture::start(input);
    fixture.prepare().unwrap();
    let path = fixture.path();
    let reason = fixture.session.inspect_availability(&path).unwrap_err();
    assert!(matches!(*reason.reason, UnavailableReason::ToolAbsent));
    assert!(reason.tool_list.is_some());
    same_rejection(&mut fixture.session, path);
    assert!(fixture.session.ready().is_some());
    assert_eq!(fixture.session.end_reason(), None);
    assert_eq!(count(&fixture.finish(), "tools/call"), 0);
}
