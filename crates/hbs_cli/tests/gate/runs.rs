#![cfg(test)]

use crate::support;
use hbs_record::{EndState, EventBody, ExitCode};
use hbs_schema::{Source, Verdict};
use std::{fs, path::Path};

fn exercise(folder: &Path, test: &str, fault: Option<&str>) -> hbs_record::RunResult {
    let hbs = support::install(&folder.join("install"), support::Simulator::Real);
    let sim = hbs.with_file_name("hbs-sim.exe");
    if let Some(fault) = fault {
        fs::copy(support::built("hbs-sim-faults.exe"), &sim).unwrap();
        fs::write(
            sim.with_file_name("hbs-sim.exe.faults"),
            fs::read(support::in_repository(&format!(
                "fixtures/s3/gate/{fault}.faults.toml"
            )))
            .unwrap(),
        )
        .unwrap();
    }
    let project = folder.join("project");
    fs::create_dir_all(&project).unwrap();
    for file in ["gate.dut.toml", "gate.sim.toml"] {
        fs::copy(
            support::in_repository(&format!("fixtures/s3/gate/{file}")),
            project.join(file),
        )
        .unwrap();
    }
    fs::copy(
        support::in_repository(&format!("fixtures/s3/gate/{test}.hbt")),
        project.join("case.hbt"),
    )
    .unwrap();
    let output = folder.join("runs");
    let ran = support::run_hbs(
        &hbs,
        &support::arguments(
            &project.join("case.hbt"),
            &project.join("gate.dut.toml"),
            &output,
        ),
        &project,
    );
    let run = support::run_folder(&output);
    let folded = hbs_run_store::fold_run(&run).unwrap();
    assert_eq!(
        ran.exit_code,
        Some(hbs_record::exit_code(&folded.result) as i64),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert!(folded.result.complete);
    assert_eq!(folded.result.source, Source::Simulated);
    if test == "limit" {
        assert!(folded.result.refused);
        assert!(folded.result.end_states.is_empty());
        assert!(
            !sim.with_file_name("hbs-sim.exe.journal").exists(),
            "preflight must not start the peer"
        );
    } else {
        let ends = &folded.result.end_states;
        let roles = if test == "parallel" {
            &["main", "aux"][..]
        } else {
            &["main"][..]
        };
        assert_eq!(
            ends.len(),
            roles.len(),
            "every opened channel must have one named end: {ends:?}"
        );
        for role in roles {
            assert!(
                ends.iter()
                    .any(|end| end.role.as_str() == *role && end.channel == "1"),
                "{ends:?}"
            );
        }
        let record = hbs_run_store::read_run(&run).unwrap();
        if let Some(fault) = fault {
            let journal = fs::read_to_string(sim.with_file_name("hbs-sim.exe.journal")).unwrap();
            if matches!(fault, "no_reply" | "late_reply" | "exit" | "safe_exit") {
                assert_eq!(
                    journal
                        .lines()
                        .filter(|line| line.starts_with("hbs-sim: fault "))
                        .count(),
                    1,
                    "{fault}: {journal}"
                );
            }
            assert_ne!(
                hbs_record::exit_code(&folded.result),
                ExitCode::Clean,
                "fault must not fold to success: {fault}"
            );
            if fault == "safe_exit" {
                let suffix = format!(
                    "; {}; exit 71",
                    hbs_wire::device::Method::DeviceSafe.as_str()
                );
                assert!(
                    journal
                        .lines()
                        .any(|l| l.starts_with("hbs-sim: fault ") && l.ends_with(&suffix)),
                    "{journal}"
                );
                assert_eq!(folded.result.tests.len(), 1);
                assert_eq!(folded.result.tests[0].verdict, Verdict::Pass);
                assert!(ends.iter().all(|end| end.state == EndState::Unknown));
                assert_eq!(hbs_record::exit_code(&folded.result), ExitCode::Errored);
            } else {
                assert!(
                    folded
                        .result
                        .tests
                        .iter()
                        .all(|test| test.verdict != Verdict::Pass),
                    "{fault}: {:?}",
                    folded.result.tests
                );
            }
            if fault == "foreign_setpoint" {
                use hbs_wire::device::{Body, Invoke, Method};
                let verbs = journal
                    .lines()
                    .filter_map(|line| line.strip_prefix("hbs-sim: received "))
                    .map(|raw| hbs_rpc::Message::parse(raw.as_bytes()).unwrap())
                    .filter_map(|message| match &message.kind {
                        hbs_rpc::MessageKind::Request { method, .. }
                            if method == Method::DeviceInvoke.as_str() =>
                        {
                            Some(
                                Invoke::decode(message.field("params").unwrap())
                                    .unwrap()
                                    .value
                                    .verb,
                            )
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert!(verbs.iter().any(|verb| verb == "setpoint"), "{journal}");
                assert!(verbs.iter().all(|verb| verb != "on"), "{journal}");
                let last = journal.lines().last().unwrap();
                let shutdown = last.strip_prefix("hbs-sim: received ").map(|text| hbs_rpc::Message::parse(text.as_bytes()).unwrap()).is_some_and(|m| matches!(m.kind, hbs_rpc::MessageKind::Request { method, .. } if method == Method::Shutdown.as_str()));
                assert!(shutdown || last == "hbs-sim: eof-safe end", "{journal}");
                let actions = record
                    .events
                    .iter()
                    .filter_map(|event| match &event.body {
                        EventBody::Action(action) if action.verb.as_str() == "on" => Some(action),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(actions.len(), 1);
                assert!(matches!(
                    actions[0].outcome,
                    hbs_record::ActionOutcome::Refused(_)
                ));
                assert!(
                    actions[0].t.is_none(),
                    "foreign setpoint must stop on before the send"
                );
            }
        } else {
            assert_eq!(hbs_record::exit_code(&folded.result), ExitCode::Clean);
            assert_eq!(ends[0].state, EndState::Confirmed);
        }
    }
    folded.result
}

/// Each fault of the simulator in a run and a test of its own, so that they run beside each other
/// (UXR-T3): in one test they went on alone after every other case of this target was over.
mod real_engine_fault_simulator_never_passes_and_names_every_opened_channel {
    use super::{exercise, support};

    fn faulted(case: &str, test: &str, fault: &str) {
        let module =
            "gate::runs::real_engine_fault_simulator_never_passes_and_names_every_opened_channel";
        if support::supervised(&format!("{module}::{case}")) {
            return;
        }
        exercise(&support::case_folder(), test, Some(fault));
    }

    #[test]
    fn reject() {
        faulted("reject", "power", "reject");
    }

    #[test]
    fn no_reply() {
        faulted("no_reply", "power", "no_reply");
    }

    #[test]
    fn late_reply() {
        faulted("late_reply", "power", "late_reply");
    }

    #[test]
    fn exit() {
        faulted("exit", "power", "exit");
    }

    #[test]
    fn out_of_limit() {
        faulted("out_of_limit", "power", "out_of_limit");
    }

    #[test]
    fn safe_exit() {
        faulted("safe_exit", "power", "safe_exit");
    }

    #[test]
    fn parallel_safe_exit() {
        faulted("parallel_safe_exit", "parallel", "safe_exit");
    }
}

#[test]
fn real_simulator_confirms_safety_and_guards_refuse_static_and_foreign_values() {
    if support::supervised(
        "gate::runs::real_simulator_confirms_safety_and_guards_refuse_static_and_foreign_values",
    ) {
        return;
    }
    let folder = support::case_folder();
    exercise(&folder.join("normal"), "power", None);
    exercise(&folder.join("static"), "limit", Some("empty"));
    exercise(&folder.join("foreign"), "power", Some("foreign_setpoint"));
}
