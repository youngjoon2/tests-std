// Assertions may unwrap test setup; no product path uses these operations.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_catalog::{Coverage, Evidence, KnowledgeStatus};
use hbs_hilbench::*;
use hbs_rpc::{Environment, Exit, Output, Termination};
use std::{ffi::OsString, path::PathBuf};

const CAPS: &[u8] = include_bytes!("../fixtures/capabilities.json");

#[test]
fn execution_failures_attach_supplied_observations_without_inventing_values() {
    use hbs_rpc::{ObservedOutput, RunError};
    let source = hbs_rpc::Error {
        kind: hbs_rpc::ErrorKind::CaptureLimit,
        operation: "stdout".into(),
        detail: "fake capture limit".into(),
        path: None,
        excerpt: b"fake".to_vec(),
    };
    for exit in [
        None,
        Some(Exit { code: None }),
        Some(Exit {
            code: Some(4_294_967_295),
        }),
    ] {
        let failure = RunError {
            error: Box::new(source.clone()),
            observed: ObservedOutput {
                stdout: Some(vec![0xff; 600]),
                stderr: Some(b"fake stderr\x00\xff".to_vec()),
                exit,
            },
        };
        let error = Query::Catalog.finish(Err(failure)).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Execution(Box::new(source.clone())));
        assert_eq!(
            error.diagnostics.stdout,
            Some(Excerpt {
                bytes: vec![0xff; 512],
                truncated: true
            })
        );
        assert_eq!(
            error.diagnostics.stderr,
            Some(Excerpt {
                bytes: b"fake stderr\x00\xff".to_vec(),
                truncated: false
            })
        );
        assert_eq!(error.diagnostics.exit, exit);
    }
    for (stdout, stderr) in [(None, Some(Vec::new())), (Some(Vec::new()), None)] {
        let failure = RunError {
            error: Box::new(source.clone()),
            observed: ObservedOutput {
                stdout: stdout.clone(),
                stderr: stderr.clone(),
                exit: None,
            },
        };
        let error = Query::Catalog.finish(Err(failure)).unwrap_err();
        assert_eq!(error.diagnostics.stdout.map(|part| part.bytes), stdout);
        assert_eq!(error.diagnostics.stderr.map(|part| part.bytes), stderr);
        assert_eq!(error.diagnostics.exit, None);
    }
}
const SURROGATE: &[u8] = include_bytes!("../fixtures/capabilities-surrogate.json");
const CATALOG: &[u8] = include_bytes!("../fixtures/catalog.json");
const INVALID_CATALOG: &[u8] = include_bytes!("../fixtures/catalog-invalid.json");
const STATUS: &[u8] = include_bytes!("../fixtures/kb-status.json");
const SEARCH: &[u8] = include_bytes!("../fixtures/kb-search.json");
const COMPLETE: &[u8] = include_bytes!("../fixtures/kb-get-complete.json");
const PARTIAL: &[u8] = include_bytes!("../fixtures/kb-get-partial.json");
const FAILURE: &[u8] = include_bytes!("../fixtures/kb-error.json");

fn output(stdout: &[u8], code: Option<i64>, stderr: &[u8]) -> Output {
    Output {
        stdout: stdout.to_vec(),
        stderr: stderr.to_vec(),
        exit: Exit { code },
    }
}
fn decode(query: &Query, bytes: &[u8]) -> Reply {
    query.decode(&output(bytes, Some(0), b"")).unwrap()
}
fn get_query() -> Query {
    Query::KbGet {
        id: KbId::supplied("fake:requested"),
    }
}
fn search_query() -> Query {
    Query::KbSearch {
        query: "fake 질의".into(),
        kind: "fake-kind".into(),
        top_k: "03".into(),
    }
}
fn evidence_ids(evidence: &Evidence) -> Vec<&str> {
    match evidence {
        Evidence::Unverified(basis) => basis.contracts().map(|id| id.as_str()).collect(),
        Evidence::Confirmed => panic!("fixture is never confirmed"),
    }
}
fn reply_evidence(reply: &Reply) -> &Evidence {
    match reply {
        Reply::Capabilities(value) => &value.evidence,
        Reply::Catalog(value) => &value.evidence,
        Reply::KbStatus(value) => &value.evidence,
        Reply::KbSearch(value) => &value.evidence,
        Reply::KbGet(value) => &value.evidence,
    }
}
fn error(query: &Query, bytes: &[u8]) -> Error {
    let out = output(bytes, Some(0xffff_ffff), b"fake stderr\xff");
    let error = query.decode(&out).unwrap_err();
    // FB-1, HC-204: every interpretation error carries exact observed diagnostics.
    assert_eq!(error.diagnostics.exit, Some(out.exit));
    assert_eq!(
        error.diagnostics.stdout.as_ref().unwrap().bytes,
        bytes[..bytes.len().min(512)]
    );
    assert_eq!(error.diagnostics.stderr.as_ref().unwrap().bytes, out.stderr);
    assert_eq!(error.contracts, query.contracts());
    error
}

#[test]
fn five_requests_preserve_argv_paths_environment_and_cooperative_lifetime() {
    // Document 04 §1 L10–14 / §6 L84 (HC-004/102/155), NFR-6, I8.
    for value in ["", "한글 🧪 공백", "'single' \"double\"", "007"] {
        let queries = [
            (Query::Capabilities, vec!["capabilities", "--json"]),
            (Query::Catalog, vec!["catalog", "--json"]),
            (Query::KbStatus, vec!["kb", "status", "--json"]),
            (
                Query::KbSearch {
                    query: value.into(),
                    kind: value.into(),
                    top_k: value.into(),
                },
                vec![
                    "kb", "search", value, "--kind", value, "--top-k", value, "--json",
                ],
            ),
            (
                Query::KbGet {
                    id: KbId::supplied(value),
                },
                vec!["kb", "get", value, "--json"],
            ),
        ];
        for (query, expected) in queries {
            let exe = PathBuf::from(r"C:\FAKE-ONLY\한글 공백\fake.exe");
            let cwd = PathBuf::from(r"C:\FAKE-ONLY\가짜 작업");
            let request = Request::new(Some(exe.clone()), cwd.clone(), query.clone()).unwrap();
            assert_eq!(request.query(), &query);
            let spec = request.launch_spec();
            assert_eq!(spec.executable, exe);
            assert_eq!(spec.cwd, cwd);
            assert_eq!(
                spec.args,
                expected.into_iter().map(OsString::from).collect::<Vec<_>>()
            );
            assert_eq!(spec.termination, Termination::Cooperative);
            let Environment::InheritAndOverride(pairs) = &spec.environment else {
                panic!("inherit required")
            };
            assert_eq!(
                pairs,
                &[(
                    OsString::from("HILBENCH_BUSY_POLICY"),
                    OsString::from("fail")
                )]
            );
        }
    }
}

#[test]
fn absent_path_and_rpc_failures_never_become_query_success() {
    // I6; execution failure differs from empty stdout. No process is launched.
    for path in [None, Some(PathBuf::new())] {
        let error = Request::new(path, PathBuf::from("FAKE-ONLY"), Query::Catalog).unwrap_err();
        assert_eq!(error.kind, ErrorKind::MissingExecutable);
        assert_eq!(error.diagnostics.stdout, None);
        assert_eq!(error.diagnostics.stderr, None);
        assert_eq!(error.diagnostics.exit, None);
    }
    for kind in [
        hbs_rpc::ErrorKind::ScriptShim,
        hbs_rpc::ErrorKind::Spawn,
        hbs_rpc::ErrorKind::CaptureLimit,
    ] {
        let source = hbs_rpc::Error {
            kind,
            operation: "fake operation".into(),
            detail: "fake reason".into(),
            path: Some(PathBuf::from("FAKE-ONLY")),
            excerpt: b"fake raw\xff".to_vec(),
        };
        let error = Query::Catalog
            .finish(Err(source.clone().into()))
            .unwrap_err();
        assert_eq!(error.kind, ErrorKind::Execution(Box::new(source)));
        assert_eq!(error.diagnostics.exit, None);
        assert_eq!(error.diagnostics.stderr, None);
    }
}

#[test]
fn opaque_metadata_and_surrogate_marker_are_preserved_without_inference() {
    // HC-197; register §0 surrogate contract. HC-006 forbids version inference.
    let Reply::Capabilities(caps) = decode(&Query::Capabilities, CAPS) else {
        panic!()
    };
    assert_eq!(
        caps.schema.as_str(),
        r#"{"fake":"opaque", "number":123456789012345678901234567890}"#
    );
    assert_eq!(
        caps.features["Fake.한글🧪"].as_str(),
        r#"{"z":1.000,"a":"\uAC00"}"#
    );
    assert_eq!(caps.features["fake-disabled"].as_str(), "false");
    assert_eq!(caps.features["fake-unknown"].as_str(), "null");
    assert_eq!(caps.surrogate, Surrogate::NotDeclared);
    let Reply::Capabilities(caps) = decode(&Query::Capabilities, SURROGATE) else {
        panic!()
    };
    assert_eq!(
        caps.surrogate,
        Surrogate::Declared {
            scenario: "fake-query-complete".into()
        }
    );
    // Marker cannot bypass required schema/features or change strictness.
    for raw in [
        r#"{"schema":1,"features":[],"hbstudio_surrogate":{"scenario":"fake"}}"#,
        r#"{"schema":1,"features":{},"hbstudio_surrogate":null}"#,
        r#"{"schema":1,"features":{},"hbstudio_surrogate":{}}"#,
        r#"{"schema":1,"features":{},"hbstudio_surrogate":{"scenario":false}}"#,
    ] {
        assert!(matches!(
            error(&Query::Capabilities, raw.as_bytes()).kind,
            ErrorKind::Shape { .. }
        ));
    }
}

#[test]
fn catalog_snapshot_retains_order_missing_empty_and_all_value_evidence() {
    // HC-198/199; document 01 §5 L60, document 03 §3 L51 (HC-059).
    let Reply::Capabilities(caps) = decode(&Query::Capabilities, CAPS) else {
        panic!()
    };
    let Reply::Catalog(catalog) = decode(&Query::Catalog, CATALOG) else {
        panic!()
    };
    let Reply::KbStatus(status) = decode(&Query::KbStatus, STATUS) else {
        panic!()
    };
    let snapshot = KnowledgeSnapshot::new(caps, catalog, status).unwrap();
    let catalog = snapshot.catalog();
    assert_eq!(
        catalog
            .commands()
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["Wait", "WaitTime", "ExpectCanRx", "Wait"]
    );
    let first = &catalog.commands()[0];
    assert_eq!(
        first.aliases.value().unwrap(),
        &["WaitTime", "한글 🧪", "WaitTime", ""]
    );
    assert_eq!(
        first.allowed_params.value().unwrap(),
        &["FakeKey", "", "FakeKey"]
    );
    assert_eq!(first.lifecycle.role.value().unwrap(), "ResourceStart");
    assert_eq!(first.lifecycle.family.value().unwrap(), " 미래 🧪 ");
    assert_eq!(first.lifecycle.context_param.value().unwrap(), "FakeKey");
    assert_eq!(first.effect.value().unwrap(), "Expect ReceptionWindow\r\n");
    for evidence in [
        Some(&first.name_evidence),
        first.aliases.evidence(),
        first.allowed_params.evidence(),
        first.lifecycle.role.evidence(),
        first.lifecycle.family.evidence(),
        first.lifecycle.context_param.evidence(),
        first.effect.evidence(),
    ] {
        assert_eq!(evidence, Some(snapshot.catalog_evidence()));
    }
    assert_eq!(
        catalog.commands()[1].aliases.status(),
        KnowledgeStatus::NotProvided
    );
    assert!(catalog.commands()[2].aliases.value().unwrap().is_empty());
    assert!(
        catalog.commands()[2]
            .allowed_params
            .value()
            .unwrap()
            .is_empty()
    );
    assert_eq!(catalog.commands()[2].effect.value().unwrap(), "");
    assert_eq!(catalog.commands()[2].lifecycle.role.value().unwrap(), "");
    for command in catalog.commands() {
        assert_eq!(command.kind.status(), KnowledgeStatus::NotProvided);
        assert_eq!(command.roles.status(), KnowledgeStatus::NotProvided);
        assert_eq!(command.evidence_kind.status(), KnowledgeStatus::NotProvided);
        assert_eq!(command.kb_cards.status(), KnowledgeStatus::NotProvided);
    }
    // HC-158 location unspecified: all three remain absent, even with suggestive values.
    for version in [
        &catalog.versions().runner,
        &catalog.versions().catalog,
        &catalog.versions().kb,
    ] {
        assert_eq!(version.status(), KnowledgeStatus::NotProvided);
    }
    assert_eq!(
        snapshot.catalog_schema().as_str(),
        r#"["FAKE-SCHEMA", 1.00]"#
    );
    assert_eq!(
        snapshot.catalog_tool().as_str(),
        r#"{"fake_version":"NOT-A-VERSION", "future":999999999999999999999999999999}"#
    );
    assert_eq!(
        snapshot.kb_status().data.as_str(),
        r#"{"fake_version":"NOT-A-VERSION", "z":1.000, "a":[3,2,2],"future":null}"#
    );
    assert_eq!(snapshot.capabilities().surrogate, Surrogate::NotDeclared);
}

#[test]
fn catalog_rejects_whole_list_with_element_location_and_excerpt() {
    // HC-199: no partial snapshot; error retains the offending element.
    let failure = error(&Query::Catalog, INVALID_CATALOG);
    let ErrorKind::Shape {
        path,
        problem,
        excerpt,
    } = failure.kind
    else {
        panic!()
    };
    assert_eq!(path, "$.commands[1].aliases");
    assert_eq!(problem, ShapeProblem::Null);
    assert_eq!(excerpt.bytes, br#"{"name":"FakeBroken","aliases":null}"#);
    let long_prefix = " ".repeat(600);
    let bytes = format!(
        r#"{{"schema":1,"tool":1,"commands":[{{"name":"{long_prefix}"}},{{"aliases":[]}}]}}"#
    );
    let failure = error(&Query::Catalog, bytes.as_bytes());
    let ErrorKind::Shape { path, excerpt, .. } = failure.kind else {
        panic!()
    };
    assert_eq!(path, "$.commands[1].name");
    assert_eq!(excerpt.bytes, br#"{"aliases":[]}"#);
    assert!(failure.diagnostics.stdout.unwrap().truncated);
}

#[test]
fn search_keeps_order_duplicates_snippets_and_unknown_completeness() {
    // HC-202; document 01 §5 L62: snippets cannot serve as body or complete list.
    let Reply::KbSearch(search) = decode(&search_query(), SEARCH) else {
        panic!()
    };
    assert_eq!(search.requested_top_k, "03");
    assert_eq!(search.coverage, SearchCoverage::MoreUnknown);
    assert_eq!(
        search.results,
        vec![
            SearchHit {
                id: "fake:두 번째 🧪".into(),
                snippet: " snippet\r\n".into()
            },
            SearchHit {
                id: "fake:first".into(),
                snippet: "".into()
            },
            SearchHit {
                id: "fake:두 번째 🧪".into(),
                snippet: " snippet\r\n".into()
            },
        ]
    );
    let Reply::KbSearch(empty) = decode(
        &search_query(),
        br#"{"schema_version":1,"ok":true,"data":{"results":[]}}"#,
    ) else {
        panic!()
    };
    assert!(empty.results.is_empty());
    assert_eq!(empty.coverage, SearchCoverage::MoreUnknown);
}

#[test]
fn cards_keep_body_sources_and_opaque_continuations_separate() {
    // HC-011/012/161/203, document 01 §5 L61–63: preserve text, no follow-up.
    let Reply::KbGet(complete) = decode(&get_query(), COMPLETE) else {
        panic!()
    };
    assert_eq!(
        complete.card.body.as_bytes(),
        "# 가짜 본문\r\nWait is Action? 추론 금지\n".as_bytes()
    );
    assert_eq!(
        complete.card.sources.value().unwrap(),
        &["FAKE-SOURCE:7", "FAKE-SOURCE:7", ""]
    );
    assert_eq!(complete.card.id.value().unwrap(), "fake:그대로 🧪");
    assert_eq!(complete.card.coverage.value(), Some(&Coverage::Complete));
    assert_eq!(
        complete.continuation,
        Continuation {
            next_part: None,
            next_offset: None
        }
    );
    let Reply::KbGet(partial) = decode(&get_query(), PARTIAL) else {
        panic!()
    };
    assert_eq!(partial.card.body, " 가짜 일부 🧪\r\n");
    assert_eq!(partial.card.id.value().unwrap(), "");
    assert!(partial.card.sources.value().unwrap().is_empty());
    assert_eq!(partial.card.coverage.value(), Some(&Coverage::Partial));
    assert_eq!(
        partial.continuation.next_part.unwrap().as_str(),
        r#"{"z":1.00,"a":"\uAC00"}"#
    );
    assert_eq!(
        partial.continuation.next_offset.unwrap().as_str(),
        "999999999999999999999999999999"
    );
    for token in [
        r#""next_part":false"#,
        r#""next_offset":0"#,
        r#""next_part":"""#,
    ] {
        let raw = format!(r#"{{"schema_version":1,"ok":true,"data":{{"body":"",{token}}}}}"#);
        let Reply::KbGet(card) = decode(&get_query(), raw.as_bytes()) else {
            panic!()
        };
        assert_eq!(card.card.coverage.value(), Some(&Coverage::Partial));
    }
    let Reply::KbGet(minimal) = decode(
        &get_query(),
        br#"{"schema_version":1,"ok":true,"data":{"body":""}}"#,
    ) else {
        panic!()
    };
    assert_eq!(minimal.card.id.status(), KnowledgeStatus::NotProvided);
    assert_eq!(minimal.card.sources.status(), KnowledgeStatus::NotProvided);
    assert_eq!(minimal.card.body, "");
    assert_eq!(minimal.card.coverage.value(), Some(&Coverage::Complete));
}

#[test]
fn command_id_mapping_is_explicit_and_taints_card_evidence() {
    // HC-162 only when caller requests the speculative mapping.
    let id = KbId::for_command("한글 Wait 🧪");
    assert_eq!(id.as_str(), "cmd:한글 Wait 🧪");
    let query = Query::KbGet { id };
    let Reply::KbGet(card) = decode(&query, COMPLETE) else {
        panic!()
    };
    for evidence in [
        Some(&card.evidence),
        card.card.id.evidence(),
        card.card.sources.evidence(),
        card.card.coverage.evidence(),
    ] {
        assert!(evidence_ids(evidence.unwrap()).contains(&"HC-162"));
    }
    assert_eq!(card.card.id.value().unwrap(), "fake:그대로 🧪");
    assert!(!get_query().contracts().iter().any(|row| row.id == "HC-162"));
}

#[test]
fn exit_and_envelope_success_matrix_uses_no_bench_code_meanings() {
    // HC-200/204, document 04 §5 L74: query ok is never TC PASS.
    for (query, success) in [
        (Query::KbStatus, STATUS),
        (search_query(), SEARCH),
        (get_query(), COMPLETE),
    ] {
        for code in [
            Some(0),
            Some(1),
            Some(2),
            Some(4),
            Some(0xffff_ffff),
            Some(-7),
            None,
        ] {
            let result = query.decode(&output(success, code, b"fake diagnostic"));
            if code == Some(0) {
                assert!(result.is_ok());
            } else {
                let error = result.unwrap_err();
                assert_eq!(error.kind, ErrorKind::ExitMismatch);
                assert_eq!(error.diagnostics.exit, Some(Exit { code }));
            }
            let error = query
                .decode(&output(FAILURE, code, b"fake diagnostic"))
                .unwrap_err();
            assert_eq!(
                error.kind,
                ErrorKind::Envelope {
                    code: "FAKE_미래 🧪".into(),
                    message: " fake reason\r\n".into()
                }
            );
            assert_eq!(error.diagnostics.exit, Some(Exit { code }));
        }
    }
    for (query, bytes) in [(Query::Capabilities, CAPS), (Query::Catalog, CATALOG)] {
        assert_eq!(error(&query, bytes).kind, ErrorKind::ExitMismatch);
    }
}

#[test]
fn invalid_bytes_and_json_are_distinct_bounded_failures() {
    // HC-080/156/196, document 04 §2 L33.
    for query in [
        Query::Capabilities,
        Query::Catalog,
        Query::KbStatus,
        search_query(),
        get_query(),
    ] {
        for bytes in [&b""[..], &b" \t\r\n"[..]] {
            assert_eq!(error(&query, bytes).kind, ErrorKind::EmptyStdout);
        }
        assert!(matches!(
            error(&query, b"\xff").kind,
            ErrorKind::InvalidUtf8 { valid_up_to: 0 }
        ));
        for bytes in [
            b"{} {}".as_slice(),
            b"{",
            b"not-json",
            b"{} trailing",
            b"\xef\xbb\xbf{}",
        ] {
            assert!(matches!(
                error(&query, bytes).kind,
                ErrorKind::InvalidJson { .. }
            ));
        }
        for bytes in [b"[]".as_slice(), b"1", b"true", b"\"fake\""] {
            assert!(matches!(
                error(&query, bytes).kind,
                ErrorKind::Shape {
                    problem: ShapeProblem::ExpectedObject,
                    ..
                }
            ));
        }
    }
    let stderr = vec![0xff; 900];
    let error = Query::Catalog
        .decode(&output(b"", None, &stderr))
        .unwrap_err();
    let excerpt = error.diagnostics.stderr.unwrap();
    assert_eq!(excerpt.bytes, vec![0xff; 512]);
    assert!(excerpt.truncated);
    assert_eq!(error.diagnostics.exit, Some(Exit { code: None }));
}

#[test]
fn schema_version_requires_exact_integer_one() {
    // HC-200: other values, including string/float one, are UnknownSchema.
    for query in [Query::KbStatus, search_query(), get_query()] {
        for version in ["2", "-1", "0", "1.0", "1e0", "\"1\"", "true", "{}", "[]"] {
            let bytes = format!(r#"{{"schema_version":{version},"ok":true,"data":{{}}}}"#);
            let ErrorKind::UnknownSchema { excerpt } = error(&query, bytes.as_bytes()).kind else {
                panic!()
            };
            assert_eq!(excerpt.bytes, version.as_bytes());
        }
        for (bytes, expected) in [
            (r#"{"ok":true,"data":{}}"#, ShapeProblem::Missing),
            (
                r#"{"schema_version":null,"ok":true,"data":{}}"#,
                ShapeProblem::Null,
            ),
        ] {
            let ErrorKind::Shape { path, problem, .. } = error(&query, bytes.as_bytes()).kind
            else {
                panic!()
            };
            assert_eq!(path, "$.schema_version");
            assert_eq!(problem, expected);
        }
    }
}

#[test]
fn field_shapes_enforce_required_optional_null_and_exclusivity() {
    // HC-196/197/198/199/200/202/203. Literal negative fixtures, no wire serializer.
    let cases = [
        (
            Query::Capabilities,
            r#"{"features":{}}"#,
            "$.schema",
            ShapeProblem::Missing,
        ),
        (
            Query::Capabilities,
            r#"{"schema":null,"features":{}}"#,
            "$.schema",
            ShapeProblem::Null,
        ),
        (
            Query::Capabilities,
            r#"{"schema":1}"#,
            "$.features",
            ShapeProblem::Missing,
        ),
        (
            Query::Capabilities,
            r#"{"schema":1,"features":[]}"#,
            "$.features",
            ShapeProblem::ExpectedObject,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"commands":[]}"#,
            "$.tool",
            ShapeProblem::Missing,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":null,"commands":[]}"#,
            "$.tool",
            ShapeProblem::Null,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1}"#,
            "$.commands",
            ShapeProblem::Missing,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":{}}"#,
            "$.commands",
            ShapeProblem::ExpectedArray,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[7]}"#,
            "$.commands[0]",
            ShapeProblem::ExpectedObject,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":false}]}"#,
            "$.commands[0].name",
            ShapeProblem::ExpectedString,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"","allowed_keys":[1]}]}"#,
            "$.commands[0].allowed_keys[0]",
            ShapeProblem::ExpectedString,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"","lifecycle":null}]}"#,
            "$.commands[0].lifecycle",
            ShapeProblem::Null,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"","lifecycle":{"role":null}}]}"#,
            "$.commands[0].lifecycle.role",
            ShapeProblem::Null,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"","effect":false}]}"#,
            "$.commands[0].effect",
            ShapeProblem::ExpectedString,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"data":{}}"#,
            "$.ok",
            ShapeProblem::Missing,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":"true","data":{}}"#,
            "$.ok",
            ShapeProblem::ExpectedBoolean,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":true}"#,
            "$.data",
            ShapeProblem::Missing,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":true,"data":null}"#,
            "$.data",
            ShapeProblem::Null,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":true,"data":{},"error":null}"#,
            "$.error",
            ShapeProblem::ForbiddenField,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":false,"error":{},"data":null}"#,
            "$.data",
            ShapeProblem::ForbiddenField,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":false}"#,
            "$.error",
            ShapeProblem::Missing,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":false,"error":"fake"}"#,
            "$.error",
            ShapeProblem::ExpectedObject,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":false,"error":{"message":"fake"}}"#,
            "$.error.code",
            ShapeProblem::Missing,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":false,"error":{"code":4,"message":"fake"}}"#,
            "$.error.code",
            ShapeProblem::ExpectedString,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":false,"error":{"code":"fake"}}"#,
            "$.error.message",
            ShapeProblem::Missing,
        ),
        (
            search_query(),
            r#"{"schema_version":1,"ok":true,"data":[]}"#,
            "$.data",
            ShapeProblem::ExpectedObject,
        ),
        (
            search_query(),
            r#"{"schema_version":1,"ok":true,"data":{}}"#,
            "$.data.results",
            ShapeProblem::Missing,
        ),
        (
            search_query(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[{}]}}"#,
            "$.data.results[0].id",
            ShapeProblem::Missing,
        ),
        (
            search_query(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[{"id":"fake","snippet":null}]}}"#,
            "$.data.results[0].snippet",
            ShapeProblem::Null,
        ),
        (
            get_query(),
            r#"{"schema_version":1,"ok":true,"data":{}}"#,
            "$.data.body",
            ShapeProblem::Missing,
        ),
        (
            get_query(),
            r#"{"schema_version":1,"ok":true,"data":{"body":false}}"#,
            "$.data.body",
            ShapeProblem::ExpectedString,
        ),
        (
            get_query(),
            r#"{"schema_version":1,"ok":true,"data":{"body":"","id":null}}"#,
            "$.data.id",
            ShapeProblem::Null,
        ),
        (
            get_query(),
            r#"{"schema_version":1,"ok":true,"data":{"body":"","sources":[false]}}"#,
            "$.data.sources[0]",
            ShapeProblem::ExpectedString,
        ),
        (
            get_query(),
            r#"{"schema_version":1,"ok":true,"data":{"body":"","next_part":null}}"#,
            "$.data.next_part",
            ShapeProblem::Null,
        ),
        (
            get_query(),
            r#"{"schema_version":1,"ok":true,"data":{"body":"","next_offset":null}}"#,
            "$.data.next_offset",
            ShapeProblem::Null,
        ),
    ];
    for (query, bytes, expected_path, expected_problem) in cases {
        let ErrorKind::Shape { path, problem, .. } = error(&query, bytes.as_bytes()).kind else {
            panic!("{bytes}")
        };
        assert_eq!(path, expected_path, "{bytes}");
        assert_eq!(problem, expected_problem, "{bytes}");
    }
    let Reply::Catalog(catalog) = decode(&Query::Catalog, br#"{"schema":false,"tool":[],"commands":[{"name":"","lifecycle":{},"future":null}],"future":null}"#) else { panic!() };
    assert_eq!(catalog.commands()[0].name, "");
    assert_eq!(
        catalog.commands()[0].lifecycle.role.status(),
        KnowledgeStatus::NotProvided
    );
    // Empty list is supplied success, unlike failed or absent catalog.
    let Reply::Catalog(empty) = decode(&Query::Catalog, br#"{"schema":1,"tool":1,"commands":[]}"#)
    else {
        panic!()
    };
    assert!(empty.commands().is_empty());
}

#[test]
fn all_response_contract_lists_include_route_shape_and_unverified_status() {
    // Independent expected table: assumed-query-shapes §3.3 + HC-102 route.
    let cases = [
        (
            Query::Capabilities,
            CAPS,
            vec![
                "HC-004", "HC-102", "HC-155", "HC-156", "HC-157", "HC-196", "HC-197", "HC-204",
            ],
        ),
        (
            Query::Catalog,
            CATALOG,
            vec![
                "HC-004", "HC-075", "HC-102", "HC-155", "HC-159", "HC-196", "HC-198", "HC-199",
                "HC-204",
            ],
        ),
        (
            Query::KbStatus,
            STATUS,
            vec![
                "HC-004", "HC-076", "HC-102", "HC-155", "HC-161", "HC-196", "HC-200", "HC-201",
                "HC-204",
            ],
        ),
        (
            search_query(),
            SEARCH,
            vec![
                "HC-004", "HC-076", "HC-102", "HC-155", "HC-161", "HC-196", "HC-200", "HC-202",
                "HC-204",
            ],
        ),
        (
            get_query(),
            COMPLETE,
            vec![
                "HC-004", "HC-076", "HC-102", "HC-155", "HC-011", "HC-161", "HC-196", "HC-200",
                "HC-203", "HC-204",
            ],
        ),
    ];
    for (query, bytes, expected) in cases {
        assert_eq!(
            query
                .contracts()
                .iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            expected
        );
        for row in query.contracts() {
            let status = if ["HC-004", "HC-075", "HC-076", "HC-102", "HC-011"].contains(&row.id) {
                ContractStatus::DocumentedUnverified
            } else {
                ContractStatus::AssumedUnverified
            };
            assert_eq!(row.status, status);
        }
        assert_eq!(
            evidence_ids(reply_evidence(&decode(&query, bytes))),
            expected
        );
    }
}
