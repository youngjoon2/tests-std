//! Package UXR-W3H (contract change UXR-C4, `hbs_wire.md` "UXR-C4"): `pack.manage`'s operation
//! `template`, from the hand transcript `fixtures/s16/control/pack-flow.transcript`.
use super::*;
const HAND: &str = include_str!("../../../../fixtures/s16/control/pack-flow.transcript");
/// The body of a transcript line: its `params`, `result` or `error` member.
fn body(line: &str) -> &str {
    let (_, body) = line
        .split_once("\"params\":")
        .or_else(|| line.split_once("\"result\":"))
        .or_else(|| line.split_once("\"error\":"))
        .unwrap_or_else(|| panic!("no body: {line}"));
    body.strip_suffix('}')
        .unwrap_or_else(|| panic!("no end: {line}"))
}
/// Each line reads to its values and writes back to its bytes: the `template` request with its
/// template folder and the required project and no other member, the report of the placed
/// folder (`project`, `not_enabled`), and the refusal of the same place again with the host's
/// reason in both languages. Catches the spelling missing or misspelt (the request would not
/// read or would read as unknown), an optional member written where the request has none, and
/// the report's place or state changed.
#[test]
fn a_template_placed_in_the_project_crosses_with_its_bytes() {
    let mut lines = HAND.lines();
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("hbs-transcript 1 control")
    );
    let ask = body(lines.next().unwrap());
    let request = PackAction::decode(&raw(ask)).unwrap().value;
    assert_eq!(request.operation, Known::Known(PackOperation::Template));
    assert_eq!(request.folder, "C:/example/install/templates/scpi_supply");
    assert_eq!(request.project.as_deref(), Some("C:/example/project"));
    assert_eq!(
        (
            &request.interpreter,
            &request.expected,
            &request.confirmation,
            &request.revoke,
            &request.expected_digest
        ),
        (&None, &None, &None, &None, &None)
    );
    check(request.clone(), ask);
    let placed = body(lines.next().unwrap());
    let report = PackReport::decode(&raw(placed)).unwrap().value;
    assert_eq!(report.place, Known::Known(ReportPlace::Project));
    assert_eq!(report.state, Known::Known(ReportState::NotEnabled));
    assert_eq!(
        report.folder,
        "C:/example/project/.hbstudio/packs/example.scpi_supply"
    );
    assert!(report.grant.is_none());
    check(report, placed);
    let again = body(lines.next().unwrap());
    assert_eq!(again, ask);
    let refused = body(lines.next().unwrap());
    let error = ErrorObject::decode(&raw(refused)).unwrap().value;
    assert_eq!(error.data.kind, Known::Known(ErrorKind::InvalidRequest));
    assert_eq!(error.data.detail.as_deref(), Some("bench_request_refused"));
    let reason = error.data.reason.as_deref().unwrap();
    assert!(
        reason
            .english
            .ends_with("already in the project pack location")
    );
    assert!(reason.korean.ends_with("프로젝트 팩 자리에 이미 있음"));
    check(error, refused);
    assert!(lines.next().is_none());
    // The spelling is the operation's own: another spelling is a value of a later version.
    let later = PackAction::decode(&raw(&ask.replace("\"template\"", "\"templates\"")))
        .unwrap()
        .value;
    assert_eq!(later.operation, Known::Unrecognized("templates".into()));
}
