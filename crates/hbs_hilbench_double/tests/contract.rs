// 대역 상대 계약 시험, 문서 명시와 P11 제안 포함. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).
// Expectations are transcribed from HC rows, interface 7, and the double README.
// No client fixtures, wire internals, or response-generation code are imported.
#![allow(clippy::expect_used)]

#[path = "support/bounded.rs"]
mod bounded;
#[path = "support/directory.rs"]
mod directory;

use hbs_catalog::{
    Command, CommandKind, CommandRole, Coverage, Evidence, EvidenceKind, Knowledge,
    KnowledgeStatus, Lookup, NameSource, WaitBehavior,
};
use hbs_hilbench::{
    Contract, ContractStatus, Error, ErrorKind, KbId, KnowledgeSnapshot, Query, Reply, Request,
    SearchCoverage, ShapeProblem, Surrogate,
};
use std::fs;
use std::path::PathBuf;

struct Double {
    directory: PathBuf,
    cwd: PathBuf,
    executable: PathBuf,
}

impl Double {
    fn new(scenario: &str) -> Self {
        let directory = directory::new("계약 시험");
        let cwd = directory.join("작업 폴더");
        fs::create_dir_all(&cwd).expect("create only the isolated target directory");
        let stem = if scenario == "normal" {
            "hbs_hilbench_double".to_owned()
        } else {
            format!("hbs_hilbench_double-{scenario}")
        };
        let executable = directory
            .join(stem)
            .with_extension(std::env::consts::EXE_EXTENSION);
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &executable)
            .expect("copy only the built double");
        Self {
            directory,
            cwd,
            executable,
        }
    }

    fn execute(&self, query: Query) -> Result<Reply, Error> {
        self.execute_path(self.executable.clone(), query)
    }

    fn execute_path(&self, executable: PathBuf, query: Query) -> Result<Reply, Error> {
        // Interface 7 §2 and T024 decision 2: one Request, consumed by one execute.
        // KbGet carries only an id: there is no continuation request here.
        let request = Request::new(Some(executable.clone()), self.cwd.clone(), query)
            .expect("explicit executable and cwd");
        assert_eq!(request.launch_spec().executable, executable);
        assert_eq!(request.launch_spec().cwd, self.cwd);
        // Public policy type belongs to RPC; do not add an unapproved dependency.
        assert_eq!(
            format!("{:?}", request.launch_spec().termination),
            "Cooperative"
        );
        bounded::block_on(request.execute())
    }
}

impl Drop for Double {
    fn drop(&mut self) {
        // Constructed solely beneath this worktree's target, never a supplied path.
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.directory).expect("remove own completed test directory");
        }
    }
}

fn queries() -> [Query; 5] {
    // HC-004; document 04 §1 L10-L14, interface 7 §3, README "지정과 호출".
    [
        Query::Capabilities,
        Query::Catalog,
        Query::KbStatus,
        Query::KbSearch {
            query: "CAN 수신 확인".into(),
            kind: "command".into(),
            top_k: "5".into(),
        },
        Query::KbGet {
            id: KbId::supplied("cmd:ExpectCanRx"),
        },
    ]
}

// Interface 7 §5 lists both the exact order and statuses. These expectations
// are independent of Query::contracts and are also used for each supplied value.
const CONTRACTS: [&[&str]; 5] = [
    &[
        "HC-004", "HC-102", "HC-155", "HC-156", "HC-157", "HC-196", "HC-197", "HC-204",
    ],
    &[
        "HC-004", "HC-075", "HC-102", "HC-155", "HC-159", "HC-196", "HC-198", "HC-199", "HC-204",
    ],
    &[
        "HC-004", "HC-076", "HC-102", "HC-155", "HC-161", "HC-196", "HC-200", "HC-201", "HC-204",
    ],
    &[
        "HC-004", "HC-076", "HC-102", "HC-155", "HC-161", "HC-196", "HC-200", "HC-202", "HC-204",
    ],
    &[
        "HC-004", "HC-076", "HC-102", "HC-155", "HC-011", "HC-161", "HC-196", "HC-200", "HC-203",
        "HC-204",
    ],
];

fn assert_contracts(contracts: &[Contract], index: usize) {
    assert_eq!(
        contracts.iter().map(|c| c.id).collect::<Vec<_>>(),
        CONTRACTS[index]
    );
    for contract in contracts {
        let expected = if ["HC-004", "HC-075", "HC-076", "HC-102", "HC-011"].contains(&contract.id)
        {
            ContractStatus::DocumentedUnverified
        } else {
            ContractStatus::AssumedUnverified
        };
        assert_eq!(contract.status, expected, "{}", contract.id);
    }
}

fn assert_evidence(evidence: &Evidence, index: usize) {
    let Evidence::Unverified(basis) = evidence else {
        panic!("assumed-contract §17: even documented values remain unverified");
    };
    assert_eq!(
        basis.contracts().map(|id| id.as_str()).collect::<Vec<_>>(),
        CONTRACTS[index]
    );
}

fn absent<T: std::fmt::Debug>(knowledge: &Knowledge<T>) {
    assert!(matches!(knowledge, Knowledge::NotProvided), "{knowledge:?}");
    assert_eq!(knowledge.status(), KnowledgeStatus::NotProvided);
    assert!(knowledge.value().is_none());
    assert!(knowledge.evidence().is_none());
}

fn supplied<T>(knowledge: &Knowledge<T>, index: usize) -> &T {
    assert_eq!(knowledge.status(), KnowledgeStatus::Unverified);
    assert_evidence(knowledge.evidence().expect("provided evidence"), index);
    knowledge.value().expect("provided value, possibly empty")
}

fn optional_string(actual: &Knowledge<String>, expected: Option<&str>) {
    match expected {
        Some(value) => assert_eq!(supplied(actual, 1), value),
        None => absent(actual),
    }
}

fn optional_list(actual: &Knowledge<Vec<String>>, expected: Option<&[&str]>) {
    match expected {
        Some(values) => assert_eq!(supplied(actual, 1), values),
        None => absent(actual),
    }
}

fn assert_commands(commands: &[Command], empty: bool) {
    // HC-196 ③/⑥, HC-198/199, interface 7 §3/5; README "정상 fixture의 고정 값".
    let names = [
        "Wait",
        "WaitTime",
        "ExpectCanRx",
        "SendCanMsgOnce",
        "SetContextValue",
    ];
    if empty {
        assert!(commands.is_empty());
        return;
    }
    assert_eq!(
        commands.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
        names
    );
    for (position, command) in commands.iter().enumerate() {
        assert_evidence(&command.name_evidence, 1);
        let (aliases, params): (Option<&[&str]>, Option<&[&str]>) = match position {
            0 => (
                Some(&["WaitTime", "WaitTime"]),
                Some(&["waitTime", "waitTime"]),
            ),
            1 => (Some(&[]), Some(&[])),
            _ => (None, None),
        };
        optional_list(&command.aliases, aliases);
        optional_list(&command.allowed_params, params);
        let (role, family, context, effect) = match position {
            0 => (
                Some("placeholder-start"),
                Some("placeholder-family"),
                Some("placeholder-context"),
                Some("placeholder-effect"),
            ),
            1 => (Some(""), Some(""), None, Some("")),
            3 => (None, None, Some(""), None),
            _ => (None, None, None, None),
        };
        optional_string(&command.lifecycle.role, role);
        optional_string(&command.lifecycle.family, family);
        optional_string(&command.lifecycle.context_param, context);
        optional_string(&command.effect, effect);
        // HC-154/190/199, interface 7 §3: no inference from names or lifecycle.
        absent(&command.kind);
        absent(&command.wait_behavior);
        absent(&command.roles);
        absent(&command.evidence_kind);
        absent(&command.kb_cards);
    }
}

// HC-196 ⑦, interface 7 §3, README duplicate-opaque: byte-exact opaque token.
const OPAQUE_DUPLICATE: &str = r#"{"placeholder-key":1, "placeholder-key":2}"#;

fn assert_value(scenario: &str, index: usize, reply: &Reply) {
    // README "응답 표와 출처" / "정상 fixture의 고정 값" fixes invented fixture contents.
    match (index, reply) {
        (0, Reply::Capabilities(value)) => {
            assert_evidence(&value.evidence, index);
            assert_eq!(
                value.surrogate,
                Surrogate::Declared {
                    scenario: scenario.into()
                }
            );
            assert_eq!(
                value.schema.as_str(),
                r#""placeholder-capabilities-schema""#
            );
            assert_eq!(value.features.len(), 1);
            assert_eq!(
                value.features["placeholder-feature"].as_str(),
                r#"{"placeholder-value":"placeholder-supported"}"#
            );
        }
        (1, Reply::Catalog(value)) => {
            assert_evidence(&value.evidence, index);
            let (schema, tool) = if scenario == "duplicate-opaque" {
                (OPAQUE_DUPLICATE, OPAQUE_DUPLICATE)
            } else {
                (r#""placeholder-catalog-schema""#, r#""placeholder-tool""#)
            };
            assert_eq!(value.schema.as_str().as_bytes(), schema.as_bytes());
            assert_eq!(value.tool.as_str().as_bytes(), tool.as_bytes());
            assert_commands(value.commands(), scenario == "empty-lists");
        }
        (2, Reply::KbStatus(value)) => {
            assert_evidence(&value.evidence, index);
            let expected = if scenario == "duplicate-opaque" {
                OPAQUE_DUPLICATE
            } else {
                r#""placeholder-kb-status""#
            };
            assert_eq!(value.data.as_str().as_bytes(), expected.as_bytes());
        }
        (3, Reply::KbSearch(value)) => {
            assert_evidence(&value.evidence, index);
            // HC-202: duplicate ids and snippet order survive; empty is not complete.
            assert_eq!(value.coverage, SearchCoverage::MoreUnknown);
            assert_eq!(value.requested_top_k, "5");
            let expected = if scenario == "empty-lists" {
                vec![]
            } else {
                vec![
                    ("cmd:ExpectCanRx", "placeholder-snippet-first"),
                    ("cmd:ExpectCanRx", "placeholder-snippet-second"),
                ]
            };
            assert_eq!(
                value
                    .results
                    .iter()
                    .map(|r| (r.id.as_str(), r.snippet.as_str()))
                    .collect::<Vec<_>>(),
                expected
            );
        }
        (4, Reply::KbGet(value)) => {
            assert_evidence(&value.evidence, index);
            assert_eq!(supplied(&value.card.id, index), "cmd:ExpectCanRx");
            assert_eq!(value.card.body, "placeholder 본문\nplaceholder-only");
            assert_eq!(
                supplied(&value.card.sources, index),
                &["placeholder-source:1"]
            );
            // HC-161/203, interface 7 §3/8: presence means partial, no continuation call.
            let (coverage, part, offset) = match scenario {
                "next-part" => (Coverage::Partial, Some(r#""placeholder-part""#), None),
                "next-offset" => (Coverage::Partial, None, Some("7")),
                _ => (Coverage::Complete, None, None),
            };
            assert_eq!(*supplied(&value.card.coverage, index), coverage);
            assert_eq!(
                value.continuation.next_part.as_ref().map(|r| r.as_str()),
                part
            );
            assert_eq!(
                value.continuation.next_offset.as_ref().map(|r| r.as_str()),
                offset
            );
        }
        _ => panic!("wrong reply for query {index}: {reply:?}"),
    }
}

#[derive(Clone, Copy, Debug)]
enum Expected {
    Value,
    Empty,
    Utf8,
    Json,
    Schema,
    Envelope,
    MissingName,
    NullAliases,
    NullSources,
    ExitMismatch,
    MissingSchema,
    FeaturesArray,
    DuplicateTop,
    DuplicateCommand,
}

use Expected::*;

// Each row: capabilities, catalog, status, search, get. Independent expected
// outcomes from the cited HC row, interface 7 §3/4, and README "시나리오".
const MATRIX: &[(&str, [Expected; 5])] = &[
    ("normal", [Value; 5]),                                       // HC-197..203
    ("empty-output", [Empty; 5]),                                 // HC-080
    ("non-utf8", [Value, Utf8, Value, Value, Value]),             // HC-156
    ("two-json", [Json, Value, Value, Value, Value]),             // HC-156
    ("schema-2", [Value, Value, Schema, Schema, Schema]),         // HC-200
    ("schema-string", [Value, Value, Schema, Schema, Schema]),    // HC-200
    ("error-zero", [Value, Value, Envelope, Envelope, Envelope]), // HC-200/204
    (
        "error-nonzero",
        [Value, Value, Envelope, Envelope, Envelope],
    ), // HC-200/204
    ("missing-name", [Value, MissingName, Value, Value, Value]),  // HC-199
    (
        "null-values",
        [Value, NullAliases, Value, Value, NullSources],
    ), // HC-196 ④
    ("extra-keys", [Value; 5]),                                   // HC-196 ⑤
    ("next-offset", [Value; 5]),                                  // HC-203
    ("next-part", [Value; 5]),                                    // HC-203
    ("exit-mismatch", [Value, ExitMismatch, Value, Value, Value]), // HC-204
    (
        "capabilities-envelope",
        [MissingSchema, Value, Value, Value, Value],
    ), // HC-197
    (
        "features-array",
        [FeaturesArray, Value, Value, Value, Value],
    ), // HC-197
    ("empty-lists", [Value; 5]),                                  // HC-196 ③, HC-198/202
    (
        "duplicate-top",
        [Value, Value, DuplicateTop, DuplicateTop, DuplicateTop],
    ), // HC-196 ⑦
    (
        "duplicate-command",
        [Value, DuplicateCommand, Value, Value, Value],
    ), // HC-196 ⑦
    ("duplicate-opaque", [Value; 5]),                             // HC-196 ⑦ opaque exception
];

fn assert_shape(error: &Error, expected_path: &str, expected_problem: ShapeProblem, raw: &str) {
    let ErrorKind::Shape {
        path,
        problem,
        excerpt,
    } = &error.kind
    else {
        panic!("expected Shape, got {error:?}");
    };
    assert_eq!(path, expected_path);
    assert_eq!(*problem, expected_problem);
    assert!(
        excerpt
            .bytes
            .windows(raw.len())
            .any(|w| w == raw.as_bytes()),
        "missing {raw:?}: {excerpt:?}"
    );
}

fn assert_error(scenario: &str, index: usize, expected: Expected, error: &Error) {
    assert_contracts(error.contracts, index);
    // Interface 7 §4 / T022 decision-1: all captured failures have all three.
    let stdout = error.diagnostics.stdout.as_ref().expect("captured stdout");
    let stderr = error.diagnostics.stderr.as_ref().expect("captured stderr");
    assert!(stderr.bytes.is_empty());
    assert!(!stderr.truncated);
    let code = if scenario == "error-nonzero" || scenario == "exit-mismatch" {
        17
    } else {
        0
    };
    assert_eq!(
        error.diagnostics.exit.expect("observed exit").code,
        Some(code)
    );
    assert!(stdout.bytes.len() <= 512);
    match expected {
        Empty => {
            assert_eq!(error.kind, ErrorKind::EmptyStdout);
            assert!(stdout.bytes.is_empty());
            assert!(!stdout.truncated);
        }
        Utf8 => {
            assert_eq!(error.kind, ErrorKind::InvalidUtf8 { valid_up_to: 0 });
            assert_eq!(stdout.bytes, [0xff, 0xfe]);
            assert!(!stdout.truncated);
        }
        Json => {
            assert!(matches!(&error.kind, ErrorKind::InvalidJson { detail } if !detail.is_empty()));
            assert_eq!(stdout.bytes, b"{}\n{}\n");
            assert!(!stdout.truncated);
        }
        Schema => {
            let ErrorKind::UnknownSchema { excerpt } = &error.kind else {
                panic!("{error:?}")
            };
            assert_eq!(
                excerpt.bytes,
                if scenario == "schema-2" {
                    b"2".as_slice()
                } else {
                    br#""1""#
                }
            );
        }
        Envelope => {
            assert_eq!(
                error.kind,
                ErrorKind::Envelope {
                    code: if scenario == "error-zero" {
                        "busy"
                    } else {
                        "placeholder-error"
                    }
                    .into(),
                    message: "placeholder-error-message".into(),
                }
            );
        }
        MissingName => assert_shape(
            error,
            "$.commands[1].name",
            ShapeProblem::Missing,
            r#""aliases":[]"#,
        ),
        NullAliases => assert_shape(
            error,
            "$.commands[0].aliases",
            ShapeProblem::Null,
            r#""aliases":null"#,
        ),
        NullSources => assert_shape(error, "$.data.sources", ShapeProblem::Null, "null"),
        MissingSchema => assert_shape(
            error,
            "$.schema",
            ShapeProblem::Missing,
            r#""schema_version":1"#,
        ),
        FeaturesArray => assert_shape(error, "$.features", ShapeProblem::ExpectedObject, "[]"),
        ExitMismatch => assert_eq!(error.kind, ErrorKind::ExitMismatch),
        DuplicateTop => assert_shape(
            error,
            "$",
            ShapeProblem::DuplicateKey { key: "ok".into() },
            r#""ok":false,"\u006fk":true"#,
        ),
        DuplicateCommand => assert_shape(
            error,
            "$.commands[1]",
            ShapeProblem::DuplicateKey { key: "name".into() },
            r#""name":"WaitTime","name":"placeholder-duplicate-name""#,
        ),
        Value => panic!("expected a value, got {error:?}"),
    }
    // Require a field token from the captured JSON, without inventing a contract
    // for object key order or whitespace. Exact injected fragments are above.
    if !matches!(expected, Empty | Utf8 | Json) {
        let token = if index >= 2 || scenario == "capabilities-envelope" {
            br#""schema_version""#.as_slice()
        } else {
            br#""schema""#.as_slice()
        };
        assert!(
            stdout.bytes.windows(token.len()).any(|part| part == token),
            "{scenario}: {stdout:?}"
        );
        if stdout.truncated {
            assert_eq!(stdout.bytes.len(), 512);
        }
    }
}

#[test]
fn every_scenario_runs_all_five_queries_against_independent_contract_expectations() {
    if bounded::supervise() {
        return;
    }
    for &(scenario, expected) in MATRIX {
        let double = Double::new(scenario);
        for (index, query) in queries().into_iter().enumerate() {
            assert_contracts(query.contracts(), index);
            let result = double.execute(query);
            match expected[index] {
                Value => assert_value(
                    scenario,
                    index,
                    &result.unwrap_or_else(|error| panic!("{scenario}, query {index}: {error:?}")),
                ),
                kind => assert_error(
                    scenario,
                    index,
                    kind,
                    &result.expect_err("whole response must fail"),
                ),
            }
        }
    }
}

#[test]
fn normal_snapshot_exposes_unverified_values_absence_and_alias_collisions() {
    if bounded::supervise() {
        return;
    }
    let double = Double::new("normal");
    let Reply::Capabilities(capabilities) =
        double.execute(Query::Capabilities).expect("capabilities")
    else {
        panic!("reply kind")
    };
    let Reply::Catalog(catalog) = double.execute(Query::Catalog).expect("catalog") else {
        panic!("reply kind")
    };
    let Reply::KbStatus(status) = double.execute(Query::KbStatus).expect("status") else {
        panic!("reply kind")
    };
    let snapshot = KnowledgeSnapshot::new(capabilities, catalog, status).expect("snapshot");
    let catalog = snapshot.catalog();
    assert_commands(catalog.commands(), false);
    // HC-158/197/198/201, interface 7 §2: schema/tool/status are not versions.
    absent(&catalog.versions().runner);
    absent(&catalog.versions().catalog);
    absent(&catalog.versions().kb);
    assert_evidence(snapshot.catalog_evidence(), 1);
    assert_eq!(
        snapshot.catalog_schema().as_str(),
        r#""placeholder-catalog-schema""#
    );
    assert_eq!(snapshot.catalog_tool().as_str(), r#""placeholder-tool""#);
    assert_eq!(
        snapshot.kb_status().data.as_str(),
        r#""placeholder-kb-status""#
    );
    assert_eq!(
        snapshot.capabilities().surrogate,
        Surrogate::Declared {
            scenario: "normal".into()
        }
    );
    // Interface 5 §3: exact lookup retains every colliding record and alias.
    for name in ["Wait", "ExpectCanRx", "SendCanMsgOnce", "SetContextValue"] {
        let Lookup::Unique(found) = catalog.lookup(name) else {
            panic!("unique {name}")
        };
        assert_eq!(found.command.name, name);
        assert_evidence(&found.command.name_evidence, 1);
    }
    let Lookup::Ambiguous(found) = catalog.lookup("WaitTime") else {
        panic!("name and alias collision")
    };
    assert_eq!(
        found
            .iter()
            .map(|m| m.command.name.as_str())
            .collect::<Vec<_>>(),
        ["Wait", "WaitTime"]
    );
    assert_eq!(found[0].names.len(), 2);
    assert_eq!(found[0].names[0].source, NameSource::Alias(0));
    assert_eq!(found[0].names[1].source, NameSource::Alias(1));
    assert_eq!(found[1].names[0].source, NameSource::Name);
    for matched in &found {
        for name in &matched.names {
            assert_eq!(name.spelling, "WaitTime");
            assert_evidence(name.evidence, 1);
        }
    }
}

#[test]
fn classified_snapshot_supplies_only_fake_p11_semantics_and_other_queries_stay_normal() {
    if bounded::supervise() {
        return;
    }
    let double = Double::new("classified");
    let Reply::Capabilities(capabilities) = double.execute(Query::Capabilities).expect("caps")
    else {
        panic!()
    };
    assert_eq!(
        capabilities.surrogate,
        Surrogate::Declared {
            scenario: "classified".into()
        }
    );
    assert_eq!(
        capabilities.features["command_classification"].as_str(),
        r#"{"schema":1}"#
    );
    let Reply::Catalog(catalog) = double.execute(Query::Catalog).expect("catalog") else {
        panic!()
    };
    for command in catalog.commands() {
        absent(&command.kind);
        absent(&command.wait_behavior);
        absent(&command.roles);
        absent(&command.evidence_kind);
    }
    let Reply::KbStatus(status) = double.execute(Query::KbStatus).expect("status") else {
        panic!()
    };
    let normal = Double::new("normal");
    assert_eq!(
        Reply::KbStatus(status.clone()),
        normal.execute(Query::KbStatus).expect("normal status")
    );
    for query in queries().into_iter().skip(3) {
        assert_eq!(
            double.execute(query.clone()).expect("classified KB"),
            normal.execute(query).expect("normal KB")
        );
    }
    let snapshot = KnowledgeSnapshot::new(capabilities, catalog, status).expect("P11 snapshot");
    // Expected values are hand-transcribed from HC-227~230 and README's fake set.
    let expected = [
        (
            "FakePulse",
            Some(CommandKind::Action),
            None,
            Some(vec![]),
            None,
        ),
        (
            "FakeReceive",
            Some(CommandKind::Expect),
            None,
            Some(vec![]),
            Some(EvidenceKind::ReceptionWindow),
        ),
        (
            "FakeCapture",
            Some(CommandKind::Expect),
            None,
            Some(vec![]),
            Some(EvidenceKind::StateCapture),
        ),
        (
            "FakeStored",
            Some(CommandKind::Expect),
            None,
            Some(vec![]),
            Some(EvidenceKind::StoredResult),
        ),
        (
            "FakeDirect",
            Some(CommandKind::Wait),
            Some(WaitBehavior::Direct),
            Some(vec![]),
            None,
        ),
        (
            "FakeConditional",
            Some(CommandKind::Action),
            Some(WaitBehavior::Conditional {
                timeout_param: "timeout".into(),
            }),
            Some(vec![]),
            None,
        ),
        (
            "FakeStart",
            Some(CommandKind::Action),
            None,
            Some(vec![
                CommandRole::ResourceStart,
                CommandRole::ContextDefinition,
            ]),
            None,
        ),
        (
            "FakeStop",
            Some(CommandKind::Action),
            None,
            Some(vec![
                CommandRole::ResourceStop,
                CommandRole::ContextReference,
            ]),
            None,
        ),
        ("FakeUnclassified", None, None, None, None),
    ];
    assert_eq!(snapshot.catalog().commands().len(), expected.len());
    for (command, (name, kind, wait, roles, evidence)) in
        snapshot.catalog().commands().iter().zip(expected)
    {
        assert_eq!(command.name, name);
        assert_p11(&command.kind, kind, "HC-227");
        assert_p11(&command.wait_behavior, wait, "HC-228");
        assert_p11(&command.roles, roles, "HC-229");
        assert_p11(&command.evidence_kind, evidence, "HC-230");
    }
    // Only correspondence/fixture shape is checked here, never hbs_plan outputs.
    let csv = include_str!("../fixtures/classified.csv");
    let mut lines = csv.lines();
    assert_eq!(
        lines.next(),
        Some("TC#,Sequence,Command,Params,WindowTime,Description")
    );
    let mut rows = 0;
    let mut preceding_comment = false;
    for line in lines {
        if line.starts_with('#') {
            assert!(line.contains("문서 03 §"));
            preceding_comment = true;
        } else {
            assert!(preceding_comment);
            let fields: Vec<_> = line.split(',').collect();
            assert_eq!(fields.len(), 6);
            assert!(matches!(
                snapshot.catalog().lookup(fields[2]),
                Lookup::Unique(_)
            ));
            preceding_comment = false;
            rows += 1;
        }
    }
    assert_eq!(rows, 17);
}

fn assert_p11<T: std::fmt::Debug + PartialEq>(
    knowledge: &Knowledge<T>,
    expected: Option<T>,
    row: &str,
) {
    let Some(value) = expected else {
        absent(knowledge);
        return;
    };
    assert_eq!(knowledge.value(), Some(&value));
    assert_eq!(knowledge.status(), KnowledgeStatus::Unverified);
    let Some(Evidence::Unverified(basis)) = knowledge.evidence() else {
        panic!()
    };
    let ids: Vec<_> = basis.contracts().map(|id| id.as_str()).collect();
    assert!(ids.contains(&"HC-226"));
    assert!(ids.contains(&row));
}

#[test]
fn unknown_scenario_preserves_double_stderr_and_exit_64() {
    if bounded::supervise() {
        return;
    }
    // README "지원하지 않는 요청과 오류", interface 7 §4: empty comes before exit.
    let double = Double::new("placeholder-unknown");
    let error = double
        .execute(Query::Capabilities)
        .expect_err("double rejects its own name");
    assert_eq!(error.kind, ErrorKind::EmptyStdout);
    assert_contracts(error.contracts, 0);
    let stdout = error.diagnostics.stdout.expect("captured stdout");
    assert!(stdout.bytes.is_empty());
    assert!(!stdout.truncated);
    assert_eq!(
        error.diagnostics.exit.expect("observed exit").code,
        Some(64)
    );
    let stderr = error.diagnostics.stderr.expect("captured stderr");
    let text = std::str::from_utf8(&stderr.bytes).expect("double UTF-8 diagnostic");
    assert!(text.starts_with("hbs_hilbench_double: unknown executable name: "));
    assert!(text.contains("hbs_hilbench_double-placeholder-unknown"));
    assert!(!stderr.truncated);
}

#[test]
fn invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics() {
    if bounded::supervise() {
        return;
    }
    let double = Double::new("normal");
    let shim = double.directory.join("hbs_hilbench_double.cmd");
    // Existing file ensures this tests ScriptShim, not a missing path.
    fs::write(&shim, b"@exit /b 99\r\n").expect("fake shim that must never execute");
    for (path, kind) in [
        (
            double.directory.join("placeholder-missing.exe"),
            "MissingExecutable",
        ),
        (
            PathBuf::from("hbs_hilbench_double.exe"),
            "RelativeExecutable",
        ),
        (shim, "ScriptShim"),
    ] {
        // Interface 7 §2/4 and T022 decision-1. Source kind is inspected without
        // interpreting diagnostic prose or importing an unapproved RPC dependency.
        let error = double
            .execute_path(path.clone(), Query::Catalog)
            .expect_err("pre-launch refusal");
        assert_contracts(error.contracts, 1);
        let ErrorKind::Execution(source) = error.kind else {
            panic!("execution error")
        };
        assert_eq!(format!("{:?}", source.kind), kind);
        assert_eq!(source.path.as_ref(), Some(&path));
        assert!(error.diagnostics.stdout.is_none());
        assert!(error.diagnostics.stderr.is_none());
        assert!(error.diagnostics.exit.is_none());
    }
}
