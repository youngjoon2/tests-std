//! T089: independent expectations from the double README. No real hilbench.
#![allow(clippy::expect_used)]
#[path = "support/bounded.rs"]
mod bounded;
#[path = "support/directory.rs"]
mod directory;
use hbs_hilbench::probe::{MAX_REPORT_BYTES, ProbeRequest};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

struct Fixture {
    root: PathBuf,
    workspace: PathBuf,
    executable: PathBuf,
    report: PathBuf,
}
impl Fixture {
    fn new(scenario: &str) -> Self {
        let root = directory::new("T089-probe");
        let workspace = root.join("empty-workspace");
        fs::create_dir(&workspace).expect("workspace");
        let executable = root.join(format!("hbs_hilbench_double-{scenario}.exe"));
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &executable).expect("copy double only");
        let report = root.join("report.json");
        Self {
            root,
            workspace,
            executable,
            report,
        }
    }
    fn args(&self) -> [std::ffi::OsString; 3] {
        [
            self.executable.as_os_str().into(),
            self.workspace.as_os_str().into(),
            self.report.as_os_str().into(),
        ]
    }
    fn run(&self) -> Value {
        bounded::block_on(
            ProbeRequest::from_args(self.args())
                .expect("valid arguments")
                .run(),
        )
        .expect("report");
        let bytes = fs::read(&self.report).expect("saved report");
        assert!(bytes.len() <= MAX_REPORT_BYTES);
        assert_eq!(fs::read_dir(&self.workspace).expect("workspace").count(), 0);
        serde_json::from_slice(&bytes).expect("one JSON report")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.root).expect("owned directory");
        }
    }
}
fn stage<'a>(value: &'a Value, name: &str) -> &'a Value {
    value["stages"]
        .as_array()
        .expect("stages")
        .iter()
        .find(|s| s["stage"] == name)
        .expect("stage")
}
fn field<'a>(tree: &'a Value, name: &str) -> &'a Value {
    &tree["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|f| f["key"]["literal"] == name)
        .expect("field")["shape"]
}

#[test]
fn normal_double_reports_five_queries_and_mcp_messages_without_remote_values() {
    if bounded::supervise() {
        return;
    }
    let fixture = Fixture::new("normal");
    let report = fixture.run();
    assert_eq!(report["complete"], true);
    assert_eq!(
        report["stages"]
            .as_array()
            .expect("stages")
            .iter()
            .map(|s| s["stage"].as_str().expect("stage name"))
            .collect::<Vec<_>>(),
        [
            "Capabilities",
            "Catalog",
            "KbStatus",
            "KbGet",
            "KbSearch",
            "McpInitialize",
            "McpListTools",
            "McpClose"
        ]
    );
    for name in ["Capabilities", "Catalog", "KbStatus", "KbGet", "KbSearch"] {
        let stage = stage(&report, name);
        assert_eq!(stage["exit_code"], 0);
        assert_eq!(stage["stdout_utf8"], true);
        assert_eq!(stage["stdout_one_json"], true);
        assert_eq!(stage["stderr_empty"], true);
        assert_eq!(stage["failure"], Value::Null);
    }
    assert_eq!(
        field(&stage(&report, "Capabilities")["shape"], "features")["type"],
        "object"
    );
    assert_eq!(
        field(&stage(&report, "Catalog")["shape"], "commands")["count"],
        5
    );
    assert_eq!(
        field(&stage(&report, "KbStatus")["shape"], "data")["type"],
        "string"
    );
    assert_eq!(
        field(field(&stage(&report, "KbGet")["shape"], "data"), "body")["type"],
        "string"
    );
    assert_eq!(
        field(
            field(&stage(&report, "KbSearch")["shape"], "data"),
            "results"
        )["count"],
        2
    );
    let tools = stage(&report, "McpListTools")["metadata"]["tools"]
        .as_array()
        .expect("tools");
    assert_eq!(tools.len(), 5);
    let inspect = tools
        .iter()
        .find(|t| t["tool"]["literal"] == "hilbench_inspect_script")
        .expect("inspect description only");
    assert_eq!(inspect["input"]["required"], json!([{"literal":"path"}]));
    assert_eq!(
        inspect["input"]["properties"][0]["property"]["literal"],
        "path"
    );
    assert_eq!(
        inspect["input"]["properties"][0]["schema"]["types"],
        json!([{"literal":"string"}])
    );
    assert_eq!(stage(&report, "McpClose")["exit_code"], 0);
    let text = serde_json::to_string(&report).expect("text");
    for secret in [
        "WaitTime",
        "ExpectCanRx",
        "SendCanMsgOnce",
        "SetContextValue",
        "placeholder-body",
        "placeholder-version",
        "placeholder-hbstudio-surrogate",
        "cmd:Wait",
    ] {
        assert!(!text.contains(secret), "{secret}");
    }
    assert!(!text.contains(&fixture.root.to_string_lossy().to_string()));
}

#[test]
fn injected_query_failures_do_not_skip_later_independent_steps() {
    if bounded::supervise() {
        return;
    }
    for (scenario, kind) in [
        ("duplicate-command", "Shape"),
        ("non-utf8", "InvalidUtf8"),
        ("exit-mismatch", "ExitMismatch"),
    ] {
        let fixture = Fixture::new(scenario);
        let report = fixture.run();
        assert_eq!(stage(&report, "Catalog")["failure"]["kind"], kind);
        assert_eq!(stage(&report, "McpClose")["exit_code"], 0);
        assert_eq!(stage(&report, "KbStatus")["exit_code"], 0);
        if scenario == "duplicate-command" {
            assert!(
                serde_json::to_string(&stage(&report, "Catalog")["shape"])
                    .expect("tree")
                    .contains("\"duplicate\":true")
            );
            assert_eq!(stage(&report, "KbGet")["exit_code"], 0);
        } else if scenario == "non-utf8" {
            assert_eq!(stage(&report, "Catalog")["stdout_bytes"], 2);
            assert_eq!(stage(&report, "Catalog")["stdout_utf8"], false);
            assert_eq!(stage(&report, "KbGet")["status"], "Skipped");
        } else {
            assert_eq!(stage(&report, "Catalog")["exit_code"], 17);
        }
    }
}

#[test]
fn argument_errors_and_exclusive_creation_leave_report_and_workspace_untouched() {
    if bounded::supervise() {
        return;
    }
    let fixture = Fixture::new("normal");
    for args in [
        Vec::new(),
        fixture.args()[..2].to_vec(),
        [fixture.args().to_vec(), vec!["extra".into()]].concat(),
    ] {
        assert!(ProbeRequest::from_args(args).is_err());
    }
    let request =
        ProbeRequest::from_args(fixture.args()).expect("validated before competing creation");
    fs::write(&fixture.report, b"FAKE-ONLY-original").expect("existing report");
    assert!(ProbeRequest::from_args(fixture.args()).is_err());
    let error =
        bounded::block_on(request.run()).expect_err("create_new catches race before launch");
    assert_eq!(error.kind, "AlreadyExists");
    assert_eq!(
        fs::read(&fixture.report).expect("original"),
        b"FAKE-ONLY-original"
    );
    assert_eq!(
        fs::read_dir(&fixture.workspace)
            .expect("empty workspace")
            .count(),
        0
    );
    let mut args = fixture.args();
    args[2] = fixture.workspace.join("report.json").into_os_string();
    assert!(ProbeRequest::from_args(args).is_err());
}
