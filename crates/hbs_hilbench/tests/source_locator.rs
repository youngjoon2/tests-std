//! Hand-written expectations from P4 / HC-236..240. No real hilbench claims.
#![allow(clippy::unwrap_used)]
use hbs_hilbench::*;
use hbs_rpc::{Exit, Message, Output};
use serde_json::json;

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ALL: &str = r#"{"schema":1,"attached":["inspect","progress","events","results"]}"#;
fn availability(value: Option<&str>) -> SourceLocatorAvailability {
    let field = value
        .map(|v| format!(r#""source_locator":{v}"#))
        .unwrap_or_default();
    let Reply::Capabilities(caps) = Query::Capabilities
        .decode(&Output {
            stdout: format!(r#"{{"schema":1,"features":{{{field}}}}}"#).into_bytes(),
            stderr: vec![],
            exit: Exit { code: Some(0) },
        })
        .unwrap()
    else {
        panic!()
    };
    SourceLocatorAvailability::assess(&caps)
}
fn message(data: &str) -> Message {
    let envelope = format!(r#"{{"schema_version":1,"ok":true,"data":{data}}}"#);
    Message::parse(
        json!({"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":envelope}]}})
            .to_string()
            .as_bytes(),
    )
    .unwrap()
}
fn id() -> JobId {
    JobId::from_saved("placeholder-job-id".into())
}
fn job() -> JobSnapshot {
    let GetJobOutcome::Snapshot(job) =
        GetJobOutcome::decode(&message(r#"{"status":"passed"}"#), &id())
    else {
        panic!()
    };
    job
}
fn evidence(rows: &[Contract], specific: &str) {
    for id in ["HC-181", "HC-236", specific] {
        assert!(
            rows.iter()
                .any(|row| row.id == id && row.status == ContractStatus::ProposedUnverified)
        );
    }
}
fn shape(error: &ErrorKind, field: &str) {
    let ErrorKind::Shape { path, excerpt, .. } = error else {
        panic!("{error:?}")
    };
    assert_eq!(path, field);
    assert!(!excerpt.bytes.is_empty());
}

#[test]
fn capability_failure_reasons_and_unknown_names_are_distinct() {
    let cases = [
        (None, SourceLocatorUnavailable::CapabilityAbsent),
        (Some("false"), SourceLocatorUnavailable::NotObject),
        (Some("null"), SourceLocatorUnavailable::NotObject),
        (
            Some(r#"{"attached":[]}"#),
            SourceLocatorUnavailable::Missing("$.features.source_locator.schema".into()),
        ),
        (
            Some(r#"{"schema":1}"#),
            SourceLocatorUnavailable::Missing("$.features.source_locator.attached".into()),
        ),
        (
            Some(r#"{"schema":1,"schema":1,"attached":[]}"#),
            SourceLocatorUnavailable::DuplicateKey("schema".into()),
        ),
        (
            Some(r#"{"schema":1,"attached":[],"attached":[]}"#),
            SourceLocatorUnavailable::DuplicateKey("attached".into()),
        ),
    ];
    for (raw, expected) in cases {
        let a = availability(raw);
        assert_eq!(a.raw.as_ref().map(RawJson::as_str), raw);
        for place in [
            SourceLocatorPlace::Inspect,
            SourceLocatorPlace::Progress,
            SourceLocatorPlace::Events,
            SourceLocatorPlace::Results,
        ] {
            assert_eq!(a.at(place), Err(expected.clone()));
        }
    }
    for raw in [
        r#"{"schema":"1","attached":[]}"#,
        r#"{"schema":1.0,"attached":[]}"#,
        r#"{"schema":1e0,"attached":[]}"#,
        r#"{"schema":null,"attached":[]}"#,
        r#"{"schema":1,"attached":null}"#,
        r#"{"schema":1,"attached":[1]}"#,
    ] {
        assert!(matches!(
            availability(Some(raw)).result,
            Err(SourceLocatorUnavailable::WrongType { .. })
        ));
    }
    assert!(matches!(
        availability(Some(r#"{"schema":2,"attached":[]}"#)).result,
        Err(SourceLocatorUnavailable::UnknownSchema(_))
    ));
    let raw = r#"{"schema":1,"attached":["inspect","placeholder-future","inspect","Events"]}"#;
    let a = availability(Some(raw));
    assert!(a.at(SourceLocatorPlace::Inspect).is_ok());
    assert_eq!(
        a.at(SourceLocatorPlace::Events),
        Err(SourceLocatorUnavailable::NotAttached(
            SourceLocatorPlace::Events
        ))
    );
    assert_eq!(
        a.result.as_ref().unwrap().attached,
        ["inspect", "placeholder-future", "inspect", "Events"]
    );
    assert_eq!(a.raw.unwrap().as_str(), raw);
}

#[test]
fn source_lines_preserve_big_tokens_and_do_not_replace_existing_locations() {
    let a = availability(Some(ALL));
    for token in ["1", "184467440737095516160000000001"] {
        let m = message(&format!(
            r#"{{"errors":["fake",{{"line":7,"tc":"007","sequence":3,"source_line":{token}}}],"script_sha256":"{HASH}"}}"#
        ));
        let read = a.read_inspection(&m);
        evidence(&read.contracts, "HC-237");
        assert_eq!(read.response.raw(), m.raw());
        let source = read.source.unwrap();
        assert_eq!(source.source_lines[0], None);
        assert_eq!(source.source_lines[1].as_ref().unwrap().as_str(), token);
        assert_eq!(source.script_sha256.unwrap().as_str(), HASH);
        let InspectOutcome::Inspection(inspect) = read.outcome else {
            panic!()
        };
        let InspectDiagnostic::Location(location) = &inspect.errors[1] else {
            panic!()
        };
        assert_eq!(location.line.as_deref(), Some("7"));
        assert_eq!(location.row_reference(), (Some("007"), Some("3"), None));

        let progress = a.read_progress(&message(&format!(r#"{{"status":"running","current_tc":"007","current_sequence":3,"source_line":{token}}}"#)), &id());
        evidence(&progress.contracts, "HC-238");
        assert_eq!(
            progress.source.unwrap().source_lines[0]
                .as_ref()
                .unwrap()
                .as_str(),
            token
        );
        let GetJobOutcome::Snapshot(snapshot) = progress.outcome else {
            panic!()
        };
        assert_eq!(snapshot.progress.row_reference(), Some(("007", "3")));

        let events = a.read_events(&message(&format!(r#"{{"events":[{{"seq":1,"t_ms":0,"kind":"command_started","tc":2,"sequence":9,"source_line":{token}}}],"last_seq":1,"more":false}}"#)), &DebugNumber::new(0));
        evidence(&events.contracts, "HC-239");
        assert_eq!(
            events.source.unwrap().source_lines[0]
                .as_ref()
                .unwrap()
                .as_str(),
            token
        );
        let DebugEventsOutcome::Events(page) = events.outcome else {
            panic!()
        };
        assert_eq!(page.events[0].slot().unwrap().tc.as_str(), "2");
        assert_eq!(page.events[0].source_line.as_ref().unwrap().as_str(), token);
    }
    let read = a.read_progress(
        &message(r#"{"status":"running","current_tc":1,"current_sequence":2}"#),
        &id(),
    );
    assert_eq!(
        read.source.unwrap(),
        SourceLocatorData {
            script_sha256: None,
            source_lines: vec![None]
        }
    );
    let read = a.read_inspection(&message(r#"{"errors":[{"line":7}]}"#));
    assert_eq!(read.source.unwrap().source_lines, [None]);
}

#[test]
fn invalid_source_lines_fail_whole_responses_with_paths_and_proposal_evidence() {
    let a = availability(Some(ALL));
    for token in [
        "0", "-1", "-0", "1.5", "1e0", "\"1\"", "null", "true", "{}", "[]",
    ] {
        let m = message(&format!(
            r#"{{"errors":[{{"source_line":1}},{{"source_line":{token}}}]}}"#
        ));
        let read = a.read_inspection(&m);
        assert!(read.source.is_none());
        assert_eq!(read.response.raw(), m.raw());
        evidence(&read.contracts, "HC-237");
        let InspectOutcome::Invalid(error) = read.outcome else {
            panic!("{token}")
        };
        shape(&error, "$.data.errors[1].source_line");
        let read = a.read_progress(
            &message(&format!(r#"{{"status":"running","source_line":{token}}}"#)),
            &id(),
        );
        evidence(&read.contracts, "HC-238");
        assert!(read.source.is_none());
        let GetJobOutcome::Failed(JobFailure::Invalid(error)) = read.outcome else {
            panic!("{token}")
        };
        shape(&error, "$.data.source_line");
        let read = a.read_events(&message(&format!(r#"{{"events":[{{"seq":1,"t_ms":0,"kind":"fake","source_line":{token}}}],"last_seq":1,"more":false}}"#)), &DebugNumber::new(0));
        evidence(&read.contracts, "HC-239");
        assert!(read.source.is_none());
        let DebugEventsOutcome::Failed(JobFailure::Invalid(error)) = read.outcome else {
            panic!("{token}")
        };
        shape(&error, "$.data.events[0].source_line");
    }
}

#[test]
fn hashes_are_strict_in_every_advertised_place_and_preserve_json_escapes() {
    let a = availability(Some(ALL));
    let hash = format!("\"\\u0061{}\"", "a".repeat(63));
    let read = a.read_summary(&message(&format!(r#"{{"script_sha256":{hash}}}"#)), &job());
    evidence(&read.contracts, "HC-240");
    let value = read.source.unwrap().script_sha256.unwrap();
    assert_eq!(value.as_str(), HASH);
    assert_eq!(value.raw().as_str(), hash);
    for value in [
        json!("A".repeat(64)),
        json!("a".repeat(63)),
        json!("a".repeat(65)),
        json!("g".repeat(64)),
        json!(null),
        json!(42),
        json!(false),
    ] {
        let read = a.read_inspection(&message(&format!(
            r#"{{"errors":[],"script_sha256":{value}}}"#
        )));
        assert!(read.source.is_none());
        let InspectOutcome::Invalid(error) = read.outcome else {
            panic!()
        };
        shape(&error, "$.data.script_sha256");
        let read = a.read_progress(
            &message(&format!(
                r#"{{"status":"running","script_sha256":{value}}}"#
            )),
            &id(),
        );
        let GetJobOutcome::Failed(JobFailure::Invalid(error)) = read.outcome else {
            panic!()
        };
        shape(&error, "$.data.script_sha256");
        let read = a.read_events(
            &message(&format!(
                r#"{{"events":[],"last_seq":0,"more":false,"script_sha256":{value}}}"#
            )),
            &DebugNumber::new(0),
        );
        let DebugEventsOutcome::Failed(JobFailure::Invalid(error)) = read.outcome else {
            panic!()
        };
        shape(&error, "$.data.script_sha256");
        let m = message(&format!(r#"{{"script_sha256":{value}}}"#));
        let read = a.read_summary(&m, &job());
        assert!(read.source.is_none());
        assert_eq!(read.response.raw(), m.raw());
        evidence(&read.contracts, "HC-240");
        let SummaryOutcome::Failed(JobFailure::Invalid(error)) = read.outcome else {
            panic!()
        };
        shape(&error, "$.data.script_sha256");
    }
}

#[test]
fn unadvertised_places_keep_legacy_outcomes_and_exact_opaque_bytes() {
    for a in [
        availability(None),
        availability(Some(r#"{"schema":1,"attached":["placeholder-only"]}"#)),
        availability(Some("false")),
    ] {
        let opaque = r#"{ "placeholder":1e0, "placeholder":null }"#;
        let inspect_message = message(&format!(
            r#"{{"errors":[{{"source_line":{opaque}}}],"script_sha256":null}}"#
        ));
        let read = a.read_inspection(&inspect_message);
        assert!(read.source.is_none());
        assert_eq!(
            format!("{:?}", read.outcome),
            format!("{:?}", Inspection::decode(&inspect_message))
        );
        assert_eq!(read.response.raw(), inspect_message.raw());
        assert_eq!(
            read.contracts,
            Inspection::decode(&inspect_message).contracts()
        );
        let m = message(&format!(
            r#"{{"status":"running","source_line":{opaque},"script_sha256":null}}"#
        ));
        let read = a.read_progress(&m, &id());
        assert!(read.source.is_none());
        assert_eq!(
            format!("{:?}", read.outcome),
            format!("{:?}", GetJobOutcome::decode(&m, &id()))
        );
        let GetJobOutcome::Snapshot(snapshot) = read.outcome else {
            panic!()
        };
        assert!(snapshot.data.as_str().contains(opaque));
        let m = message(&format!(
            r#"{{"events":[{{"seq":1,"t_ms":0,"kind":"fake","source_line":{opaque}}}],"last_seq":1,"more":false,"script_sha256":null}}"#
        ));
        let read = a.read_events(&m, &DebugNumber::new(0));
        assert!(read.source.is_none());
        assert_eq!(
            format!("{:?}", read.outcome),
            format!("{:?}", DebugEventsOutcome::decode(&m, &DebugNumber::new(0)))
        );
        let DebugEventsOutcome::Events(events) = read.outcome else {
            panic!()
        };
        assert_eq!(
            events.events[0].source_line.as_ref().unwrap().as_str(),
            opaque
        );
        let m = message(&format!(r#"{{"script_sha256":{opaque}}}"#));
        let read = a.read_summary(&m, &job());
        assert!(read.source.is_none());
        assert_eq!(
            format!("{:?}", read.outcome),
            format!("{:?}", SummaryOutcome::decode(&m, &job()))
        );
        let SummaryOutcome::Summary(summary) = read.outcome else {
            panic!()
        };
        assert!(summary.facts.data.as_str().contains(opaque));
    }
}

#[test]
fn result_header_is_explicit_and_bad_source_cells_keep_all_nine_values() {
    let bytes = include_bytes!("../fixtures/result-locator.csv");
    let file = ResultFile::parse(bytes, ResultHeader::SourceLocator).unwrap();
    assert_eq!(file.as_bytes(), bytes);
    assert!(!bytes.starts_with(&[0xef, 0xbb, 0xbf]));
    assert!(!bytes.contains(&b'\r'));
    assert!(bytes.ends_with(b"\n"));
    assert!(file.shape_errors.is_empty());
    let rows: Vec<_> = file
        .parts
        .iter()
        .filter_map(|p| match p {
            ResultPart::Line(l) if l.kind == ResultLineKind::Row => Some(l),
            _ => None,
        })
        .collect();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0].source_line.as_ref().unwrap().as_str(), "1");
    assert_eq!(
        rows[1].source_line.as_ref().unwrap().as_str(),
        "184467440737095516160000000001"
    );
    assert!(rows[2].source_line.is_none());
    assert!(rows[2].problems.is_empty());
    for row in &rows[3..] {
        let [ResultLineProblem::InvalidSourceLine { span, evidence }] = row.problems.as_slice()
        else {
            panic!()
        };
        assert!(!file.bytes(*span).unwrap().is_empty());
        assert_eq!(evidence, &file.evidence);
        let v = row.values().unwrap();
        assert_eq!(
            (
                v.tc,
                v.sequence,
                v.command,
                v.parameters,
                v.window_time,
                v.description,
                v.details,
                v.result,
                v.reason_code
            ),
            (
                "1",
                "2",
                "FakeCommand",
                "fake=1",
                "0",
                "fake-description",
                "fake-details",
                "fake-result",
                "fake-reason"
            )
        );
    }
    for id in ["HC-181", "HC-236", "HC-240"] {
        assert!(
            file.evidence
                .contracts
                .iter()
                .any(|r| r.id.as_str() == id && r.status == ContractStatus::ProposedUnverified)
        );
    }
    let original = include_bytes!("../fixtures/result-example.csv");
    for (bytes, header) in [
        (bytes.as_slice(), ResultHeader::Original),
        (original.as_slice(), ResultHeader::SourceLocator),
    ] {
        let invalid = ResultFile::parse(bytes, header).unwrap();
        assert!(!invalid.shape_errors.is_empty());
        assert_eq!(invalid.as_bytes(), bytes);
        assert!(
            invalid
                .parts
                .iter()
                .all(|p| !matches!(p,ResultPart::Line(l) if l.values().is_some()))
        );
    }
    assert_eq!(
        ResultHeader::from_availability(&availability(None)),
        ResultHeader::Original
    );
    assert_eq!(
        ResultHeader::from_availability(&availability(Some(ALL))),
        ResultHeader::SourceLocator
    );
}

#[test]
fn result_decimal_grammar_and_source_spans_are_lossless() {
    let header = "TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode,SourceLine\n";
    for cell in [
        "0", "-0", "-1", "01", "+1", "1.0", "1e0", " 1", "1 ", "null", "fake",
    ] {
        let bytes =
            format!("{header}1,2,FakeCommand,fake=1,0,description,details,result,reason,{cell}\n")
                .into_bytes();
        let file = ResultFile::parse(&bytes, ResultHeader::SourceLocator).unwrap();
        let ResultPart::Line(row) = &file.parts[1] else {
            panic!()
        };
        let [ResultLineProblem::InvalidSourceLine { span, .. }] = row.problems.as_slice() else {
            panic!("{cell}")
        };
        assert_eq!(file.bytes(*span).unwrap(), cell.as_bytes());
        assert_eq!(row.values().unwrap().reason_code, "reason");
        assert!(row.source_line.is_none());
        let mut end = 0;
        for part in &file.parts {
            assert_eq!(part.span().start, end);
            end = part.span().end;
        }
        assert_eq!(end, bytes.len());
    }
    for cell in ["", "1", "\"1\""] {
        let file = ResultFile::parse(
            format!("{header}1,2,FakeCommand,,,description,details,result,reason,{cell}\n")
                .as_bytes(),
            ResultHeader::SourceLocator,
        )
        .unwrap();
        let ResultPart::Line(row) = &file.parts[1] else {
            panic!()
        };
        assert!(row.problems.is_empty());
        assert_eq!(
            row.source_line.as_ref().map(SourceLine::as_str),
            if cell.is_empty() { None } else { Some("1") }
        );
    }
}

#[test]
fn absent_values_duplicates_and_tool_error_precedence_remain_explicit() {
    let a = availability(Some(ALL));
    let read = a.read_events(
        &message(r#"{"events":[{"seq":1,"t_ms":0,"kind":"paused"}],"last_seq":1,"more":false}"#),
        &DebugNumber::new(0),
    );
    assert_eq!(
        read.source.unwrap(),
        SourceLocatorData {
            script_sha256: None,
            source_lines: vec![None]
        }
    );
    let read = a.read_summary(&message("{}"), &job());
    assert_eq!(
        read.source.unwrap(),
        SourceLocatorData {
            script_sha256: None,
            source_lines: vec![]
        }
    );
    let read = a.read_inspection(&message(
        r#"{"errors":[{"source_line":1,"source_line":2}]}"#,
    ));
    assert!(matches!(
        read.outcome,
        InspectOutcome::Invalid(ErrorKind::Shape {
            problem: ShapeProblem::DuplicateKey { .. },
            ..
        })
    ));
    assert!(read.source.is_none());
    let read = a.read_summary(
        &message(&format!(
            r#"{{"script_sha256":"{HASH}","script_sha256":"{HASH}"}}"#
        )),
        &job(),
    );
    assert!(matches!(
        read.outcome,
        SummaryOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
            problem: ShapeProblem::DuplicateKey { .. },
            ..
        }))
    ));
    assert!(read.source.is_none());
    let envelope = r#"{"schema_version":1,"ok":true,"data":{"errors":[{"source_line":0}]}}"#;
    let m = Message::parse(json!({"jsonrpc":"2.0","id":1,"result":{"isError":true,"content":[{"type":"text","text":envelope}]}}).to_string().as_bytes()).unwrap();
    let read = a.read_inspection(&m);
    let InspectOutcome::ToolFailure { envelope } = read.outcome else {
        panic!()
    };
    shape(
        envelope.as_ref().as_ref().unwrap_err(),
        "$.data.errors[0].source_line",
    );
    assert!(read.source.is_none());
    evidence(&read.contracts, "HC-237");
}
