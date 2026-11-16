// 대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).
// These black-box expectations come from the assumption ledger, not the client.
// Test assertions use expect to make missing fixture fields fail at their source.
#![allow(clippy::expect_used)]

use serde_json::{Map, Value};
use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const QUERIES: [&[&str]; 5] = [
    &["capabilities", "--json"],
    &["catalog", "--json"],
    &["kb", "status", "--json"],
    &[
        "kb",
        "search",
        "CAN 수신 확인",
        "--kind",
        "command",
        "--top-k",
        "5",
        "--json",
    ],
    &["kb", "get", "cmd:ExpectCanRx", "--json"],
];

static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

struct Executable {
    directory: PathBuf,
    path: PathBuf,
}

impl Executable {
    fn named(stem: &str) -> Self {
        Self::named_os(OsStr::new(stem))
    }

    fn named_os(stem: &OsStr) -> Self {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("crates directory")
            .parent()
            .expect("workspace directory");
        let directory = workspace.join("target").join(format!(
            "대역 시험 {} {}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).expect("create an isolated directory under target");
        let mut name = stem.to_os_string();
        if !std::env::consts::EXE_EXTENSION.is_empty() {
            name.push(".");
            name.push(std::env::consts::EXE_EXTENSION);
        }
        let path = directory.join(name);
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &path)
            .expect("copy only the newly built surrogate");
        Self { directory, path }
    }

    fn scenario(name: &str) -> Self {
        Self::named(&format!("hbs_hilbench_double-{name}"))
    }

    fn run(&self, args: &[&str]) -> Output {
        run(&self.path, args)
    }
}

impl Drop for Executable {
    fn drop(&mut self) {
        // This path is created above, solely inside this worktree's target.
        fs::remove_dir_all(&self.directory).expect("remove the test's own directory");
    }
}

fn run<S: AsRef<OsStr>>(path: &Path, args: &[S]) -> Output {
    let mut command = Command::new(path);
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // HC-102, HC-155; document 04 section 6 L84: argv, no shell or console.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = command.spawn().expect("launch only our surrogate");
    let stdin = child.stdin.take().expect("hold stdin open without input");
    let mut stdout = child.stdout.take().expect("capture stdout");
    let mut stderr = child.stderr.take().expect("capture stderr");
    let (sender, receiver) = mpsc::channel();
    let stdout_thread = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).expect("read stdout");
        sender.send(bytes).expect("deliver stdout EOF");
    });
    let stderr_thread = thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).expect("read stderr");
        bytes
    });
    // T023 criterion 8: EOF must arrive while stdin is still open. A timeout
    // fails the test and reaps only this test's own process; no sleep or polling.
    let stdout = receiver.recv_timeout(Duration::from_secs(10));
    if stdout.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().expect("reap the surrogate");
    drop(stdin);
    stdout_thread.join().expect("join stdout reader");
    let stderr = stderr_thread.join().expect("join stderr reader");
    Output {
        status,
        stdout: stdout.expect("surrogate must finish without stdin data or EOF"),
        stderr,
    }
}

fn json(output: &Output) -> Value {
    assert!(output.stderr.is_empty(), "{output:?}");
    // HC-156: exactly one UTF-8 JSON document, no logging on stdout.
    std::str::from_utf8(&output.stdout).expect("UTF-8 response");
    serde_json::from_slice(&output.stdout).expect("one complete JSON response")
}

fn object(value: &Value) -> &Map<String, Value> {
    value.as_object().expect("JSON object required")
}

fn success(output: &Output) -> Value {
    // HC-204: success requires exit 0, not merely a success-shaped body.
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    json(output)
}

fn envelope(value: &Value) -> &Value {
    // HC-200; document 04 section 2 L27 and section 5 L67.
    assert_eq!(object(value).get("schema_version"), Some(&Value::from(1)));
    assert!(value["schema_version"].is_u64());
    assert_eq!(object(value).get("ok"), Some(&Value::Bool(true)));
    assert!(!object(value).contains_key("error"));
    object(value).get("data").expect("required data")
}

fn assert_normal_shape(index: usize, value: &Value) {
    match index {
        0 => {
            // HC-197; document 04 section 1 L18. No envelope.
            assert!(object(value).contains_key("schema"));
            assert!(value["features"].is_object());
            assert!(!object(value).contains_key("ok"));
            assert!(!object(&value["features"]).contains_key("hbstudio_surrogate"));
            assert!(value["hbstudio_surrogate"]["scenario"].is_string());
        }
        1 => {
            // HC-198; document 04 section 2 L26. No envelope.
            assert!(object(value).contains_key("schema"));
            assert!(object(value).contains_key("tool"));
            assert!(!object(value).contains_key("ok"));
            let commands = value["commands"].as_array().expect("commands array");
            assert!(!commands.is_empty());
            for command in commands {
                // HC-199: one malformed entry invalidates the whole catalog.
                assert!(command["name"].is_string());
                for (key, value) in object(command) {
                    assert!(
                        ["name", "aliases", "allowed_keys", "lifecycle", "effect"]
                            .contains(&key.as_str()),
                        "no proposed classification, role, or evidence keys: {key}"
                    );
                    match key.as_str() {
                        "aliases" | "allowed_keys" => assert!(
                            value
                                .as_array()
                                .expect("string array")
                                .iter()
                                .all(Value::is_string)
                        ),
                        "effect" => assert!(value.is_string()),
                        "lifecycle" => {
                            for (key, value) in object(value) {
                                assert!(
                                    ["role", "family", "context_param"].contains(&key.as_str())
                                );
                                assert!(value.is_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
            for name in ["Wait", "WaitTime", "ExpectCanRx"] {
                assert!(commands.iter().any(|command| command["name"] == name));
            }
        }
        2 => {
            // HC-201; document 04 section 1 L12: status data is uninterpreted.
            envelope(value);
        }
        3 => {
            // HC-202; document 01 section 5 L62, document 04 section 1 L13.
            let results = envelope(value)["results"]
                .as_array()
                .expect("results array");
            assert!(results.len() >= 2);
            for result in results {
                assert!(result["id"].is_string());
                assert!(result["snippet"].is_string());
            }
        }
        4 => {
            // HC-203; document 01 section 5 L61-L63, document 04 section 1 L14.
            let data = envelope(value);
            assert!(data["body"].is_string());
            for source in data["sources"].as_array().expect("sources array") {
                let source = source.as_str().expect("source identifier string");
                let (identifier, line) = source.rsplit_once(':').expect("source:line identifier");
                assert!(!identifier.is_empty());
                assert!(!line.is_empty() && line.bytes().all(|byte| byte.is_ascii_digit()));
            }
            assert!(!object(data).contains_key("next_offset"));
            assert!(!object(data).contains_key("next_part"));
        }
        _ => panic!("test query index"),
    }
}

#[test]
fn built_name_and_normal_copy_answer_all_five_queries() {
    let copied = Executable::named("hbs_hilbench_double");
    for (index, args) in QUERIES.iter().enumerate() {
        // HC-004; document 04 section 1 L10-L14: all five exact argv shapes.
        let output = run(Path::new(env!("CARGO_BIN_EXE_hbs_hilbench_double")), args);
        let copied_output = copied.run(args);
        assert_eq!(output.stdout, copied_output.stdout);
        assert_eq!(output.stderr, copied_output.stderr);
        assert_eq!(output.status.code(), copied_output.status.code());
        let value = success(&output);
        assert_normal_shape(index, &value);
        if index == 0 {
            // T023 decision 1: Studio surrogate contract, not a hilbench fact.
            assert_eq!(value["hbstudio_surrogate"]["scenario"], "normal");
        }
    }
}

fn assert_three_states<'a>(values: impl Iterator<Item = Option<&'a Value>>) {
    let mut absent = false;
    let mut empty = false;
    let mut populated = false;
    for value in values {
        match value {
            None => absent = true,
            Some(Value::String(value)) => {
                empty |= value.is_empty();
                populated |= !value.is_empty();
            }
            Some(Value::Array(value)) => {
                empty |= value.is_empty();
                populated |= !value.is_empty();
            }
            Some(Value::Object(value)) => {
                empty |= value.is_empty();
                populated |= !value.is_empty();
            }
            _ => panic!("HC-196/HC-199: normal optional fields cannot be null or mistyped"),
        }
    }
    assert!(
        absent && empty && populated,
        "missing={absent}, empty={empty}, populated={populated}"
    );
}

#[test]
fn normal_catalog_demonstrates_missing_empty_and_populated_optional_values() {
    let executable = Executable::named("hbs_hilbench_double");
    let value = success(&executable.run(QUERIES[1]));
    let commands = value["commands"].as_array().expect("commands array");
    // HC-196 (3), HC-199; T023 criterion 3: omission is distinct from empty.
    for key in ["aliases", "allowed_keys", "lifecycle", "effect"] {
        assert_three_states(commands.iter().map(|command| object(command).get(key)));
    }
    for key in ["role", "family", "context_param"] {
        assert_three_states(
            commands
                .iter()
                .filter_map(|command| command.get("lifecycle"))
                .map(|lifecycle| object(lifecycle).get(key)),
        );
    }
}

#[test]
fn positional_values_are_opaque_including_empty_unicode_and_spaces() {
    let executable = Executable::named("hbs_hilbench_double");
    let search = executable.run(QUERIES[3]);
    let get = executable.run(QUERIES[4]);
    // HC-004 is an example argv, not a whitelist of search/id values.
    // T023 criterion 2 requires all three search values to remain opaque.
    for value in [
        "",
        "CAN 수신 확인",
        " ",
        "cmd:ExpectCanRx",
        "\"CAN 수신 확인\"",
    ] {
        let output = executable.run(&[
            "kb", "search", value, "--kind", value, "--top-k", value, "--json",
        ]);
        success(&output);
        assert_eq!(output.stdout, search.stdout);
        let output = executable.run(&["kb", "get", value, "--json"]);
        success(&output);
        assert_eq!(output.stdout, get.stdout);
    }
}

fn assert_own_error(output: &Output, originals: &[&str]) {
    // T023 criterion 7 is the surrogate's contract, not hilbench's error schema.
    assert_ne!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    let error = std::str::from_utf8(&output.stderr).expect("UTF-8 diagnostic");
    assert!(!error.is_empty());
    for original in originals {
        assert!(
            error.contains(original),
            "missing original {original:?}: {error}"
        );
    }
}

#[test]
fn unsupported_commands_missing_flags_and_reordered_arguments_are_errors() {
    let executable = Executable::named("hbs_hilbench_double");
    let cases: &[&[&str]] = &[
        &[],
        &["mcp", "serve"],
        &["bench", "--json"],
        &["config", "setup"],
        &["config", "probe"],
        &["inspect", "--json"],
        &["catalog", "--mock", "--json"],
        &["capabilities"],
        &["catalog"],
        &["kb", "status"],
        &[
            "kb",
            "search",
            "CAN 수신 확인",
            "--kind",
            "command",
            "--top-k",
            "5",
        ],
        &["kb", "get", "cmd:ExpectCanRx"],
        &["--json", "catalog"],
        &["kb", "--json", "status"],
        &[
            "kb",
            "search",
            "CAN 수신 확인",
            "--top-k",
            "5",
            "--kind",
            "command",
            "--json",
        ],
        &["kb", "get", "--json", "cmd:ExpectCanRx"],
        &["catalog", "--json", "--json"],
        &["CAPABILITIES", "--json"],
        &["CAN 수신 확인", ""],
    ];
    for args in cases {
        assert_own_error(&executable.run(args), args);
    }
}

#[test]
fn search_rejects_type_in_the_fourth_argument_position() {
    // HC-004; README "지정과 호출"; T023 review F1 / T024 criterion 8.
    // Exactly eight arguments: only argv[3] differs from the accepted request.
    let executable = Executable::named("hbs_hilbench_double");
    let args = [
        "kb",
        "search",
        "CAN 수신 확인",
        "--type",
        "command",
        "--top-k",
        "5",
        "--json",
    ];
    let output = executable.run(&args);
    assert_eq!(output.status.code(), Some(64));
    assert_own_error(&output, &args);
}

#[test]
fn unknown_names_include_original_name_in_the_error() {
    for name in [
        "hbs_hilbench_double-fake-unknown",
        "hbs_hilbench_double-",
        "hbs_hilbench_double-empty_output",
        "hbs_hilbench_double-한글",
        "fake_surrogate",
        "hbs_hilbench_double-normal.extra",
    ] {
        let executable = Executable::named(name);
        assert_own_error(&executable.run(QUERIES[0]), &[name]);
    }
}

const SCENARIOS: [&str; 17] = [
    "normal",
    "empty-output",
    "non-utf8",
    "two-json",
    "schema-2",
    "schema-string",
    "error-zero",
    "error-nonzero",
    "missing-name",
    "null-values",
    "extra-keys",
    "next-offset",
    "next-part",
    "exit-mismatch",
    "capabilities-envelope",
    "features-array",
    "empty-lists",
];

fn check_injection(scenario: &str, index: usize, output: &Output, baseline: &Value) {
    assert!(output.stderr.is_empty(), "{scenario}: {output:?}");
    if scenario == "empty-output" {
        // HC-080; document 04 section 2 L33: empty is not a normal default.
        assert!(output.stdout.is_empty());
        assert_eq!(output.status.code(), Some(0));
        return;
    }
    if scenario == "non-utf8" && index == 1 {
        // HC-156: reject bytes that are not UTF-8 before parsing JSON.
        assert!(std::str::from_utf8(&output.stdout).is_err());
        assert_eq!(output.status.code(), Some(0));
        return;
    }
    if scenario == "two-json" && index == 0 {
        // HC-156: two individually valid documents are not one response.
        assert!(serde_json::from_slice::<Value>(&output.stdout).is_err());
        let documents = serde_json::Deserializer::from_slice(&output.stdout)
            .into_iter::<Value>()
            .collect::<Result<Vec<_>, _>>()
            .expect("two valid JSON documents");
        assert_eq!(documents.len(), 2);
        assert_eq!(output.status.code(), Some(0));
        return;
    }
    let value = json(output);
    if (scenario == "error-nonzero" && index >= 2) || (scenario == "exit-mismatch" && index == 1) {
        // HC-204 does not assign any meaning to the surrogate's code 17.
        assert_eq!(output.status.code(), Some(17));
    } else {
        assert_eq!(output.status.code(), Some(0));
    }
    if index == 0 && scenario != "capabilities-envelope" {
        // T023 decision 1: even injected scenarios identify the surrogate.
        assert_eq!(value["hbstudio_surrogate"]["scenario"], scenario);
        assert!(value["features"].get("hbstudio_surrogate").is_none());
    }
    match (scenario, index) {
        ("schema-2", 2..=4) | ("schema-string", 2..=4) => {
            // HC-200 explicitly distinguishes integer 2 and string "1".
            let version = if scenario == "schema-2" {
                Value::from(2)
            } else {
                Value::from("1")
            };
            assert_eq!(value["schema_version"], version);
            let mut restored = value.clone();
            restored["schema_version"] = Value::from(1);
            assert_eq!(&restored, baseline);
        }
        ("error-zero" | "error-nonzero", 2..=4) => {
            // HC-200; document 04 section 5 L71: error code and message strings.
            assert_eq!(value["schema_version"], Value::from(1));
            assert_eq!(value["ok"], false);
            assert!(!object(&value).contains_key("data"));
            let error = object(&value["error"]);
            assert!(error["message"].is_string());
            assert_eq!(
                error["code"],
                if scenario == "error-zero" {
                    "busy"
                } else {
                    "placeholder-error"
                }
            );
        }
        ("missing-name", 1) => {
            // HC-199: the malformed entry must be in the middle, not dropped.
            let commands = value["commands"].as_array().expect("commands array");
            assert!(commands.len() >= 3);
            for (position, command) in commands.iter().enumerate() {
                if position == 1 {
                    assert!(!object(command).contains_key("name"));
                } else {
                    assert!(command["name"].is_string());
                }
            }
        }
        ("null-values", 1) => {
            // HC-196 (4): explicit null is not an absent optional key.
            let commands = value["commands"].as_array().expect("commands array");
            assert!(
                commands
                    .iter()
                    .any(|command| object(command).get("aliases") == Some(&Value::Null))
            );
        }
        ("null-values", 4) => {
            assert_eq!(object(envelope(&value)).get("sources"), Some(&Value::Null));
        }
        ("extra-keys", _) => {
            // HC-196 (5): unknown keys do not change the known fields.
            let mut restored = value.clone();
            assert!(
                restored
                    .as_object_mut()
                    .expect("object")
                    .remove("placeholder_extra")
                    .is_some()
            );
            let mut expected = baseline.clone();
            if index == 0 {
                expected["hbstudio_surrogate"]["scenario"] = Value::from(scenario);
            }
            assert_eq!(restored, expected);
        }
        ("next-offset" | "next-part", 4) => {
            // HC-203: each continuation key independently makes a partial card.
            let data = envelope(&value);
            assert!(data["body"].is_string());
            let (present, absent) = if scenario == "next-offset" {
                ("next_offset", "next_part")
            } else {
                ("next_part", "next_offset")
            };
            assert!(object(data).contains_key(present));
            assert!(!data[present].is_null());
            assert!(!object(data).contains_key(absent));
        }
        ("capabilities-envelope", 0) => {
            // HC-197 expects no envelope; this deliberately violates it.
            let data = envelope(&value);
            assert!(object(data).contains_key("schema"));
            assert!(data["features"].is_object());
            assert_eq!(data["hbstudio_surrogate"]["scenario"], scenario);
            assert!(!object(&value).contains_key("features"));
        }
        ("features-array", 0) => {
            // HC-197 requires an object, never an array.
            assert_eq!(value["features"], Value::Array(Vec::new()));
        }
        ("empty-lists", 1) => {
            // HC-196 (3): present empty lists are legitimate values.
            assert_eq!(value["commands"], Value::Array(Vec::new()));
        }
        ("empty-lists", 3) => {
            assert_eq!(envelope(&value)["results"], Value::Array(Vec::new()));
        }
        _ => {
            // Unaffected queries keep their normal bytes apart from the marker.
            let mut expected = baseline.clone();
            if index == 0 {
                expected["hbstudio_surrogate"]["scenario"] = Value::from(scenario);
            }
            assert_eq!(value, expected, "{scenario}, query {index}");
        }
    }
}

#[test]
fn all_scenarios_are_deterministic_and_only_change_the_documented_queries() {
    let normal = Executable::named("hbs_hilbench_double");
    let baselines: Vec<_> = QUERIES
        .iter()
        .map(|args| success(&normal.run(args)))
        .collect();
    for scenario in SCENARIOS {
        let executable = Executable::scenario(scenario);
        for (index, args) in QUERIES.iter().enumerate() {
            let first = executable.run(args);
            let second = executable.run(args);
            // T023 criterion 8: exact byte and exit-code determinism, not JSON equivalence.
            assert_eq!(first.stdout, second.stdout, "{scenario}, query {index}");
            assert_eq!(first.stderr, second.stderr, "{scenario}, query {index}");
            assert_eq!(
                first.status.code(),
                second.status.code(),
                "{scenario}, query {index}"
            );
            check_injection(scenario, index, &first, &baselines[index]);
        }
    }
}

fn count_bytes(bytes: &[u8], needle: &[u8]) -> usize {
    bytes
        .windows(needle.len())
        .filter(|part| *part == needle)
        .count()
}

#[test]
fn duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries() {
    // HC-196(7); interface 7 section 3; README "시나리오".
    // Inspect stdout bytes before a JSON object map could discard duplicate keys.
    let normal = Executable::named("hbs_hilbench_double");
    let baselines: Vec<_> = QUERIES.iter().map(|args| normal.run(args)).collect();
    for scenario in ["duplicate-top", "duplicate-command", "duplicate-opaque"] {
        let executable = Executable::scenario(scenario);
        for (index, args) in QUERIES.iter().enumerate() {
            let output = executable.run(args);
            let second = executable.run(args);
            assert_eq!(output.stdout, second.stdout);
            assert_eq!(output.stderr, second.stderr);
            assert_eq!(output.status.code(), Some(0));
            assert_eq!(second.status.code(), Some(0));
            assert!(output.stderr.is_empty());
            match (scenario, index) {
                ("duplicate-top", 2..=4) => {
                    // One raw key plus one escaped spelling, both decoding to ok.
                    assert_eq!(count_bytes(&output.stdout, br#""ok":"#), 1);
                    assert_eq!(count_bytes(&output.stdout, br#""\u006fk":"#), 1);
                    assert_eq!(
                        count_bytes(&output.stdout, br#""ok":false,"\u006fk":true"#),
                        1
                    );
                }
                ("duplicate-command", 1) => {
                    assert_eq!(count_bytes(&output.stdout, br#""name":"#), 6);
                    assert_eq!(
                        count_bytes(
                            &output.stdout,
                            br#"{"name":"WaitTime","name":"placeholder-duplicate-name","#,
                        ),
                        1
                    );
                }
                ("duplicate-opaque", 1 | 2) => {
                    let copies = if index == 1 { 2 } else { 1 };
                    assert_eq!(
                        count_bytes(
                            &output.stdout,
                            br#"{"placeholder-key":1, "placeholder-key":2}"#,
                        ),
                        copies
                    );
                    assert_eq!(
                        count_bytes(&output.stdout, br#""placeholder-key":"#),
                        copies * 2
                    );
                }
                (_, 0) => {
                    let mut expected = success(&baselines[index]);
                    expected["hbstudio_surrogate"]["scenario"] = Value::from(scenario);
                    assert_eq!(success(&output), expected);
                }
                _ => assert_eq!(output.stdout, baselines[index].stdout),
            }
        }
    }
}

#[test]
fn executable_name_matching_is_ascii_case_insensitive() {
    // T023 decision 2: comparison folds ASCII, marker emits canonical lowercase.
    for (name, expected) in [
        ("HBS_HILBENCH_DOUBLE", "normal"),
        ("HBS_HILBENCH_DOUBLE-SCHEMA-2", "schema-2"),
        ("Hbs_Hilbench_Double-NoRmAl", "normal"),
    ] {
        let executable = Executable::named(name);
        let value = success(&executable.run(QUERIES[0]));
        assert_eq!(value["hbstudio_surrogate"]["scenario"], expected);
    }
}

#[cfg(windows)]
#[test]
fn unpaired_utf16_arguments_and_file_names_never_panic() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    // ER-5 and T023 criterion 2: opaque positional OS strings cannot panic.
    let surrogate = OsString::from_wide(&[0xd800]);
    let executable = Executable::named("hbs_hilbench_double");
    let search = run(
        &executable.path,
        &[
            OsStr::new("kb"),
            OsStr::new("search"),
            &surrogate,
            OsStr::new("--kind"),
            &surrogate,
            OsStr::new("--top-k"),
            &surrogate,
            OsStr::new("--json"),
        ],
    );
    success(&search);
    assert_eq!(search.stdout, executable.run(QUERIES[3]).stdout);
    let get = run(
        &executable.path,
        &[
            OsStr::new("kb"),
            OsStr::new("get"),
            &surrogate,
            OsStr::new("--json"),
        ],
    );
    success(&get);
    assert_eq!(get.stdout, executable.run(QUERIES[4]).stdout);

    let unknown_argument = run(&executable.path, &[surrogate.as_os_str()]);
    assert_own_error(&unknown_argument, &[]);
    assert_ne!(unknown_argument.status.code(), Some(101));

    let mut name = OsString::from("hbs_hilbench_double-");
    name.push(surrogate);
    let invalid_name = Executable::named_os(&name);
    let output = invalid_name.run(QUERIES[0]);
    assert_own_error(&output, &[]);
    assert_ne!(output.status.code(), Some(101));
}
