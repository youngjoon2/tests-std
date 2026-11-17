// 대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).
// Independent expectations: HC-215..224, interface 7 sections 10/11, double README.
#![allow(clippy::expect_used)]
#[path = "support/bounded.rs"]
mod bounded;
#[path = "support/directory.rs"]
mod directory;
#[path = "support/raw.rs"]
mod raw;
use bounded::block_on;
use futures::{Future, Stream, StreamExt, future::poll_fn};
use hbs_hilbench::*;
use serde_json::{Value, json};
use std::{
    fmt::Debug,
    fs,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    task::Poll,
};

const JOB: &str = "placeholder-job-id";
static LAUNCHES: AtomicUsize = AtomicUsize::new(0);
// README original 27 plus nine outcome branches (decision 6) and summary schema (decision 8).
const SCENARIOS: &[&str] = &[
    "normal",
    "job-busy",
    "job-start-exit",
    "job-start-silent",
    "job-start-no-id",
    "job-start-duplicate-envelope",
    "job-start-duplicate-result",
    "job-start-rpc-error",
    "job-start-tool-error-text",
    "job-reconnect",
    "job-reporting",
    "job-no-location",
    "job-cancel-passed",
    "job-cancel-exit",
    "job-empty-tc",
    "job-report-incomplete",
    "job-summary-not-found",
    "job-summary-empty",
    "job-unknown-status",
    "job-unknown-error",
    "job-unknown-job",
    "job-not-found",
    "job-access-denied",
    "job-id-mismatch",
    "job-exit-code",
    "job-no-tools",
    "job-no-start",
    "job-extra-required",
    "job-start-tool-error-envelope",
    "job-start-tool-error-success",
    "job-get-exit",
    "job-cancel-rpc-error",
    "job-summary-exit",
    "job-cancel-rejected",
    "job-get-error",
    "job-terminal-error",
    "job-queued",
    "job-summary-no-id",
];

struct Double {
    directory: PathBuf,
    executable: PathBuf,
    workspace: PathBuf,
    script: PathBuf,
}
impl Double {
    fn new(scenario: &str) -> Self {
        let directory = directory::new("실행 계약 시험");
        let workspace = directory.join("가짜 작업 폴더");
        fs::create_dir(&workspace).expect("own workspace");
        let executable = directory.join(format!("hbs_hilbench_double-{scenario}.exe"));
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &executable)
            .expect("built double copy");
        let script = workspace.join("가짜 실행 파일.csv");
        fs::write(
            &script,
            b"TC#,Sequence,Command,Params,WindowTime,Description\n",
        )
        .expect("fake CSV");
        Self {
            directory,
            executable,
            workspace,
            script,
        }
    }
    fn request(&self) -> SessionRequest {
        LAUNCHES.fetch_add(1, Ordering::Relaxed);
        let request = SessionRequest::new(Some(self.executable.clone()), self.workspace.clone())
            .expect("request");
        let spec = request.launch_spec();
        // HC-005/210/212, interface 7 section 9.1: exact argv, own CWD, no forced termination.
        assert_eq!(spec.cwd, self.workspace);
        assert_eq!(spec.executable, self.executable);
        assert_eq!(
            spec.args,
            [
                "mcp".into(),
                "serve".into(),
                "--workspace".into(),
                self.workspace.clone().into_os_string()
            ]
        );
        assert_eq!(format!("{:?}", spec.termination), "Cooperative");
        request
    }
    fn input(&self, options: bool) -> MockRun {
        MockRun {
            script: self.script.clone(),
            bench_config: options.then(|| self.workspace.join("가짜 설정.yaml")),
            elf_path: options.then(|| self.workspace.join("가짜 이미지.elf")),
            report: options.then(|| "placeholder-report".into()),
        }
    }
}
impl Drop for Double {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.directory).expect("remove successful owned fixture");
        }
    }
}

async fn drive<S, F>(events: &mut S, future: F, journal: &mut Vec<String>) -> F::Output
where
    S: Stream + Unpin,
    S::Item: Debug,
    F: Future,
{
    futures::pin_mut!(future);
    poll_fn(|cx| {
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(cx) {
                return Poll::Ready(value);
            }
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(event)) => journal.push(format!("{event:?}")),
                Poll::Ready(None) | Poll::Pending => return Poll::Pending,
            }
        }
    })
    .await
}

fn summary_contracts(contracts: &[Contract]) {
    // Interface 7 section 11.5: exact additions to the documented job basis.
    for id in [
        "HC-091", "HC-112", "HC-113", "HC-120", "HC-121", "HC-215", "HC-216", "HC-223", "HC-224",
    ] {
        assert!(contracts.iter().any(|c| c.id == id), "missing {id}");
    }
    assert!(contracts.iter().all(|c| matches!(
        c.status,
        ContractStatus::DocumentedUnverified | ContractStatus::AssumedUnverified
    )));
}

fn record(call: &JobRecord, double: &Double, feature: Feature, arguments: Value) {
    assert_eq!(call.workspace, double.workspace);
    assert_eq!(call.protocol_version, "2025-11-25");
    assert_eq!(call.feature, feature);
    assert_eq!(
        serde_json::from_str::<Value>(call.arguments.as_str()).expect("arguments JSON"),
        arguments
    );
    let name = match feature {
        Feature::Start => "hilbench_start_run",
        Feature::Get => "hilbench_get_job",
        Feature::Cancel => "hilbench_cancel_job",
        Feature::Summary => "hilbench_result_summary",
        _ => panic!("job record"),
    };
    assert_eq!(
        serde_json::from_str::<Value>(call.tool.as_str()).expect("descriptor")["name"],
        name
    );
}

fn start_record(response: &JobResponse<StartRecord, StartOutcome>, double: &Double, options: bool) {
    let input = double.input(options);
    assert_eq!(response.request.input, input);
    let script = double
        .script
        .to_str()
        .expect("Unicode path")
        .replace('\\', "/");
    assert_eq!(response.request.sent_script, script);
    let mut arguments = json!({"script":script,"mode":"mock"}); // HC-217: only caller-provided keys.
    if options {
        arguments["bench_config"] = input
            .bench_config
            .expect("config")
            .to_str()
            .expect("path")
            .replace('\\', "/")
            .into();
        arguments["elf_path"] = input
            .elf_path
            .expect("elf")
            .to_str()
            .expect("path")
            .replace('\\', "/")
            .into();
        arguments["report"] = "placeholder-report".into();
    }
    record(&response.request.call, double, Feature::Start, arguments);
}

fn snapshot(
    response: JobResponse<JobRecord, GetJobOutcome>,
    double: &Double,
    id: &JobId,
) -> JobSnapshot {
    record(
        &response.request,
        double,
        Feature::Get,
        json!({"job_id":id.as_str()}),
    );
    assert!(response.response.is_some(), "HC-220 original message");
    let GetJobOutcome::Snapshot(value) = response.outcome else {
        panic!("expected snapshot: {:?}", response.outcome)
    };
    assert_eq!(value.id, *id);
    let data: Value = serde_json::from_str(value.data.as_str()).expect("snapshot data");
    assert_eq!(data["job_id"], id.as_str()); // Echo proves saved ID bytes made the round trip.
    value
}

fn assert_summary(
    response: &JobResponse<SummaryRecord, SummaryOutcome>,
    double: &Double,
    observed: &JobSnapshot,
    scenario: &str,
) {
    record(
        &response.request.call,
        double,
        Feature::Summary,
        json!({"job_id":observed.id.as_str()}),
    );
    assert_eq!(response.request.observed_job, *observed);
    summary_contracts(response.contracts);
    summary_contracts(response.outcome.contracts());
    if scenario == "job-summary-exit" {
        assert!(response.response.is_none());
        assert!(
            matches!(&response.outcome, SummaryOutcome::Failed(JobFailure::Mcp(e)) if format!("{e:?}").starts_with("NoResponse("))
        );
        return;
    }
    assert!(response.response.is_some());
    if scenario == "job-summary-not-found" {
        assert!(
            matches!(&response.outcome, SummaryOutcome::NotFound(r) if r.code == "not_found" && r.message == "placeholder-job-error-message")
        );
        return;
    }
    let SummaryOutcome::Summary(summary) = &response.outcome else {
        panic!("summary: {:?}", response.outcome)
    };
    assert_eq!(summary.observed_job, *observed);
    let mut limitations = Vec::new();
    // HC-224 and README: absence stays None, empty TC count stays zero.
    if scenario == "job-summary-empty" {
        assert_eq!(summary.facts.executed_tc_count(), None);
        assert_eq!(summary.facts.reported_passed(), None);
        assert_eq!(summary.facts.reporting_complete, None);
        assert!(summary.facts.command_results.is_none());
        assert!(summary.facts.warnings.is_none());
        assert!(summary.facts.files.is_none());
        limitations.extend([
            SummaryLimitation::ExecutedTcCountNotProvided,
            SummaryLimitation::VerdictNotProvided,
            SummaryLimitation::ReportingCompletenessNotProvided,
        ]);
    } else {
        assert_eq!(summary.facts.reported_passed(), Some(true));
        assert_eq!(
            summary.facts.executed_tc_count(),
            Some(if scenario == "job-empty-tc" { 0 } else { 2 })
        );
        assert_eq!(
            summary
                .facts
                .command_results
                .as_ref()
                .expect("command results")
                .as_str(),
            r#"{"placeholder-command-result":"placeholder-only"}"#
        );
        assert_eq!(
            summary.facts.reporting_complete,
            Some(scenario != "job-report-incomplete")
        );
        assert_eq!(summary.facts.warnings, Some(vec![]));
        let cases = summary.facts.test_cases.as_ref().expect("test case array");
        assert_eq!(
            cases.iter().map(RawJson::as_str).collect::<Vec<_>>(),
            if scenario == "job-empty-tc" {
                vec![]
            } else {
                vec![r#""placeholder-tc-first""#, r#""placeholder-tc-second""#]
            }
        );
        let files = summary.facts.files.as_ref().expect("files");
        assert_eq!(files.len(), 2);
        assert_eq!(files["placeholder-result"].exists, Some(true));
        assert_eq!(
            files["placeholder-timing"].exists,
            Some(scenario != "job-report-incomplete")
        );
        if scenario == "job-empty-tc" {
            limitations.push(SummaryLimitation::NoExecutedTestCases);
        }
        if scenario == "job-report-incomplete" {
            limitations.extend([
                SummaryLimitation::ReportingIncomplete,
                SummaryLimitation::FileAbsent("placeholder-timing".into()),
            ]);
        }
    }
    if observed.status.raw != "passed" {
        limitations.push(SummaryLimitation::JobNotPassed(observed.status.clone()));
    }
    // Interface 7 section 11.4: exactly six unavailable contents, never a PASS predicate.
    let unavailable = [
        ContentKind::ResultRows,
        ContentKind::Timing,
        ContentKind::Trace,
        ContentKind::Snapshots,
        ContentKind::Blf,
        ContentKind::BatchSummary,
    ]
    .map(|kind| UnavailableContent {
        kind,
        reason: ContentUnavailableReason::NoRetrievalToolAssumed,
    });
    assert_eq!(summary.unavailable, unavailable);
    limitations.extend(unavailable.map(SummaryLimitation::ContentUnavailable));
    assert_eq!(summary.limitations, limitations);
}

fn assert_unknown(scenario: &str, response: &JobResponse<StartRecord, StartOutcome>) {
    // HC-215/218/219, interface 7 section 10.2: retain the rejecting layer.
    let StartOutcome::Unknown(failure) = &response.outcome else {
        panic!("{scenario}: {:?}", response.outcome)
    };
    match scenario {
        "job-start-exit" | "job-start-silent" => {
            assert!(response.response.is_none());
            assert!(
                matches!(failure, JobFailure::Mcp(e) if format!("{e:?}").starts_with("NoResponse("))
            );
        }
        "job-start-no-id" => assert!(
            matches!(failure, JobFailure::Invalid(ErrorKind::Shape { problem: ShapeProblem::Missing, path, .. }) if path.ends_with("job_id"))
        ),
        "job-start-duplicate-envelope" => {
            assert!(
                matches!(failure, JobFailure::Invalid(ErrorKind::Shape { problem: ShapeProblem::DuplicateKey { key }, .. }) if key == "ok")
            );
            let result: Value = serde_json::from_str(
                response
                    .response
                    .as_ref()
                    .expect("message")
                    .field("result")
                    .expect("result")
                    .get(),
            )
            .expect("carrier");
            assert_eq!(
                raw::raw_members(
                    result["content"][0]["text"].as_str().expect("envelope"),
                    "ok"
                ),
                ["false", "true"]
            );
        }
        "job-start-duplicate-result" => {
            let JobFailure::Mcp(error) = failure else {
                panic!("RPC failure")
            };
            let debug = format!("{error:?}");
            assert!(debug.starts_with("InvalidResult {"));
            assert!(debug.contains("DuplicateKey { key: \"isError\" }"));
            // Public McpError retains its response (checked below via its Debug
            // surface because this package has no direct hbs_rpc dependency).
        }
        "job-start-rpc-error" => {
            let JobFailure::Mcp(error) = failure else {
                panic!("RPC error")
            };
            let debug = format!("{error:?}");
            assert!(debug.starts_with("Rejected {"));
            assert!(debug.contains("-32000") && debug.contains("placeholder-job-start-error"));
        }
        "job-start-tool-error-text" => {
            assert!(matches!(failure, JobFailure::ToolFailure { envelope } if envelope.is_err()))
        }
        "job-start-tool-error-success" => {
            assert!(matches!(failure, JobFailure::ToolFailure { envelope } if envelope.is_ok()))
        }
        _ => panic!("unknown expectation {scenario}"),
    }
}

fn exercise(scenario: &str, options: bool, cancel_normal: bool) {
    let _ = writeln!(
        std::io::stderr(),
        "run scenario {scenario}; options={options}; cancel={cancel_normal}"
    );
    let double = Double::new(scenario);
    let (mut session, mut events) =
        block_on(double.request().connect()).expect("connect built double");
    let mut journal = Vec::new();
    macro_rules! drive {
        ($future:expr) => {
            block_on(drive(&mut events, $future, &mut journal))
        };
    }
    let ready = drive!(session.prepare()).expect("prepare");
    assert!(ready.inspect.is_ok());
    summary_contracts(ready.summary_contracts);
    let unavailable = matches!(
        scenario,
        "job-no-tools" | "job-no-start" | "job-extra-required"
    );
    assert_eq!(ready.start.is_ok(), !unavailable);
    assert_eq!(ready.get.is_ok(), scenario != "job-no-tools");
    assert_eq!(ready.cancel.is_ok(), scenario != "job-no-tools");
    assert_eq!(
        ready.summary.is_ok(),
        !matches!(scenario, "job-no-tools" | "job-summary-no-id")
    );
    if scenario == "job-summary-no-id" {
        assert!(
            matches!(&ready.summary, Err(UnavailableReason::ArgumentAbsent(key)) if key == "job_id")
        );
    }
    let mut exit_code = 0;
    let id = if unavailable {
        // HC-216: refusal before sending, remaining live calls prove stdin survives.
        let rejection = session
            .start_mock(double.input(false))
            .err()
            .expect("local start rejection");
        match (scenario, &*rejection.reason) {
            ("job-extra-required", UnavailableReason::UnsupportedRequired(keys)) => {
                assert_eq!(keys, &["placeholder-required"])
            }
            (_, UnavailableReason::ToolAbsent) => {}
            other => panic!("{other:?}"),
        }
        assert!(rejection.tool_list.is_some());
        let inspected = drive!(
            session
                .inspect(double.script.clone())
                .expect("remaining inspect")
        );
        assert!(matches!(inspected.outcome, InspectOutcome::Inspection(_)));
        JobId::from_saved(JOB.into())
    } else {
        let pending = session
            .start_mock(double.input(options))
            .expect("start allowed");
        if scenario == "job-start-silent" {
            session.close_stdin();
        }
        let response = drive!(pending);
        start_record(&response, &double, options);
        match scenario {
            "job-busy"
            | "job-unknown-error"
            | "job-access-denied"
            | "job-start-tool-error-envelope" => {
                let StartOutcome::NotStarted(rejection) = &response.outcome else {
                    panic!("refusal: {:?}", response.outcome)
                };
                let code = match scenario {
                    "job-busy" => "busy",
                    "job-unknown-error" => "placeholder-error-code",
                    "job-access-denied" => "access_denied",
                    _ => "placeholder-tool-refusal",
                };
                assert_eq!(rejection.code, code);
                assert_eq!(rejection.message, "placeholder-job-error-message");
                assert_eq!(rejection.is_busy(), scenario == "job-busy");
                assert!(response.response.is_some());
                JobId::from_saved(JOB.into())
            }
            s if s.starts_with("job-start-") => {
                assert_unknown(scenario, &response);
                if scenario == "job-start-duplicate-result" {
                    // The MCP error's public response field can be accessed by matching
                    // the inferred enum with the following transport raw-message check.
                    let debug = format!("{:?}", response.outcome);
                    let marker = "raw: ";
                    let start =
                        debug.find(marker).expect("original message in MCP failure") + marker.len();
                    let mut stream =
                        serde_json::Deserializer::from_str(&debug[start..]).into_iter::<String>();
                    let message = stream
                        .next()
                        .expect("raw string")
                        .expect("decode Debug JSON string");
                    assert_eq!(
                        raw::raw_members(raw::raw_member(&message, "result"), "isError"),
                        ["true", "false"]
                    );
                }
                JobId::from_saved(JOB.into())
            }
            _ => {
                let StartOutcome::Started(started) = response.outcome else {
                    panic!(
                        "start must pass strict argument check: {:?}",
                        response.outcome
                    )
                };
                assert_eq!(started.id.as_str(), JOB);
                assert_eq!(started.status.raw, "queued");
                assert!(started.status.is_active() && !started.status.is_terminal());
                started.id
            }
        }
    };
    if scenario == "job-start-exit" {
        exit_code = 17;
    }
    if scenario == "job-no-tools" {
        assert!(matches!(ready.get, Err(UnavailableReason::ToolAbsent)));
        assert!(matches!(ready.cancel, Err(UnavailableReason::ToolAbsent)));
        assert!(matches!(ready.summary, Err(UnavailableReason::ToolAbsent)));
        assert!(matches!(
            *session
                .get_job(id.clone())
                .err()
                .expect("get unavailable")
                .reason,
            UnavailableReason::ToolAbsent
        ));
        assert!(matches!(
            *session
                .cancel_job(id.clone())
                .err()
                .expect("cancel unavailable")
                .reason,
            UnavailableReason::ToolAbsent
        ));
    } else if !matches!(scenario, "job-start-exit" | "job-start-silent") {
        // HC-097/168: saved opaque ID, same workspace, no second start.
        if scenario == "job-reconnect" {
            let saved = id.as_str().to_owned();
            assert_eq!(drive!(session.close()).expect("close A").code, Some(0));
            journal.extend(block_on(
                events
                    .by_ref()
                    .map(|e| format!("{e:?}"))
                    .collect::<Vec<_>>(),
            ));
            drop(session);
            (session, events) = block_on(double.request().connect()).expect("reconnect B");
            drive!(session.prepare()).expect("prepare B");
            let restored = JobId::from_saved(saved);
            let first = snapshot(
                drive!(session.get_job(restored.clone()).expect("restored ID")),
                &double,
                &restored,
            );
            assert_eq!(first.status.raw, "running");
            let second = snapshot(
                drive!(session.get_job(restored.clone()).expect("restored ID")),
                &double,
                &restored,
            );
            assert_eq!(second.status.raw, "passed");
            for opaque in ["한글 공백 \"인용\"", ""] {
                let opaque = JobId::from_saved(opaque.into());
                let value = snapshot(
                    drive!(session.get_job(opaque.clone()).expect("opaque saved ID")),
                    &double,
                    &opaque,
                );
                assert_eq!(value.status.raw, "passed");
            }
        } else {
            let cancel = cancel_normal
                || scenario.starts_with("job-cancel-")
                || matches!(scenario, "job-no-start" | "job-extra-required");
            if cancel {
                let response = drive!(session.cancel_job(id.clone()).expect("cancel available"));
                record(
                    &response.request,
                    &double,
                    Feature::Cancel,
                    json!({"job_id":id.as_str()}),
                );
                match scenario {
                    // HC-222, interface 7 section 10.4: acceptance, refusal and
                    // an uncertain RPC result remain separate outcomes.
                    "job-cancel-exit" => {
                        exit_code = 17;
                        assert!(
                            matches!(&response.outcome, CancelOutcome::Unknown(JobFailure::Mcp(e)) if format!("{e:?}").starts_with("NoResponse("))
                        );
                    }
                    "job-cancel-rpc-error" => assert!(
                        matches!(&response.outcome, CancelOutcome::Unknown(JobFailure::Mcp(e)) if format!("{e:?}").starts_with("Rejected {") && format!("{e:?}").contains("-32000") && format!("{e:?}").contains("placeholder-job-cancel-error"))
                    ),
                    "job-cancel-rejected" => assert!(
                        matches!(&response.outcome, CancelOutcome::Rejected(r) if r.code == "unknown_job" && r.message == "placeholder-job-error-message")
                    ),
                    _ => assert!(
                        matches!(&response.outcome, CancelOutcome::Accepted { data } if data.as_str() == "{}")
                    ),
                }
            }
            if scenario != "job-cancel-exit" {
                let mut terminal = None;
                for step in 0..3 {
                    let response = drive!(session.get_job(id.clone()).expect("get available"));
                    match scenario {
                        "job-unknown-job" | "job-not-found" | "job-get-error" => {
                            let code = match scenario {
                                "job-unknown-job" => "unknown_job",
                                "job-not-found" => "not_found",
                                _ => "placeholder-query-error",
                            };
                            match response.outcome {
                                GetJobOutcome::NotFound(r) if scenario != "job-get-error" => {
                                    assert_eq!(r.code, code)
                                }
                                GetJobOutcome::Envelope(r) if scenario == "job-get-error" => {
                                    assert_eq!(r.code, code)
                                }
                                other => panic!("query rejection: {other:?}"),
                            }
                            assert!(response.response.is_some());
                            break;
                        }
                        "job-id-mismatch" => {
                            assert!(matches!(
                                response.outcome,
                                GetJobOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
                                    problem: ShapeProblem::JobIdMismatch,
                                    ..
                                }))
                            ));
                            assert!(response.response.is_some());
                            break;
                        }
                        "job-get-exit" => {
                            exit_code = 17;
                            assert!(
                                matches!(&response.outcome, GetJobOutcome::Failed(JobFailure::Mcp(e)) if format!("{e:?}").starts_with("NoResponse("))
                            );
                            assert!(response.response.is_none());
                            break;
                        }
                        _ => {}
                    }
                    let value = snapshot(response, &double, &id);
                    // HC-096/100/101/220/221 and README's fixed state sequence.
                    let cancelled = cancel
                        && !matches!(scenario, "job-cancel-rpc-error" | "job-cancel-rejected");
                    let expected = if scenario == "job-terminal-error" {
                        "error"
                    } else if scenario == "job-queued" {
                        "queued"
                    } else if scenario == "job-unknown-status" {
                        "placeholder-status"
                    } else if cancelled && step == 0 {
                        "cancelling"
                    } else if cancelled {
                        if scenario == "job-cancel-passed" {
                            "passed"
                        } else {
                            "cancelled"
                        }
                    } else if scenario == "job-reporting" || step < 2 {
                        "running"
                    } else if scenario == "job-exit-code" {
                        "failed"
                    } else {
                        "passed"
                    };
                    assert_eq!(value.status.raw, expected, "{scenario} step {step}");
                    assert_eq!(
                        value.status.is_active(),
                        matches!(expected, "queued" | "running" | "cancelling")
                    );
                    assert_eq!(
                        value.status.is_terminal(),
                        matches!(expected, "passed" | "failed" | "error" | "cancelled")
                    );
                    if expected == "running" {
                        assert_eq!(value.progress.current_tc.as_deref(), Some("007"));
                        assert_eq!(
                            value.progress.current_sequence.as_deref(),
                            if scenario == "job-no-location" {
                                None
                            } else {
                                Some("3")
                            }
                        );
                        let reporting = step > 0 || scenario == "job-reporting";
                        assert_eq!(
                            value.progress.progress.as_deref(),
                            Some(if reporting { "100" } else { "25" })
                        );
                        assert_eq!(
                            value.progress.phase.as_deref(),
                            Some(if reporting {
                                "reporting"
                            } else {
                                "placeholder-running"
                            })
                        );
                        assert_eq!(
                            value
                                .progress
                                .sequence
                                .as_ref()
                                .expect("record sequence")
                                .as_str(),
                            if reporting { "12" } else { "11" }
                        );
                        assert_eq!(
                            value.progress.row_reference(),
                            if scenario == "job-no-location" {
                                None
                            } else {
                                Some(("007", "3"))
                            }
                        );
                    }
                    if value.status.is_terminal() {
                        assert_eq!(
                            value.terminal_exit_code(),
                            Some(if scenario == "job-exit-code" {
                                "17"
                            } else {
                                "0"
                            })
                        );
                        assert!(value.progress.progress.is_none());
                        terminal = Some(value);
                        break;
                    }
                    // HC-223: a local refusal, never the double's envelope refusal.
                    if ready.summary.is_ok() {
                        let error = session
                            .result_summary(&value)
                            .err()
                            .expect("nonterminal summary unavailable");
                        assert!(matches!(
                            *error.reason,
                            UnavailableReason::JobNotTerminal(_)
                        ));
                    }
                }
                if let Some(observed) = terminal {
                    if scenario == "job-summary-no-id" {
                        let error = session
                            .result_summary(&observed)
                            .err()
                            .expect("summary schema unavailable");
                        assert!(
                            matches!(*error.reason, UnavailableReason::ArgumentAbsent(ref key) if key == "job_id")
                        );
                        summary_contracts(error.contracts);
                    } else {
                        let response =
                            drive!(session.result_summary(&observed).expect("terminal summary"));
                        assert_summary(&response, &double, &observed, scenario);
                        if scenario == "job-summary-exit" {
                            exit_code = 17;
                        }
                    }
                }
            }
        }
    }
    if scenario == "normal" && !options && !cancel_normal {
        let second = drive!(
            session
                .start_mock(double.input(false))
                .expect("explicit second start")
        );
        assert!(matches!(second.outcome, StartOutcome::NotStarted(r) if r.is_busy()));
    }
    assert_eq!(
        drive!(session.close()).expect("stdin EOF and reap").code,
        Some(exit_code)
    );
    // Assertions about events use the fully drained stream: arrival order is irrelevant.
    journal.extend(block_on(
        events.map(|e| format!("{e:?}")).collect::<Vec<_>>(),
    ));
    drop(session);
    assert!(
        !journal.iter().any(|e| e.starts_with("Transport(Stderr(")
            || e.starts_with("Transport(Fault(")
            || e.starts_with("InvalidServerMessage")),
        "{scenario}: {journal:?}"
    );
}

#[test]
fn every_run_scenario_obeys_the_independent_contract() {
    if bounded::supervise() {
        return;
    }
    for scenario in SCENARIOS {
        exercise(scenario, false, false);
    }
    exercise("normal", true, false); // Explicit options require a new one-start process.
    exercise("normal", false, true); // Separate cancellation lifetime.
    assert_eq!(
        LAUNCHES.load(Ordering::Relaxed),
        41,
        "38 scenarios, optional inputs, normal cancel, reconnect B"
    );
}

#[test]
fn worker_output_is_independent_of_supervisor_consumption() {
    if bounded::supervise() {
        return;
    }
    // T056: the supervisor reads diagnostics only after exit, without an RPC
    // queue. More than its 64 KiB display tail must not change a passing case.
    let bytes = [b'x'; 8192];
    for _ in 0..32 {
        let _ = std::io::stdout().write_all(&bytes);
        let _ = std::io::stderr().write_all(&bytes);
    }
}
