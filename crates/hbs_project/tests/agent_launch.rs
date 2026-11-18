#![cfg(windows)]
// Test fixtures and assertions fail immediately on unexpected setup/results.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use futures::FutureExt;
use gpui::{AppContext, Entity};
use hbs_agent::conversation as agent;
use hbs_project::{
    conversation::{launch::*, *},
    settings::*,
};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
// Shared fixture exposes more operations than these launch-focused cases use.
#[allow(dead_code)]
#[path = "../fixtures/conversation.rs"]
mod fixture;
#[allow(dead_code)]
#[path = "../../hbs_agent/tests/acp_support/mod.rs"]
mod support;

fn service(h: &fixture::Harness, local: Result<PathBuf, SettingsProblem>) -> Entity<LaunchService> {
    h.cx.update(|cx| {
        cx.new(|cx| {
            LaunchService::new(
                h.settings.clone(),
                &SettingsLocations {
                    settings_directory: Ok(h.tree.0.join("settings")),
                    local_app_data: local,
                },
                cx,
            )
        })
    })
}
fn set(h: &fixture::Harness, key: SettingKey, path: Option<&Path>) {
    let operation = h.cx.read(|cx| {
        h.settings.read(cx).submit(SettingsCommand::Set(
            key,
            path.map(|p| SettingValue::Path(p.to_str().unwrap().into())),
        ))
    });
    h.cx.run_until_parked();
    assert_eq!(
        operation.now_or_never().unwrap().unwrap().save,
        SaveState::Saved
    );
}
fn prepare(
    h: &fixture::Harness,
    service: &Entity<LaunchService>,
    agent: Agent,
) -> Result<PreparedLaunch, Unavailable> {
    let task = h.cx.read(|cx| {
        service
            .read(cx)
            .prepare(agent, h.tree.0.join("FAKE-b.exe"), cx)
    });
    h.cx.run_until_parked();
    task.now_or_never().unwrap()
}
fn states(h: &fixture::Harness, service: &Entity<LaunchService>) -> [AgentStatus; 3] {
    h.cx.read(|cx| service.read(cx).statuses().clone())
}
fn paths(h: &fixture::Harness) -> [PathBuf; 4] {
    let paths = [
        "가짜 어댑터.exe",
        "가짜 node.exe",
        "진입 파일.js",
        "가짜 CLI.exe",
    ]
    .map(|name| h.tree.0.join(name));
    for path in &paths {
        fs::write(path, b"FAKE").unwrap();
    }
    for (key, path) in [
        SettingKey::Claude,
        SettingKey::CodexNode,
        SettingKey::CodexEntry,
        SettingKey::CodexCli,
    ]
    .into_iter()
    .zip(&paths)
    {
        set(h, key, Some(path));
    }
    paths
}

#[test]
fn status_observes_settings_and_preparation_uses_current_snapshot() {
    let h = fixture::Harness::new(None);
    h.load(false);
    let service = service(&h, Ok(h.tree.0.clone()));
    h.cx.run_until_parked();
    let initial = states(&h, &service);
    assert!(
        matches!(&initial[0].availability, Availability::Unavailable(Unavailable::Input(InputProblem::Paths(p))) if p.len() == 1 && p[0].key == SettingKey::Claude)
    );
    assert!(
        matches!(&initial[1].availability, Availability::Unavailable(Unavailable::Input(InputProblem::Paths(p))) if p.iter().map(|p| p.key).collect::<Vec<_>>() == vec![SettingKey::CodexNode,SettingKey::CodexEntry,SettingKey::CodexCli])
    );
    let paths = paths(&h);
    set(&h, SettingKey::Copilot, Some(&paths[0]));
    let observed = states(&h, &service);
    assert!(matches!(observed[0].availability, Availability::Ready(_)));
    assert!(matches!(observed[1].availability, Availability::Ready(_)));
    assert!(
        matches!(observed[2].availability, Availability::Unavailable(Unavailable::Undetermined { evidence, .. }) if evidence.contract == "HC-244")
    );
    assert!(
        !h.tree.0.join("hbstudio").exists(),
        "availability must not create home"
    );
    assert!(matches!(
        prepare(&h, &service, Agent::Copilot),
        Err(Unavailable::Undetermined { .. })
    ));
    let claude = prepare(&h, &service, Agent::Claude).unwrap();
    assert_eq!(claude.request.executable, paths[0]);
    assert!(claude.request.args.is_empty() && claude.request.environment.is_empty());
    assert_eq!(
        claude.request.meta.as_ref().unwrap().get(),
        r#"{"claudeCode":{"options":{"strictMcpConfig":true}}}"#
    );
    assert!(
        claude
            .details
            .cli_rule
            .unwrap()
            .contains("CLAUDE_CODE_EXECUTABLE")
    );
    assert_eq!(claude.details.verification(), "연동 미검증");
    assert_eq!(claude.request.isolation_options.len(), 1);
    assert!(claude.request.isolation_options[0].contains("strictMcpConfig=true"));
    assert!(claude.request.isolation_options[0].contains("연동 미검증"));
    assert!(!h.tree.0.join("hbstudio").exists());
    let changed = h.tree.0.join("새 어댑터.exe");
    fs::write(&changed, b"FAKE new").unwrap();
    set(&h, SettingKey::Claude, Some(&changed));
    let current = prepare(&h, &service, Agent::Claude).unwrap();
    assert_eq!(current.request.executable, changed);
    assert!(current.settings_revision > claude.settings_revision);
    let codex = prepare(&h, &service, Agent::Codex).unwrap();
    let home = h.tree.0.join("hbstudio").join("codex-home");
    assert!(home.is_dir());
    assert_eq!(codex.request.executable, paths[1]);
    assert_eq!(codex.request.args, vec![paths[2].as_os_str()]);
    assert_eq!(
        codex.request.environment,
        vec![
            ("CODEX_PATH".into(), paths[3].clone().into_os_string()),
            ("CODEX_HOME".into(), home.clone().into_os_string())
        ]
    );
    assert!(codex.request.meta.is_none());
    assert_eq!(codex.request.isolation_options.len(), 2);
    assert!(codex.request.isolation_options[0].contains("CODEX_HOME"));
    assert!(codex.request.isolation_options[1].contains("CODEX_PATH"));
    assert!(
        codex
            .request
            .isolation_options
            .iter()
            .all(|o| o.contains("연동 미검증"))
    );
    fs::write(home.join("FAKE-preserve"), b"persistent bytes").unwrap();
    prepare(&h, &service, Agent::Codex).unwrap();
    assert_eq!(
        fs::read(home.join("FAKE-preserve")).unwrap(),
        b"persistent bytes"
    );
    set(&h, SettingKey::CodexNode, None);
    set(&h, SettingKey::CodexCli, None);
    assert!(
        matches!(prepare(&h, &service, Agent::Codex), Err(Unavailable::Input(InputProblem::Paths(p))) if p.iter().map(|p| p.key).collect::<Vec<_>>() == vec![SettingKey::CodexNode, SettingKey::CodexCli])
    );
    set(&h, SettingKey::Claude, Some(&h.tree.0.join("missing.exe")));
    assert!(
        matches!(prepare(&h, &service, Agent::Claude), Err(Unavailable::Input(InputProblem::Paths(p))) if matches!(&p[0].state, PathState::Unavailable { reason, .. } if reason == "파일 없음"))
    );
    // Invalid file data preserves its original cause alongside PathState.
    let settings_file =
        h.cx.read(|cx| h.settings.read(cx).snapshot().file_path.clone().unwrap());
    fs::write(settings_file, br#"{"claude_path":"relative.exe"}"#).unwrap();
    let reload =
        h.cx.read(|cx| h.settings.read(cx).submit(SettingsCommand::Reload));
    h.cx.run_until_parked();
    reload.now_or_never().unwrap().unwrap();
    assert!(
        matches!(prepare(&h, &service, Agent::Claude), Err(Unavailable::Input(InputProblem::Paths(p))) if matches!(p[0].item, ItemState::Invalid { .. }))
    );
}

#[test]
fn home_failure_is_visible_without_alternate_location_or_login_probe() {
    use std::os::windows::fs::OpenOptionsExt;
    let h = fixture::Harness::new(None);
    h.load(false);
    paths(&h);
    let service = service(&h, Ok(h.tree.0.clone()));
    h.cx.run_until_parked();
    let parent = h.tree.0.join("hbstudio");
    fs::create_dir(&parent).unwrap();
    let home = parent.join("codex-home");
    fs::write(&home, b"FAKE occupant").unwrap();
    h.cx.update(|cx| service.update(cx, |s, cx| s.refresh(cx)));
    h.cx.run_until_parked();
    assert!(matches!(
        states(&h, &service)[1].availability,
        Availability::Unavailable(Unavailable::Home(_))
    ));
    assert!(matches!(
        prepare(&h, &service, Agent::Codex),
        Err(Unavailable::Home(_))
    ));
    assert_eq!(fs::read(&home).unwrap(), b"FAKE occupant");
    fs::remove_file(&home).unwrap();
    // Deterministic sharing denial, independent of an elevated token/ACLs.
    let locked = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .custom_flags(0x0200_0000)
        .open(&parent)
        .unwrap();
    assert!(matches!(
        prepare(&h, &service, Agent::Codex),
        Err(Unavailable::Home(_))
    ));
    assert!(!home.exists());
    drop(locked);
    let missing = service_for_missing(&h);
    assert!(matches!(
        prepare(&h, &missing, Agent::Codex),
        Err(Unavailable::Input(InputProblem::Location(_)))
    ));
}
fn service_for_missing(h: &fixture::Harness) -> Entity<LaunchService> {
    service(
        h,
        Err(SettingsProblem::location("FAKE location unavailable")),
    )
}

#[test]
fn location_and_missing_executable_open_failures_have_no_login_requirement() {
    let _serial = support::serial();
    if support::bounded::supervise("t097-launch-tests") {
        return;
    }
    for selected in [Agent::Claude, Agent::Codex] {
        for missing_location in [true, false] {
            let mut h = fixture::Harness::with_local(
                None,
                missing_location.then(|| {
                    Err(SettingsProblem::location(
                        "FAKE opening location unavailable",
                    ))
                }),
            );
            h.load(false);
            paths(&h);
            // Prepare display context with valid settings first. The failure
            // belongs to opening, not to picker availability or preparation.
            let service = service(&h, Ok(h.tree.0.clone()));
            h.cx.run_until_parked();
            let prepared = prepare(&h, &service, selected).unwrap();
            if !missing_location {
                fs::remove_file(&prepared.request.executable).unwrap();
            }
            h.open(prepared.request, true).unwrap();
            // The background opening worker publishes the failure asynchronously.
            h.until(|s| matches!(s.stage, Stage::OpenFailed(_)));
            let Stage::OpenFailed(error) = h.snapshot().stage else {
                panic!("expected opening failure");
            };
            if missing_location {
                assert!(matches!(error.as_ref(), OpenFailure::Location(location)
                    if location.reason.contains("FAKE opening location unavailable")));
            } else {
                assert!(
                    matches!(error.as_ref(), OpenFailure::Agent(agent::OpenError {
                    cause: agent::OpenFailure::Acp(hbs_agent::acp::Error {
                        kind: hbs_agent::acp::ErrorKind::Transport(transport), ..
                    }), ..
                }) if transport.kind == hbs_rpc::ErrorKind::MissingExecutable)
                );
            }
            // F1: a known agent and its dedicated home are not evidence of an
            // authentication problem. This must exercise the display API itself.
            assert!(
                error.login_requirement(&prepared.details).is_none(),
                "{selected:?}, missing_location={missing_location}: non-authentication opening failure must not request login"
            );
        }
    }
}

fn native_peer(h: &fixture::Harness, name: &str, plan: &Value) -> PathBuf {
    let binary = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("examples/agent_launch_peer.exe");
    assert!(
        binary.is_file(),
        "cargo test must build the native fixture example"
    );
    let path = h.tree.0.join(name);
    fs::copy(binary, &path).unwrap();
    fs::write(path.with_extension("json"), plan.to_string()).unwrap();
    path
}

#[test]
fn native_argv_environment_meta_and_session_auth_errors_reach_conversation() {
    let _serial = support::serial();
    if support::bounded::supervise("t097-launch-tests") {
        return;
    }
    for selected in [Agent::Claude, Agent::Codex] {
        for opening_error in [None, Some(-32000), Some(-32001)] {
            let mut h = fixture::Harness::new(None);
            h.load(false);
            paths(&h);
            let mut plan = json!({"startup":h.tree.0.join("startup.json"),"journal":h.tree.0.join("journal.jsonl"),"turn_error":{"code":-32001,"message":"FAKE original account read failure"}});
            if selected == Agent::Codex {
                plan["observe_env"] = json!(["CODEX_PATH", "CODEX_HOME"]);
            }
            if let Some(code) = opening_error {
                // The same message with a different code must not become a
                // login hint: prose is not the authentication classification.
                plan["new_error"] = json!({"code":code,"message":"Authentication required","data":{"fixture":"preserve"}});
            }
            let executable = native_peer(&h, "가짜 프로세스.exe", &plan);
            set(&h, SettingKey::Claude, Some(&executable));
            set(&h, SettingKey::CodexNode, Some(&executable));
            let service = service(&h, Ok(h.tree.0.clone()));
            h.cx.run_until_parked();
            let prepared = prepare(&h, &service, selected).unwrap();
            h.open(prepared.request.clone(), true).unwrap();
            h.until(|s| matches!(s.stage, Stage::Open | Stage::OpenFailed(_)));
            let startup: Value =
                serde_json::from_slice(&fs::read(h.tree.0.join("startup.json")).unwrap()).unwrap();
            let expected_args: Vec<_> = prepared
                .request
                .args
                .iter()
                .map(|a| a.to_str().unwrap())
                .collect();
            assert_eq!(startup["args"], json!(expected_args));
            for (key, value) in &prepared.request.environment {
                assert_eq!(
                    startup["environment"][key.to_str().unwrap()],
                    json!(value.to_str().unwrap())
                );
            }
            let journal: Vec<Value> = fs::read_to_string(h.tree.0.join("journal.jsonl"))
                .unwrap()
                .lines()
                .map(|s| serde_json::from_str(s).unwrap())
                .collect();
            assert_eq!(
                journal
                    .iter()
                    .map(|m| m["method"].as_str().unwrap())
                    .collect::<Vec<_>>(),
                vec!["initialize", "session/new"]
            );
            let new = &journal[1]["params"];
            assert_eq!(
                new.get("_meta").cloned(),
                prepared
                    .request
                    .meta
                    .as_ref()
                    .map(|m| serde_json::from_str(m.get()).unwrap())
            );
            if let Some(code) = opening_error {
                let Stage::OpenFailed(error) = h.snapshot().stage else {
                    panic!()
                };
                if code == -32000 {
                    let login = error.login_requirement(&prepared.details).unwrap();
                    assert_eq!(login.agent_name, prepared.request.agent_name);
                    assert_eq!(login.dedicated_home, prepared.details.login.dedicated_home);
                } else {
                    assert!(
                        error.login_requirement(&prepared.details).is_none(),
                        "{selected:?}: a non-authentication ACP opening error must not request login"
                    );
                }
                let OpenFailure::Agent(error) = error.as_ref() else {
                    panic!()
                };
                assert!(
                    matches!(&error.cause, agent::OpenFailure::Acp(hbs_agent::acp::Error {
                    kind: hbs_agent::acp::ErrorKind::Rejected {
                        operation: hbs_agent::acp::Operation::NewSession,
                        authentication_required,
                    }, ..
                }) if *authentication_required == (code == -32000))
                );
                assert!(
                    matches!(&error.cause, agent::OpenFailure::Acp(e) if e.message.as_ref().unwrap().raw().contains("preserve"))
                );
                assert!(matches!(
                    error.cleanup.process,
                    agent::Step::Finished(Ok(_))
                ));
                assert!(!error.cleanup.workspace_path.exists());
            } else {
                assert!(matches!(h.snapshot().stage, Stage::Open));
                let turn = h
                    .send(Draft {
                        message: "FAKE turn".into(),
                        attachments: vec![],
                    })
                    .unwrap()
                    .unwrap();
                h.until(|s| s.turns.iter().any(|t| t.id == turn));
                let snapshot = h.snapshot();
                let report = snapshot.turns[0].result.as_ref().unwrap();
                let error = report.prompt.as_ref().unwrap().as_ref().unwrap_err();
                assert!(!authentication_required(error));
                assert!(
                    error
                        .message
                        .as_ref()
                        .unwrap()
                        .raw()
                        .contains("FAKE original account read failure")
                );
                h.close();
                h.until(|s| matches!(s.stage, Stage::Ended));
                assert!(matches!(
                    h.snapshot().close.as_ref().unwrap().process,
                    agent::Step::Finished(Ok(_))
                ));
            }
            if let Some(home) = prepared.details.login.dedicated_home {
                assert!(
                    home.is_dir(),
                    "conversation cleanup must preserve login home"
                );
            }
        }
    }
}
