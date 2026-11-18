#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::run::*;
use futures::FutureExt;
use hbs_doc::{Edit, Editor, IndexedLookupError, IndexedRowLookup, LookupUncertainty, Uncertainty};
use hbs_hilbench::*;
use hbs_rpc::{Exit, Message, Output, mcp::McpError};
use serde_json::json;

#[path = "../../fixtures/rowlink.rs"]
mod fixture;
use fixture::*;

fn message(data: &str) -> Message {
    envelope(&format!(
        r#"{{"schema_version":1,"ok":true,"data":{data}}}"#
    ))
}
fn envelope(text: &str) -> Message {
    Message::parse(
        json!({"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":text}]}})
            .to_string()
            .as_bytes(),
    )
    .unwrap()
}
fn capability(bytes: &[u8]) -> SourceLocatorAvailability {
    let Reply::Capabilities(caps) = Query::Capabilities
        .decode(&Output {
            stdout: bytes.to_vec(),
            stderr: vec![],
            exit: Exit { code: Some(0) },
        })
        .unwrap()
    else {
        panic!()
    };
    SourceLocatorAvailability::assess(&caps)
}
fn available() -> SourceLocatorAvailability {
    capability(CAPABILITIES)
}
fn run(summary: Option<&str>, bytes: &[u8]) -> RunRecord {
    let id = JobId::from_saved("FAKE-rowlink-job".into());
    let GetJobOutcome::Snapshot(job) =
        GetJobOutcome::decode(&message(r#"{"status":"failed"}"#), &id)
    else {
        panic!()
    };
    let summary = summary.map(message);
    RunRecord {
        id: RunId(1),
        source: RunSource {
            path: "FAKE.csv".into(),
            bytes: Arc::from(bytes),
            revision_label: "fake".into(),
            revision: None,
            stamp: None,
            authoring: None,
        },
        input: MockRun {
            script: "FAKE.csv".into(),
            bench_config: None,
            elf_path: None,
            report: None,
        },
        start: StartState::Started,
        start_evidence: Evidence::default(),
        job: Some(id),
        status: Some(job.status.clone()),
        observation: Observation::Terminal,
        last_query: None,
        query_evidence: Evidence::default(),
        snapshot: Some(job.clone()),
        snapshot_evidence: Evidence::default(),
        cancel_attempted: false,
        cancel_outcome: None,
        cancel_evidence: Evidence::default(),
        summary_attempted: summary.is_some(),
        result: summary
            .as_ref()
            .map(|m| ResultState::Received(Box::new(SummaryOutcome::decode(m, &job))))
            .unwrap_or(ResultState::BeforeSummary),
        summary_evidence: Evidence {
            response: summary.as_ref().map(|m| m.raw().to_owned()),
            ..Evidence::default()
        },
        disagreement: None,
        retained: true,
        debug_start: None,
        debug: None,
        debug_error: None,
    }
}
fn summary(hash: &str) -> String {
    format!(r#"{{"script_sha256":"{hash}"}}"#)
}
fn result_request(result: &[u8], p4: bool) -> ResultLinkRequest {
    ResultLinkRequest {
        result_bytes: Arc::from(result),
        run: Arc::new(run(Some(&summary(SOURCE_HASH)), SOURCE)),
        availability: p4.then(available),
        current: None,
    }
}
fn inspect_request(data: &str, p4: bool) -> InspectionLinkRequest {
    let Reply::Capabilities(caps) = Query::Capabilities
        .decode(&Output {
            stdout: br#"{"schema":1,"features":{"fake_tool":{"name":"fake"}}}"#.to_vec(),
            stderr: vec![],
            exit: Exit { code: Some(0) },
        })
        .unwrap()
    else {
        panic!()
    };
    let record = InspectRecord {
        path: "FAKE.csv".into(),
        sent_path: "FAKE.csv".into(),
        workspace: "FAKE".into(),
        protocol_version: "fake".into(),
        tool: caps.features["fake_tool"].clone(),
    };
    InspectionLinkRequest {
        saved_bytes: Arc::from(SOURCE),
        response: record.finish(Ok(message(data))),
        availability: p4.then(available),
        current: None,
    }
}
fn data_links(result: &ResultLinks) -> Vec<&RowLink> {
    result
        .file
        .parts
        .iter()
        .zip(&result.links)
        .filter_map(|(part, link)| match part {
            ResultPart::Line(line) if line.values().is_some() => link.as_ref(),
            _ => None,
        })
        .collect()
}
fn exact_line(result: &ResultLinks, position: usize) -> usize {
    let RowLink::SourceLine { row, .. } = data_links(result)[position] else {
        panic!()
    };
    result.source.row(*row).unwrap().physical_line
}

#[test]
fn public_sha256_vector_and_exact_bom_crlf_bytes() {
    // FIPS 180-2 B.1, reproduced by NIST:
    // https://www.nist.gov/itl/ai/ai-standards-and-guidelines-group/nsrl-test-data
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256(b"\xef\xbb\xbfabc\r\n"),
        "c3199f17595cd7b59cea561d9cb96f204ef903c38b1b9cb4a50b7e68d286f675"
    );
    assert_eq!(sha256(SOURCE), SOURCE_HASH);
    assert_ne!(sha256(b"abc\n"), sha256(b"abc\r\n"));
}

#[test]
fn lookup_preserves_all_branches_and_reference_whitespace() {
    let bytes = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n1,1,Fake,,,,,,\n2,1,Other,,,,,,\n1,1,Missing,,,,,,\n9,1,Fake,,,,,,\n1,1, Fake,,,,,,\n";
    let linked = results::compute(result_request(bytes, false)).unwrap();
    let rows = data_links(&linked);
    let RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { candidates, .. })) = rows[0] else {
        panic!()
    };
    assert_eq!(
        candidates
            .iter()
            .map(|id| linked.source.row(*id).unwrap().physical_line)
            .collect::<Vec<_>>(),
        [4, 5]
    );
    assert!(matches!(
        rows[1],
        RowLink::Lookup(Ok(IndexedRowLookup::Exact { .. }))
    ));
    assert!(matches!(
        rows[2],
        RowLink::Lookup(Ok(IndexedRowLookup::SlotOnly { .. }))
    ));
    assert!(matches!(
        rows[3],
        RowLink::Lookup(Ok(IndexedRowLookup::NotFound))
    ));
    let RowLink::Lookup(Err(IndexedLookupError::UnresolvedReference { problems })) = rows[4] else {
        panic!()
    };
    assert_eq!(
        problems[0].reason,
        LookupUncertainty::Unresolved(Uncertainty::SurroundingWhitespace)
    );
    assert_eq!(linked.route.limitation(), LOOKUP_LIMITATION);
    assert!(linked.association_notice().contains("호출자"));
    assert_eq!(linked.file.as_bytes(), bytes);
    assert!(linked.source.local_sha256.is_none());
}

#[test]
fn p4_chooses_one_repeated_row_and_retains_identity_disagreement() {
    let linked = results::compute(result_request(LOCATED_RESULT, true)).unwrap();
    assert_eq!(exact_line(&linked, 0), 5);
    assert!(matches!(linked.hash, HashStatus::Same(_)));
    let changed = String::from_utf8(LOCATED_RESULT.to_vec())
        .unwrap()
        .replace("1,1,Fake", "9,1,Fake");
    let linked = results::compute(result_request(changed.as_bytes(), true)).unwrap();
    let RowLink::SourceLine {
        row,
        different,
        unavailable,
    } = data_links(&linked)[0]
    else {
        panic!()
    };
    assert_eq!(different, &[Column::Tc]);
    assert!(unavailable.is_empty());
    assert_eq!(linked.source.row(*row).unwrap().raw, "1,1,Fake,,,second\n");
    assert!(
        String::from_utf8(linked.file.as_bytes().to_vec())
            .unwrap()
            .contains("9,1,Fake")
    );
}

#[test]
fn mismatching_hash_blocks_every_row_without_lookup() {
    let mut request = result_request(LOCATED_RESULT, true);
    let mut bytes = LOCATED_RESULT.to_vec();
    bytes.extend_from_slice(b"2,1,Other,,,,,,,6\n");
    request.result_bytes = bytes.into();
    request.run = Arc::new(run(Some(&summary(&"a".repeat(64))), SOURCE));
    let linked = results::compute(request).unwrap();
    assert_eq!(data_links(&linked).len(), 2);
    assert!(
        data_links(&linked)
            .iter()
            .all(|link| matches!(link, RowLink::Unlinked(Unlinked::HashMismatch)))
    );
    let lookup_input = results::compute(result_request(RESULT, false)).unwrap();
    assert!(matches!(
        data_links(&lookup_input)[0],
        RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { .. }))
    ));
}

#[test]
fn missing_and_failed_summary_causes_are_distinct_and_retained() {
    for (value, expected) in [
        (None, HashMissing::SummaryAbsent),
        (Some("{}"), HashMissing::NotProvided),
        (Some(r#"{"script_sha256":5}"#), HashMissing::SummaryFailed),
    ] {
        let mut request = result_request(LOCATED_RESULT, true);
        request.run = Arc::new(run(value, SOURCE));
        let linked = results::compute(request).unwrap();
        assert!(
            matches!(data_links(&linked)[0], RowLink::Unlinked(Unlinked::HashMissing(reason)) if *reason == expected)
        );
        if expected == HashMissing::SummaryFailed {
            assert!(
                matches!(&linked.summary, Some(Ok(read)) if matches!(read.outcome, SummaryOutcome::Failed(_)))
            );
        }
    }
    let mut request = result_request(LOCATED_RESULT, true);
    Arc::make_mut(&mut request.run).summary_evidence.response = Some("not JSON".into());
    let linked = results::compute(request).unwrap();
    assert!(matches!(
        linked.summary,
        Some(Err(SummaryReadError::InvalidMessage(_)))
    ));
    assert!(matches!(
        linked.hash,
        HashStatus::Missing(HashMissing::SummaryInvalidMessage)
    ));
}

#[test]
fn p4_physical_line_failure_reasons_remain_distinct() {
    let header = "TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode,SourceLine\n";
    let mut bytes = header.to_owned();
    for line in [
        "",
        "1",
        "2",
        "3",
        "9",
        "184467440737095516160000000001",
        "01",
    ] {
        bytes.push_str(&format!("1,1,Fake,,,,,,,{line}\n"));
    }
    let linked = results::compute(result_request(bytes.as_bytes(), true)).unwrap();
    let rows = data_links(&linked);
    assert!(matches!(
        rows[0],
        RowLink::Unlinked(Unlinked::SourceLineMissing)
    ));
    assert!(matches!(
        rows[1],
        RowLink::Unlinked(Unlinked::SourceLineNotData(LineKind::Header))
    ));
    assert!(matches!(
        rows[2],
        RowLink::Unlinked(Unlinked::SourceLineNotData(LineKind::Comment))
    ));
    assert!(matches!(
        rows[3],
        RowLink::Unlinked(Unlinked::SourceLineNotData(LineKind::Blank))
    ));
    assert!(matches!(
        rows[4],
        RowLink::Unlinked(Unlinked::SourceLineOutOfRange)
    ));
    assert!(matches!(
        rows[5],
        RowLink::Unlinked(Unlinked::SourceLineOutOfRange)
    ));
    assert!(matches!(
        rows[6],
        RowLink::Unlinked(Unlinked::InvalidSourceLine)
    ));
}

#[test]
fn current_rows_use_snapshot_ids_only_when_every_byte_matches() {
    let original = std::str::from_utf8(SOURCE).unwrap();
    let prefixed = original.replace("# fake\n", "9,9,Extra,,,\n# fake\n");
    let mut editor = Editor::new(Document::from_text(&prefixed));
    let extra = editor.document().rows()[0].id;
    editor.apply(&[Edit::DeleteRow { row: extra }]).unwrap();
    assert_eq!(editor.document().as_bytes(), SOURCE);
    let current = editor.snapshot();
    let mut request = result_request(LOCATED_RESULT, true);
    request.current = Some(current.clone());
    let linked = results::compute(request).unwrap();
    let RowLink::SourceLine { row, .. } = data_links(&linked)[0] else {
        panic!()
    };
    let location = linked.source.row(*row).unwrap();
    assert_eq!(location.current_row, Some(current.rows()[1].id));
    assert_ne!(location.current_row, Some(*row));
    let mut request = result_request(LOCATED_RESULT, true);
    request.current = Some(Arc::new(Document::from_text(
        &original.replace("first", "First"),
    )));
    let linked = results::compute(request).unwrap();
    let RowLink::SourceLine { row, .. } = data_links(&linked)[0] else {
        panic!()
    };
    assert_eq!(linked.source.current_state, CurrentDocument::DifferentBytes);
    assert_eq!(linked.source.row(*row).unwrap().current_row, None);
}

#[test]
fn broken_unbound_nonrow_and_non_utf8_result_keep_original_problems() {
    let bytes = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n#fake\nbroken\n";
    let linked = results::compute(result_request(bytes, false)).unwrap();
    assert_eq!(linked.file.as_bytes(), bytes);
    assert!(
        linked
            .links
            .iter()
            .flatten()
            .all(|link| matches!(link, RowLink::Unlinked(Unlinked::ResultNonRow(_))))
    );
    let ResultPart::Line(line) = &linked.file.parts[2] else {
        panic!()
    };
    assert!(!line.problems.is_empty());
    let bytes = b"wrong,header\n1,1,Fake,,,,,,\n";
    let linked = results::compute(result_request(bytes, false)).unwrap();
    assert!(!linked.file.shape_errors.is_empty());
    assert!(matches!(
        linked.links[1],
        Some(RowLink::Unlinked(Unlinked::ResultNonRow(
            ResultLineKind::Unbound
        )))
    ));
    let linked = results::compute(result_request(b"\xff", false)).unwrap();
    assert!(!linked.file.shape_errors.is_empty());
    assert!(linked.links.iter().all(Option::is_none));
    assert_eq!(linked.file.as_bytes(), b"\xff");
}

#[test]
fn inspection_lookup_never_uses_legacy_line_or_fills_missing_positions() {
    let linked = inspection::compute(inspect_request(
        r#"{"errors":["fake text",{"tc":1,"line":4},{"tc":"1","sequence":"1","command":"Fake"},{"tc":"01","sequence":1,"command":"Fake"}]}"#,
        false,
    ));
    assert!(matches!(
        linked.links[0],
        RowLink::Unlinked(Unlinked::TextDiagnostic)
    ));
    assert!(matches!(
        linked.links[1],
        RowLink::Unlinked(Unlinked::LocationMissing)
    ));
    assert!(matches!(
        linked.links[2],
        RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { .. }))
    ));
    assert!(matches!(
        linked.links[3],
        RowLink::Lookup(Err(IndexedLookupError::UnresolvedReference { .. }))
    ));
    assert!(linked.original.response.unwrap().raw().contains("01"));
}

#[test]
fn inspection_p4_uses_source_line_and_reports_hash_and_line_absence() {
    let data = format!(
        r#"{{"script_sha256":"{SOURCE_HASH}","errors":[{{"line":999,"source_line":5,"tc":1,"sequence":1,"command":"Fake"}},{{"line":4}},"fake"]}}"#
    );
    let linked = inspection::compute(inspect_request(&data, true));
    let RowLink::SourceLine { row, .. } = linked.links[0] else {
        panic!()
    };
    assert_eq!(linked.source.row(row).unwrap().physical_line, 5);
    assert!(matches!(
        linked.links[1],
        RowLink::Unlinked(Unlinked::SourceLineMissing)
    ));
    assert!(matches!(
        linked.links[2],
        RowLink::Unlinked(Unlinked::TextDiagnostic)
    ));
    let linked = inspection::compute(inspect_request(
        r#"{"errors":[{"source_line":5,"tc":1,"sequence":1,"command":"Fake"}]}"#,
        true,
    ));
    assert!(matches!(
        linked.links[0],
        RowLink::Unlinked(Unlinked::HashMissing(HashMissing::NotProvided))
    ));
    let linked = inspection::compute(inspect_request(
        &data.replace(SOURCE_HASH, &"a".repeat(64)),
        true,
    ));
    assert!(matches!(
        linked.links[0],
        RowLink::Unlinked(Unlinked::HashMismatch)
    ));
}

#[test]
fn invalid_and_rejected_inspections_do_not_expose_partial_links() {
    for data in [
        r#"{"errors":[{"source_line":0}]}"#,
        r#"{"errors":[5]}"#,
        r#"{"errors":[],"script_sha256":null}"#,
    ] {
        let linked = inspection::compute(inspect_request(data, true));
        assert_eq!(linked.status, InspectionLinkStatus::ResponseFailed);
        assert!(matches!(linked.outcome, InspectOutcome::Invalid(_)));
        assert!(linked.links.is_empty());
        assert!(linked.original.response.is_some());
    }
    let mut request = inspect_request(r#"{"errors":[]}"#, true);
    request.response.response = Some(envelope(
        r#"{"schema_version":1,"ok":false,"error":{"code":"fake-refused","message":"fake reason"}}"#,
    ));
    let linked = inspection::compute(request);
    assert!(matches!(linked.outcome, InspectOutcome::Envelope { .. }));
    assert!(linked.links.is_empty());
    let mut request = inspect_request(r#"{"errors":[]}"#, true);
    request.response = request
        .response
        .request
        .finish(Err(McpError::NoResponse(hbs_rpc::EndReason::OwnerDropped)));
    let linked = inspection::compute(request);
    assert_eq!(linked.status, InspectionLinkStatus::ResponseMissing);
    assert!(matches!(linked.outcome, InspectOutcome::Mcp(_)));
    assert!(linked.links.is_empty());
}

#[test]
fn capability_selects_one_route_and_header_per_place() {
    let only_inspect = capability(
        br#"{"schema":1,"features":{"source_locator":{"schema":1,"attached":["inspect"]}}}"#,
    );
    let mut request = result_request(RESULT, true);
    request.availability = Some(only_inspect.clone());
    let linked = results::compute(request).unwrap();
    assert!(matches!(
        linked.route,
        LinkRoute::Lookup(LocatorUnavailable::Reported(
            SourceLocatorUnavailable::NotAttached(SourceLocatorPlace::Results)
        ))
    ));
    assert!(linked.file.shape_errors.is_empty());
    let mut request = result_request(LOCATED_RESULT, true);
    request.availability = Some(only_inspect);
    assert!(
        !results::compute(request)
            .unwrap()
            .file
            .shape_errors
            .is_empty()
    );
    let mut request = inspect_request(
        r#"{"errors":[{"source_line":0,"tc":1,"sequence":1,"command":"Fake"}]}"#,
        true,
    );
    request.availability = Some(capability(
        br#"{"schema":1,"features":{"source_locator":{"schema":1,"attached":["results"]}}}"#,
    ));
    let linked = inspection::compute(request);
    assert!(matches!(
        linked.links[0],
        RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { .. }))
    ));
}

#[test]
fn public_entry_points_schedule_background_work_and_keep_evidence_unverified() {
    let cx = gpui::TestAppContext::single();
    let executor = cx.update(|cx| cx.background_executor().clone());
    let result = link_results(&executor, result_request(LOCATED_RESULT, true));
    let inspection = link_inspection(
        &executor,
        inspect_request(
            r#"{"errors":[{"tc":1,"sequence":1,"command":"Fake"}]}"#,
            false,
        ),
    );
    cx.run_until_parked();
    let result = result.now_or_never().unwrap().unwrap();
    let inspection = inspection.now_or_never().unwrap();
    assert_eq!(exact_line(&result, 0), 5);
    assert!(matches!(
        inspection.links[0],
        RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { .. }))
    ));
    for (id, status) in [
        ("HC-123", ContractStatus::DocumentedUnverified),
        ("HC-225", ContractStatus::AssumedUnverified),
        ("HC-236", ContractStatus::ProposedUnverified),
        ("HC-240", ContractStatus::ProposedUnverified),
    ] {
        assert!(
            result
                .contracts
                .iter()
                .any(|row| row.id == id && row.status == status)
        );
    }
    for id in hbs_doc::ROW_LOOKUP_ASSUMPTIONS {
        assert!(
            inspection
                .contracts
                .iter()
                .any(|row| row.id == *id && row.status == ContractStatus::AssumedUnverified)
        );
    }
    assert_eq!(result.integration_notice(), "연동 미검증");
    assert_eq!(inspection.integration_notice(), "연동 미검증");
}

#[test]
fn p4_hashes_bom_crlf_source_without_normalizing_and_rejects_unresolved_lines() {
    // Handwritten bytes, expected digests from independent .NET SHA256 (abc checked first).
    let bytes =
        b"\xef\xbb\xbfTC#,Sequence,Command,Params,WindowTime,Description\r\n1,1,Fake,,,fake\r\n";
    let mut request = result_request(LOCATED_RESULT, true);
    request.run = Arc::new(run(
        Some(&summary(
            "9b3fa5bc32bdc0ed8513b299ae73da7b3a41ea8f79830392f445106d1023a6ff",
        )),
        bytes,
    ));
    request.result_bytes = Arc::from(
        std::str::from_utf8(LOCATED_RESULT)
            .unwrap()
            .replace(",5\n", ",2\n")
            .as_bytes(),
    );
    let linked = results::compute(request).unwrap();
    assert_eq!(linked.source.bytes.as_ref(), bytes);
    assert_eq!(linked.source.document.as_ref().unwrap().as_bytes(), bytes);
    assert!(matches!(linked.hash, HashStatus::Same(_)));
    let RowLink::SourceLine { row, .. } = data_links(&linked)[0] else {
        panic!()
    };
    assert_eq!(linked.source.row(*row).unwrap().raw, "1,1,Fake,,,fake\r\n");

    let mut request = inspect_request(
        r#"{"script_sha256":"8504f58f9af97dae17e738376ce079f2e6d621a281cfc22b4ea339e038161d2a","errors":[{"source_line":2}]}"#,
        true,
    );
    request.saved_bytes = Arc::from(b"\"open\n#fake\n".as_slice());
    let linked = inspection::compute(request);
    assert!(matches!(linked.hash, HashStatus::Same(_)));
    assert!(matches!(
        linked.links[0],
        RowLink::Unlinked(Unlinked::SourceLineNotData(LineKind::Unresolved {
            reason: Uncertainty::QuotedLineBreak,
            ..
        }))
    ));
}

#[test]
fn source_parse_errors_and_partial_lookup_are_not_complete_matches() {
    let mut request = result_request(RESULT, false);
    request.run = Arc::new(run(None, b"\xff"));
    let linked = results::compute(request).unwrap();
    assert!(matches!(
        data_links(&linked)[0],
        RowLink::Unlinked(Unlinked::InvalidSource(_))
    ));
    assert_eq!(linked.source.bytes.as_ref(), b"\xff");
    let mut request = result_request(RESULT, false);
    request.run = Arc::new(run(
        None,
        b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,\n1,1, Fake,,,\n",
    ));
    let linked = results::compute(request).unwrap();
    let RowLink::Lookup(Err(IndexedLookupError::Incomplete {
        observed,
        unresolved,
    })) = data_links(&linked)[0]
    else {
        panic!()
    };
    assert!(matches!(observed, IndexedRowLookup::Exact { .. }));
    assert_eq!(
        unresolved.iter().map(|row| row.line).collect::<Vec<_>>(),
        [3]
    );
    assert_eq!(
        linked
            .source
            .row(unresolved.iter().next().unwrap().row)
            .unwrap()
            .raw,
        "1,1, Fake,,,\n"
    );
}

#[test]
fn inspection_keeps_partial_identity_text_and_p4_disagreement() {
    let data = format!(
        r#"{{"script_sha256":"{SOURCE_HASH}","errors":[{{"source_line":4,"tc":"9","sequence":"01","command":"fAKE"}}]}}"#
    );
    let mut request = inspect_request(&data, true);
    request.current = Some(Arc::new(Document::parse(SOURCE).unwrap()));
    let linked = inspection::compute(request);
    let RowLink::SourceLine {
        row,
        different,
        unavailable,
    } = &linked.links[0]
    else {
        panic!()
    };
    assert_eq!(different, &[Column::Tc, Column::Sequence, Column::Command]);
    assert!(unavailable.is_empty());
    assert!(linked.source.row(*row).unwrap().current_row.is_some());
    let InspectOutcome::Inspection(inspection) = &linked.outcome else {
        panic!()
    };
    let InspectDiagnostic::Location(location) = &inspection.errors[0] else {
        panic!()
    };
    assert_eq!(
        location.row_reference(),
        (Some("9"), Some("01"), Some("fAKE"))
    );
    let linked = inspection::compute(inspect_request(
        r#"{"errors":[{"sequence":1},{"tc":1,"sequence":"1","command":" Fake"}]}"#,
        false,
    ));
    assert!(matches!(
        linked.links[0],
        RowLink::Unlinked(Unlinked::LocationMissing)
    ));
    assert!(matches!(
        linked.links[1],
        RowLink::Lookup(Err(IndexedLookupError::UnresolvedReference { .. }))
    ));
}

#[test]
fn p4_keeps_unreadable_source_identity_separate_from_line_accuracy() {
    let source = b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,,extra\n";
    let mut request = inspect_request(
        r#"{"script_sha256":"3c72623e49ed9c0706001cd0f6370a4e18b6ab5763cf8148cec586952399da04","errors":[{"tc":1,"sequence":1,"command":"Fake","source_line":2},{"tc":1,"sequence":1,"command":"Fake","source_line":2}]}"#,
        true,
    );
    request.saved_bytes = Arc::from(source.as_slice());
    let linked = inspection::compute(request);
    assert_eq!(linked.links.len(), 2);
    for link in &linked.links {
        let RowLink::SourceLine {
            row,
            different,
            unavailable,
        } = link
        else {
            panic!()
        };
        assert_eq!(
            unavailable,
            &[Column::Tc, Column::Sequence, Column::Command]
        );
        assert!(different.is_empty());
        assert_eq!(linked.source.row(*row).unwrap().raw, "1,1,Fake,,,,extra\n");
    }
}
