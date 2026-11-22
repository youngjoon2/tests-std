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
        assert_eq!(
            ends.len(),
            1,
            "every opened channel must have one named end: {ends:?}"
        );
        assert_eq!(ends[0].role.as_str(), "main");
        assert_eq!(ends[0].channel, "1");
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
            assert!(
                folded
                    .result
                    .tests
                    .iter()
                    .all(|test| test.verdict != Verdict::Pass),
                "{fault}: {:?}",
                folded.result.tests
            );
            if fault == "foreign_setpoint" {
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

#[test]
fn real_engine_fault_simulator_never_passes_and_names_every_opened_channel() {
    if support::supervised(
        "gate::runs::real_engine_fault_simulator_never_passes_and_names_every_opened_channel",
    ) {
        return;
    }
    let folder = support::case_folder();
    for fault in [
        "reject",
        "no_reply",
        "late_reply",
        "exit",
        "out_of_limit",
        "safe_exit",
    ] {
        exercise(&folder.join(fault), "power", Some(fault));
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
